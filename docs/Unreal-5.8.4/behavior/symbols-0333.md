# Записи 332001–333000

[По модулям](README.md) · [Предыдущий том](symbols-0332.md) · [Следующий том](symbols-0334.md)

<a id="sym-332001"></a>

## cst_strrchr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 49 · function

```
cst_string * cst_strrchr(const cst_string * str,int c)
```

AST · строки 49–58

```
51 Объявляет — cst_string *p = (const cst_string *)str + cst_strlen(str);
52 Цикл с условием — while (p >= str)
53   Если (*p == c)
54     Возвращает p
55   Операция — --p
57 Возвращает NULL
```

<a id="sym-332002"></a>

## cst_atof

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 60 · function

```
double cst_atof(const char * str)
```

Возвращает результат atof с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–66

```
65 Возвращает atof(str)
```

<a id="sym-332003"></a>

## cst_strrchr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 70 · function

```
cst_string * cst_strrchr(const cst_string * str,int c)
```

AST · строки 70–73

```
72 Возвращает (cst_string *)strrchr((const char *)str, c)
```

<a id="sym-332004"></a>

## cst_atof

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 75 · function

```
double cst_atof(const char * str)
```

Возвращает результат atof с аргументами str. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 75–78

```
77 Возвращает atof(str)
```

<a id="sym-332005"></a>

## cst_strdup

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 81 · function

```
cst_string * cst_strdup(const cst_string * str)
```

AST · строки 81–91

```
83 Объявляет — cst_string *nstr = NULL;
85 Если (str)
87   Записывает в nstr значение cst_alloc(cst_string,cst_strlen((const char *)str)+1)
88   Вызывает memmove(nstr,str,cst_strlen((const char *)str)+1)
90 Возвращает nstr
```

<a id="sym-332006"></a>

## cst_strchr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 93 · function

```
cst_string * cst_strchr(const cst_string * s,int c)
```

AST · строки 93–96

```
95 Возвращает (cst_string *)strchr((const char *)s,c)
```

<a id="sym-332007"></a>

## cst_substr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 98 · function

```
char * cst_substr(const char * str,int start,int length)
```

AST с фрагментами · строки 98–109

```
100 Объявляет — char *nstr = NULL;
102 Если (str)
104   Записывает в nstr значение cst_alloc(char,length+1)
105   Вызывает strncpy(nstr,str+start,length)
106   Записывает в nstr[length] значение '\0'
108 Возвращает nstr
```

<a id="sym-332008"></a>

## cst_string_before

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 111 · function

```
char * cst_string_before(const char * s,const char * c)
```

AST · строки 111–122

```
113 Объявляет — char *p;
114 Объявляет — char *q;
116 Записывает в p значение (char *)cst_strstr(s,c)
117 Если (p == NULL)
118   Возвращает NULL
119 Записывает в q значение (char *)cst_strdup((cst_string *)s)
120 Записывает в q[cst_strlen(s)-cst_strlen(p)] значение '\0'
121 Возвращает q
```

<a id="sym-332009"></a>

## cst_downcase

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 124 · function

```
cst_string * cst_downcase(const cst_string * str)
```

AST · строки 124–136

```
126 Объявляет — cst_string *dc;
127 Объявляет — int i;
129 Записывает в dc значение cst_strdup(str)
130 Цикл — for (i=0; str[i] != '\0'; i++)
132   Если (isupper((int)str[i]))
133     Записывает в dc[i] значение tolower((int)str[i])
135 Возвращает dc
```

<a id="sym-332010"></a>

## cst_upcase

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 138 · function

```
cst_string * cst_upcase(const cst_string * str)
```

AST · строки 138–150

```
140 Объявляет — cst_string *uc;
141 Объявляет — int i;
143 Записывает в uc значение cst_strdup(str)
144 Цикл — for (i=0; str[i] != '\0'; i++)
146   Если (islower((int)str[i]))
147     Записывает в uc[i] значение toupper((int)str[i])
149 Возвращает uc
```

<a id="sym-332011"></a>

## cst_member_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 152 · function

```
int cst_member_string(const char * str,const char * const * slist)
```

AST · строки 152–161

```
154 Объявляет — const char * const *p;
156 Цикл — for (p = slist; *p; ++p)
157   Если (cst_streq(*p, str))
158     Выходит из ближайшего цикла или switch — break;
160 Возвращает *p != NULL
```

<a id="sym-332012"></a>

## cst_strcat

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 163 · function

```
char * cst_strcat(const char * a,const char * b)
```

AST с фрагментами · строки 163–170

```
165 Объявляет — char *r;
167 Записывает в r значение cst_alloc(char,cst_strlen(a)+cst_strlen(b)+1)
168 Вызывает cst_sprintf(r,"%s%s",a,b)
169 Возвращает r
```

<a id="sym-332013"></a>

## cst_strcat3

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_string.c, строка 172 · function

```
char * cst_strcat3(const char * a,const char * b,const char * c)
```

AST с фрагментами · строки 172–179

```
174 Объявляет — char *r;
176 Записывает в r значение cst_alloc(char,cst_strlen(a)+cst_strlen(b)+cst_strlen(c)+1)
177 Вызывает cst_sprintf(r,"%s%s%s",a,b,c)
178 Возвращает r
```

<a id="sym-332014"></a>

## ts_getc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 49 · prototype

```
cst_string ts_getc(cst_tokenstream * ts)
```

[Разбор связанной реализации](symbols-0333.md#sym-332034)

<a id="sym-332015"></a>

## internal_ts_getc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 50 · prototype

```
cst_string internal_ts_getc(cst_tokenstream * ts)
```

[Разбор связанной реализации](symbols-0333.md#sym-332035)

<a id="sym-332016"></a>

## set_charclass_table

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 52 · function

```
void set_charclass_table(cst_tokenstream * ts)
```

AST · строки 52–66

```
54 Объявляет — int i;
55 Вызывает memset(ts->charclass,0,256)
57 Цикл — for (i=0; ts->p_whitespacesymbols[i]; i++)
58   Обновляет ts->charclass[(unsigned char)ts->p_whitespacesymbols[i]] операцией |= с TS_CHARCLASS_WHITESPACE
59 Цикл — for (i=0; ts->p_singlecharsymbols[i]; i++)
60   Обновляет ts->charclass[(unsigned char)ts->p_singlecharsymbols[i]] операцией |= с TS_CHARCLASS_SINGLECHAR
61 Цикл — for (i=0; ts->p_prepunctuationsymbols[i]; i++)
62   Обновляет ts->charclass[(unsigned char)ts->p_prepunctuationsymbols[i]] операцией |= с TS_CHARCLASS_PREPUNCT
63 Цикл — for (i=0; ts->p_postpunctuationsymbols[i]; i++)
64   Обновляет ts->charclass[(unsigned char)ts->p_postpunctuationsymbols[i]] операцией |= с TS_CHARCLASS_POSTPUNCT
65 Завершает вызов без значения
```

<a id="sym-332017"></a>

## set_charclasses

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 68 · function

```
void set_charclasses(cst_tokenstream * ts,const cst_string * whitespace,const cst_string * singlecharsymbols,const cst_string * prepunctuation,const cst_string * postpunctuation)
```

AST · строки 68–85

```
74 Записывает в ts->p_whitespacesymbols значение (whitespace ? whitespace : cst_ts_default_whitespacesymbols)
76 Записывает в ts->p_singlecharsymbols значение (singlecharsymbols ? singlecharsymbols : cst_ts_default_singlecharsymbols)
78 Записывает в ts->p_prepunctuationsymbols значение (prepunctuation ? prepunctuation : cst_ts_default_prepunctuationsymbols)
80 Записывает в ts->p_postpunctuationsymbols значение (postpunctuation ? postpunctuation : cst_ts_default_postpunctuationsymbols)
83 Вызывает set_charclass_table(ts)
84 Завершает вызов без значения
```

<a id="sym-332018"></a>

## extend_buffer

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 87 · function

```
void extend_buffer(cst_string ** buffer,int * buffer_max)
```

AST · строки 87–98

```
89 Объявляет — int new_max;
90 Объявляет — cst_string *new_buffer;
92 Записывает в new_max значение (*buffer_max)+(*buffer_max)/5
93 Записывает в new_buffer значение cst_alloc(cst_string,new_max)
94 Вызывает memmove(new_buffer,*buffer,*buffer_max)
95 Вызывает cst_free(*buffer)
96 Записывает в *buffer значение new_buffer
97 Записывает в *buffer_max значение new_max
```

<a id="sym-332019"></a>

## new_tokenstream

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 100 · function

```
cst_tokenstream * new_tokenstream(const cst_string * whitespace,const cst_string * singlechars,const cst_string * prepunct,const cst_string * postpunct)
```

AST · строки 100–131

```
105 Объявляет — cst_tokenstream *ts = cst_alloc(cst_tokenstream,1);
106 Записывает в ts->fd значение NULL
107 Записывает в ts->file_pos значение 0
108 Записывает в ts->line_number значение 0
109 Записывает в ts->eof_flag значение 0
110 Записывает в ts->string_buffer значение NULL
111 Записывает в ts->token_pos значение 0
112 Записывает в ts->whitespace значение cst_alloc(cst_string,TS_BUFFER_SIZE)
113 Записывает в ts->ws_max значение TS_BUFFER_SIZE
114 Если (prepunct && prepunct[0])
116   Записывает в ts->prepunctuation значение cst_alloc(cst_string,TS_BUFFER_SIZE)
117   Записывает в ts->prep_max значение TS_BUFFER_SIZE
119 Записывает в ts->token значение cst_alloc(cst_string,TS_BUFFER_SIZE)
120 Записывает в ts->token_max значение TS_BUFFER_SIZE
121 Если (postpunct && postpunct[0])
123   Записывает в ts->postpunctuation значение cst_alloc(cst_string,TS_BUFFER_SIZE)
124   Записывает в ts->postp_max значение TS_BUFFER_SIZE
127 Вызывает set_charclasses(ts,whitespace,singlechars,prepunct,postpunct)
128 Записывает в ts->current_char значение 0
130 Возвращает ts
```

<a id="sym-332020"></a>

## delete_tokenstream

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 133 · function

```
void delete_tokenstream(cst_tokenstream * ts)
```

AST · строки 133–141

```
135 Вызывает cst_free(ts->whitespace)
136 Вызывает cst_free(ts->token)
137 Если (ts->tags)
137   Вызывает delete_features(ts->tags)
138 Если (ts->prepunctuation)
138   Вызывает cst_free(ts->prepunctuation)
139 Если (ts->postpunctuation)
139   Вызывает cst_free(ts->postpunctuation)
140 Вызывает cst_free(ts)
```

<a id="sym-332021"></a>

## ts_open

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 143 · function

```
cst_tokenstream * ts_open(const char * filename,const cst_string * whitespace,const cst_string * singlechars,const cst_string * prepunct,const cst_string * postpunct)
```

AST с фрагментами · строки 143–169

```
149 Объявляет — cst_tokenstream *ts = new_tokenstream(whitespace, singlechars, prepunct, postpunct);
154 Ветка препроцессора — #ifndef UNDER_CE
155   Если (cst_streq("-",filename))
156     Записывает в ts->fd значение stdin
157   Фрагмент с неоднозначным синтаксисом — else
159 Записывает в ts->fd значение cst_fopen(filename,CST_OPEN_READ|CST_OPEN_BINARY)
160 Вызывает ts_getc(ts)
162 Если (ts->fd == NULL)
164   Вызывает delete_tokenstream(ts)
165   Возвращает NULL
167 Иначе
168   Возвращает ts
```

<a id="sym-332022"></a>

## ts_open_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 171 · function

```
cst_tokenstream * ts_open_string(const cst_string * string,const cst_string * whitespace,const cst_string * singlechars,const cst_string * prepunct,const cst_string * postpunct)
```

AST · строки 171–186

```
177 Объявляет — cst_tokenstream *ts = new_tokenstream(whitespace, singlechars, prepunct, postpunct);
182 Записывает в ts->string_buffer значение cst_strdup(string)
183 Вызывает ts_getc(ts)
185 Возвращает ts
```

<a id="sym-332023"></a>

## ts_open_generic

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 188 · function

```
cst_tokenstream * ts_open_generic(const char * filename,const cst_string * whitespacesymbols,const cst_string * singlecharsymbols,const cst_string * prepunctsymbols,const cst_string * postpunctsymbols,void * streamtype_data,int (* open)(cst_tokenstream * ts,const char * filename),void (* close)(cst_tokenstream * ts),int (* eof)(cst_tokenstream * ts),int (* seek)(cst_tokenstream * ts,int pos),int (* tell)(cst_tokenstream * ts),int (* size)(cst_tokenstream * ts),int (* getc)(cst_tokenstream * ts))
```

AST · строки 188–228

```
204 Объявляет — cst_tokenstream *ts = new_tokenstream(whitespacesymbols, singlecharsymbols, prepunctsymbols, postpunctsymbols);
209 Записывает в ts->streamtype_data значение streamtype_data
210 Записывает в ts->open значение open
211 Записывает в ts->close значение close
212 Записывает в ts->eof значение eof
213 Записывает в ts->seek значение seek
214 Записывает в ts->tell значение tell
215 Записывает в ts->size значение size
216 Записывает в ts->getc значение getc
218 Если ((ts->open)(ts,filename) != 0)
220   Вызывает (ts->getc)(ts)
221   Возвращает ts
223 Иначе
225   Вызывает delete_tokenstream(ts)
226   Возвращает NULL
```

<a id="sym-332024"></a>

## ts_close

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 230 · function

```
void ts_close(cst_tokenstream * ts)
```

AST с фрагментами · строки 230–248

```
232 Если (ts->fd != NULL)
234   Ветка препроцессора — #ifndef UNDER_CE
235     Если (ts->fd != stdin)
235       Операция — 
237   Вызывает cst_fclose(ts->fd)
238   Записывает в ts->fd значение NULL
240 Если (ts->string_buffer != NULL)
242   Вызывает cst_free(ts->string_buffer)
243   Записывает в ts->string_buffer значение NULL
245 Если (ts->open)
246   Вызывает (ts->close)(ts)
247 Вызывает delete_tokenstream(ts)
```

<a id="sym-332025"></a>

## get_token_sub_part

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 250 · function

```
void get_token_sub_part(cst_tokenstream * ts,int charclass,cst_string ** buffer,int * buffer_max)
```

AST · строки 250–267

```
255 Объявляет — int p;
257 Цикл — for (p=0; ((!ts_eof(ts)) && (ts_charclass(ts->current_char,charclass,ts)) && (!ts_charclass(ts->current_char, TS_CHARCLASS_SINGLECHAR,ts))); p++)
262   Если (p+1 >= *buffer_max)
262     Вызывает extend_buffer(buffer,buffer_max)
263   Записывает в (*buffer)[p] значение ts->current_char
264   Вызывает ts_getc(ts)
266 Записывает в (*buffer)[p] значение '\0'
```

<a id="sym-332026"></a>

## ts_utf8_sequence_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 270 · function

```
int ts_utf8_sequence_length(char c0)
```

AST · строки 270–278

```
277 Возвращает (( 0xE5000000 >> (( c0 >> 3 ) & 0x1E )) & 3 ) + 1
```

<a id="sym-332027"></a>

## get_token_sub_part_2

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 283 · function

```
void get_token_sub_part_2(cst_tokenstream * ts,int endclass1,cst_string ** buffer,int * buffer_max)
```

AST · строки 283–311

```
288 Объявляет — int p;
290 Цикл — for (p=0; ((!ts_eof(ts)) && (!ts_charclass(ts->current_char,endclass1,ts)) && (!ts_charclass(ts->current_char, TS_CHARCLASS_SINGLECHAR,ts))); p++)
296   Если (p+1 >= *buffer_max)
296     Вызывает extend_buffer(buffer,buffer_max)
297   Записывает в (*buffer)[p] значение ts->current_char
301   Если (ts->tags)
301     Выходит из ближайшего цикла или switch — break;
304   Если ((ts->utf8_explode_mode) && (p == ts_utf8_sequence_length((*buffer)[0])))
306     Выходит из ближайшего цикла или switch — break;
308   Вызывает ts_getc(ts)
310 Записывает в (*buffer)[p] значение '\0'
```

<a id="sym-332028"></a>

## get_token_postpunctuation

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 313 · function

```
void get_token_postpunctuation(cst_tokenstream * ts)
```

AST · строки 313–333

```
315 Объявляет — int p,t;
317 Записывает в t значение cst_strlen(ts->token)
318 Цикл — for (p=t; (p > 0) && ((ts->token[p] == '\0') || (ts_charclass(ts->token[p],TS_CHARCLASS_POSTPUNCT,ts))); p--)
322   Операция — ;
324 Если (t != p)
326   Если (t-p >= ts->postp_max)
327     Вызывает extend_buffer(&ts->postpunctuation,&ts->postp_max)
329   Вызывает memmove(ts->postpunctuation,&ts->token[p+1],(t-p))
331   Записывает в ts->token[p+1] значение '\0'
```

<a id="sym-332029"></a>

## ts_eof

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 335 · function

```
int ts_eof(cst_tokenstream * ts)
```

AST · строки 335–341

```
337 Если (ts->eof_flag)
338   Возвращает TRUE
339 Иначе
340   Возвращает FALSE
```

<a id="sym-332030"></a>

## ts_set_stream_pos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 343 · function

```
int ts_set_stream_pos(cst_tokenstream * ts,int pos)
```

AST · строки 343–377

```
346 Объявляет — int new_pos, l;
348 Если (ts->fd)
350   Записывает в new_pos значение (int)cst_fseek(ts->fd,(long)pos,CST_SEEK_ABSOLUTE)
351   Если (new_pos == pos)
352     Записывает в ts->eof_flag значение FALSE
354 Иначе
354   Если (ts->string_buffer)
356     Записывает в l значение cst_strlen(ts->string_buffer)
357     Если (pos > l)
358       Записывает в new_pos значение l
359     Иначе
359       Если (pos < 0)
360         Записывает в new_pos значение 0
361       Иначе
362         Записывает в new_pos значение pos
363     Записывает в ts->eof_flag значение FALSE
365   Иначе
365     Если (ts->open)
367       Записывает в new_pos значение (ts->seek)(ts,pos)
368       Если (new_pos == pos)
369         Записывает в ts->eof_flag значение FALSE
371     Иначе
372       Записывает в new_pos значение pos
373 Записывает в ts->file_pos значение new_pos
374 Записывает в ts->current_char значение ' '
376 Возвращает ts->file_pos
```

<a id="sym-332031"></a>

## ts_get_stream_pos

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 379 · function

```
int ts_get_stream_pos(cst_tokenstream * ts)
```

AST · строки 379–385

```
381 Если (ts->open)
382   Возвращает (ts->tell)(ts)
383 Иначе
384   Возвращает ts->file_pos
```

<a id="sym-332032"></a>

## ts_get_stream_size

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 387 · function

```
int ts_get_stream_size(cst_tokenstream * ts)
```

AST · строки 387–402

```
389 Объявляет — int current_pos, end_pos;
390 Если (ts->fd)
392   Записывает в current_pos значение ts->file_pos
393   Записывает в end_pos значение (int)cst_fseek(ts->fd,(long)0,CST_SEEK_ENDREL)
394   Вызывает cst_fseek(ts->fd,(long)current_pos,CST_SEEK_ABSOLUTE)
395   Возвращает end_pos
396 Иначе
396   Если (ts->string_buffer)
397     Возвращает cst_strlen(ts->string_buffer)
398   Иначе
398     Если (ts->open)
399       Возвращает (ts->size)(ts)
400     Иначе
401       Возвращает 0
```

<a id="sym-332033"></a>

## private_ts_getc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 404 · function

```
cst_string private_ts_getc(cst_tokenstream * ts)
```

Возвращает результат internal_ts_getc с аргументами ts. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 404–407

```
406 Возвращает internal_ts_getc(ts)
```

<a id="sym-332034"></a>

## ts_getc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 409 · function

```
cst_string ts_getc(cst_tokenstream * ts)
```

AST · строки 409–416

```
411 Если (ts->open)
412   Записывает в ts->current_char значение (ts->getc)(ts)
413 Иначе
414   Записывает в ts->current_char значение internal_ts_getc(ts)
415 Возвращает ts->current_char
```

<a id="sym-332035"></a>

## internal_ts_getc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 418 · function

```
cst_string internal_ts_getc(cst_tokenstream * ts)
```

AST · строки 418–442

```
420 Если (ts->fd)
422   Записывает в ts->current_char значение cst_fgetc(ts->fd)
423   Если (ts->current_char == -1)
424     Записывает в ts->eof_flag значение TRUE
426 Иначе
426   Если (ts->string_buffer)
428     Если (ts->string_buffer[ts->file_pos] == '\0')
430       Записывает в ts->eof_flag значение TRUE
431       Записывает в ts->current_char значение '\0'
433     Иначе
434       Записывает в ts->current_char значение ts->string_buffer[ts->file_pos]
437 Если (!ts_eof(ts))
438   Операция — ts->file_pos++
439 Если (ts->current_char == '\n')
440   Операция — ts->line_number++
441 Возвращает ts->current_char
```

<a id="sym-332036"></a>

## ts_get_quoted_token

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 444 · function

```
const cst_string * ts_get_quoted_token(cst_tokenstream * ts,char quote,char escape)
```

AST · строки 444–511

```
450 Объявляет — int p;
453 Обновляет ts->charclass[(unsigned int)quote] операцией |= с TS_CHARCLASS_QUOTE
454 Обновляет ts->charclass[(unsigned int)escape] операцией |= с TS_CHARCLASS_QUOTE
457 Вызывает get_token_sub_part(ts,TS_CHARCLASS_WHITESPACE, &ts->whitespace, &ts->ws_max)
460 Записывает в ts->token_pos значение ts->file_pos - 1
462 Если (ts->current_char == quote)
464   Вызывает ts_getc(ts)
465   Цикл — for (p=0; ((!ts_eof(ts)) && (ts->current_char != quote)); p++)
469     Если (p >= ts->token_max)
470       Вызывает extend_buffer(&ts->token,&ts->token_max)
471     Записывает в ts->token[p] значение ts->current_char
472     Вызывает ts_getc(ts)
473     Если (ts->current_char == escape)
475       Вызывает ts_get(ts)
476       Если (p >= ts->token_max)
477         Вызывает extend_buffer(&ts->token,&ts->token_max)
478       Записывает в ts->token[p] значение ts->current_char
479       Вызывает ts_get(ts)
482   Записывает в ts->token[p] значение '\0'
483   Вызывает ts_getc(ts)
485 Иначе
488   Вызывает extend_buffer(&ts->prepunctuation,&ts->prep_max)
489   Вызывает get_token_sub_part(ts,TS_CHARCLASS_PREPUNCT, &ts->prepunctuation, &ts->prep_max)
493   Если (ts_charclass(ts->current_char,TS_CHARCLASS_SINGLECHAR,ts))
495     Если (2 >= ts->token_max)
495       Вызывает extend_buffer(&ts->token,&ts->token_max)
496     Записывает в ts->token[0] значение ts->current_char
497     Записывает в ts->token[1] значение '\0'
498     Вызывает ts_getc(ts)
500   Иначе
501     Вызывает get_token_sub_part_2(ts, TS_CHARCLASS_WHITESPACE, /* end class1 */ &ts->token, &ts->token_max)
507   Вызывает get_token_postpunctuation(ts)
510 Возвращает ts->token
```

<a id="sym-332037"></a>

## ts_get

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 513 · function

```
const cst_string * ts_get(cst_tokenstream * ts)
```

AST · строки 513–563

```
517 Если (ts->tags)
519   Вызывает delete_features(ts->tags)
520   Записывает в ts->tags значение NULL
524 Вызывает get_token_sub_part(ts, TS_CHARCLASS_WHITESPACE, &ts->whitespace, &ts->ws_max)
530 Записывает в ts->token_pos значение ts->file_pos - 1
533 Если (!ts_eof(ts) && ts_charclass(ts->current_char,TS_CHARCLASS_PREPUNCT,ts))
535   Вызывает get_token_sub_part(ts, TS_CHARCLASS_PREPUNCT, &ts->prepunctuation, &ts->prep_max)
539 Иначе
539   Если (ts->prepunctuation)
540     Записывает в ts->prepunctuation[0] значение '\0'
542 Если (!ts_eof(ts) && ts_charclass(ts->current_char,TS_CHARCLASS_SINGLECHAR,ts))
545   Если (2 >= ts->token_max)
545     Вызывает extend_buffer(&ts->token,&ts->token_max)
546   Записывает в ts->token[0] значение ts->current_char
547   Записывает в ts->token[1] значение '\0'
548   Вызывает ts_getc(ts)
550 Иначе
551   Вызывает get_token_sub_part_2(ts, TS_CHARCLASS_WHITESPACE, /* end class1 */ &ts->token, &ts->token_max)
557 Если (ts->postpunctuation)
558   Записывает в ts->postpunctuation[0] значение '\0'
559 Если (ts->p_postpunctuationsymbols[0])
560   Вызывает get_token_postpunctuation(ts)
562 Возвращает ts->token
```

<a id="sym-332038"></a>

## ts_read

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_tokenstream.c, строка 565 · function

```
int ts_read(void * buff,int size,int num,cst_tokenstream * ts)
```

AST · строки 565–579

```
569 Объявляет — int i,j,p;
570 Объявляет — cst_string *cbuff;
572 Записывает в cbuff значение (cst_string *)buff
574 Цикл — for (p=i=0; i < num; i++)
575   Цикл — for (j=0; j < size; j++,p++)
576     Записывает в cbuff[p] значение ts_getc(ts)
578 Возвращает i
```

<a id="sym-332039"></a>

## cst_urlp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_url.c, строка 60 · function

```
int cst_urlp(const char * url)
```

AST · строки 60–70

```
64 Если ((cst_strlen(url) > 4) && (cst_streqn("http:",url,5) || cst_streqn("file:",url,5)))
67   Возвращает TRUE
68 Иначе
69   Возвращает FALSE
```

<a id="sym-332040"></a>

## cst_url_open

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_url.c, строка 72 · function

```
cst_file cst_url_open(const char * url)
```

AST с фрагментами · строки 72–181

```
75 Объявляет — cst_tokenstream *urlts;
76 Объявляет — const cst_string *protocol;
77 Объявляет — int port;
78 Объявляет — cst_string *host;
79 Объявляет — int fd;
80 Объявляет — char *url_request;
81 Объявляет — char *path;
82 Объявляет — cst_file ofd;
83 Объявляет — int state,n;
84 Объявляет — char c;
86 Записывает в urlts значение ts_open_string(url, "", ":/", "", "")
88 Записывает в protocol значение ts_get(urlts)
89 Если (cst_streq(protocol,"http"))
91   Ветка препроцессора — #ifdef CST_NO_SOCKETS
92     Вызывает ts_close(urlts)
93     Возвращает NULL
94     Ветка препроцессора — #else
95       Если (!cst_streq(ts_get(urlts),":") || !cst_streq(ts_get(urlts),"/") || !cst_streq(ts_get(urlts),"/"))
99         Вызывает ts_close(urlts)
100         Возвращает NULL
102       Записывает в host значение cst_strdup(ts_get(urlts))
103       Если (cst_streq(ts_get(urlts),":"))
104         Записывает в port значение (int)cst_atof(ts_get(urlts))
105       Иначе
106         Записывает в port значение 80
109       Записывает в fd значение cst_socket_open(host,port)
110       Если (fd < 0)
112         Вызывает cst_free(host)
113         Вызывает ts_close(urlts)
114         Возвращает NULL
117       Записывает в url_request значение cst_alloc(char,cst_strlen(url)+17)
118       Вызывает cst_sprintf(url_request,"GET %s HTTP/1.2\n\n",url)
119       Записывает в n значение write(fd,url_request,cst_strlen(url_request))
120       Вызывает cst_free(url_request)
123       Записывает в state значение 0
124       Цикл с условием — while (state != 4)
126         Записывает в n значение read(fd,&c,1)
127         Если (n == 0)
129           Вызывает cst_free(host)
130           Вызывает ts_close(urlts)
131           Возвращает NULL
133         Если ((state == 0) && (c == '\r'))
134           Записывает в state значение 1
135         Иначе
135           Если ((state == 1) && (c == '\n'))
136             Записывает в state значение 2
137           Иначе
137             Если ((state == 2) && (c == '\r'))
138               Записывает в state значение 3
139             Иначе
139               Если ((state == 3) && (c == '\n'))
140                 Записывает в state значение 4
142               Иначе
142                 Если ((state == 0) && (c == '\n'))
143                   Записывает в state значение 2
144                 Иначе
144                   Если ((state == 2) && (c == '\n'))
145                     Записывает в state значение 4
146                   Иначе
147                     Записывает в state значение 0
150       Записывает в ofd значение fdopen(fd,"rb")
152       Вызывает ts_close(urlts)
153       Вызывает cst_free(host)
155       Возвращает ofd
158 Иначе
158   Если (cst_streq(protocol,"file"))
160     Если (!cst_streq(ts_get(urlts),":") || !cst_streq(ts_get(urlts),"/") || !cst_streq(ts_get(urlts),"/"))
164       Вызывает ts_close(urlts)
165       Возвращает NULL
167     Записывает в path значение cst_strdup(&urlts->string_buffer[urlts->file_pos-1])
170     Записывает в ofd значение cst_fopen(path,CST_OPEN_READ)
172     Вызывает ts_close(urlts)
173     Вызывает cst_free(path)
175     Возвращает ofd
177   Иначе
179     Возвращает NULL
```

<a id="sym-332041"></a>

## new_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 46 · function

```
cst_val * new_val()
```

Возвращает результат cst_alloc с аргументами struct cst_val_struct,1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST с фрагментами · строки 46–49

```
48 Возвращает cst_alloc(struct cst_val_struct,1)
```

<a id="sym-332042"></a>

## int_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 51 · function

```
cst_val * int_val(int i)
```

AST · строки 51–57

```
53 Объявляет — cst_val *v = new_val();
54 Записывает в CST_VAL_TYPE(v) значение CST_VAL_TYPE_INT
55 Записывает в CST_VAL_INT(v) значение i
56 Возвращает v
```

<a id="sym-332043"></a>

## float_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 59 · function

```
cst_val * float_val(float f)
```

AST · строки 59–65

```
61 Объявляет — cst_val *v = new_val();
62 Записывает в CST_VAL_TYPE(v) значение CST_VAL_TYPE_FLOAT
63 Записывает в CST_VAL_FLOAT(v) значение f
64 Возвращает v
```

<a id="sym-332044"></a>

## string_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 67 · function

```
cst_val * string_val(const char * s)
```

AST · строки 67–74

```
69 Объявляет — cst_val *v = new_val();
70 Записывает в CST_VAL_TYPE(v) значение CST_VAL_TYPE_STRING
72 Записывает в CST_VAL_STRING_LVAL(v) значение cst_strdup(s)
73 Возвращает v
```

<a id="sym-332045"></a>

## cons_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 76 · function

```
cst_val * cons_val(const cst_val * a,const cst_val * b)
```

AST · строки 76–84

```
78 Объявляет — cst_val *v = new_val();
79 Записывает в CST_VAL_CAR(v) значение ((!a || cst_val_consp(a)) ? (cst_val *)(void *)a:val_inc_refcount(a))
81 Записывает в CST_VAL_CDR(v) значение ((!b || cst_val_consp(b)) ? (cst_val *)(void *)b:val_inc_refcount(b))
83 Возвращает v
```

<a id="sym-332046"></a>

## val_new_typed

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 86 · function

```
cst_val * val_new_typed(int type,void * vv)
```

AST · строки 86–92

```
88 Объявляет — cst_val *v = new_val();
89 Записывает в CST_VAL_TYPE(v) значение type
90 Записывает в CST_VAL_VOID(v) значение vv
91 Возвращает v
```

<a id="sym-332047"></a>

## delete_val_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 94 · function

```
void delete_val_list(cst_val * v)
```

AST · строки 94–106

```
96 Если (v)
98   Если (cst_val_consp(v))
100     Вызывает delete_val_list(CST_VAL_CDR(v))
101     Вызывает cst_free(v)
103   Иначе
104     Вызывает delete_val(v)
```

<a id="sym-332048"></a>

## delete_val

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 108 · function

```
void delete_val(cst_val * v)
```

AST · строки 108–131

```
110 Если (v)
112   Если (cst_val_consp(v))
114     Вызывает delete_val(CST_VAL_CAR(v))
115     Вызывает delete_val(CST_VAL_CDR(v))
116     Вызывает cst_free(v)
118   Иначе
118     Если (val_dec_refcount(v) == 0)
120       Если (CST_VAL_TYPE(v) == CST_VAL_TYPE_STRING)
121         Вызывает cst_free(CST_VAL_VOID(v))
122       Иначе
122         Если (CST_VAL_TYPE(v) >= CST_VAL_TYPE_FIRST_FREE)
124           Если (cst_val_defs[CST_VAL_TYPE(v)/2].delete_function)
125             Вызывает (cst_val_defs[CST_VAL_TYPE(v)/2].delete_function) (CST_VAL_VOID(v))
128       Вызывает cst_free(v)
```

<a id="sym-332049"></a>

## val_int

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 134 · function

```
int val_int(const cst_val * v)
```

AST · строки 134–149

```
136 Если (v && (CST_VAL_TYPE(v) == CST_VAL_TYPE_INT))
137   Возвращает CST_VAL_INT(v)
138 Иначе
138   Если (v && (CST_VAL_TYPE(v) == CST_VAL_TYPE_FLOAT))
139     Возвращает (int)CST_VAL_FLOAT(v)
140   Иначе
140     Если (v && (CST_VAL_TYPE(v) == CST_VAL_TYPE_STRING))
141       Возвращает atoi(CST_VAL_STRING(v))
142     Иначе
144       Вызывает cst_errmsg("VAL: tried to access int in %d typed val\n", (v ? CST_VAL_TYPE(v) : -1))
146       Вызывает cst_error()
148 Возвращает 0
```

<a id="sym-332050"></a>

## val_float

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 151 · function

```
float val_float(const cst_val * v)
```

AST · строки 151–166

```
153 Если (v && (CST_VAL_TYPE(v) == CST_VAL_TYPE_INT))
154   Возвращает (float)CST_VAL_INT(v)
155 Иначе
155   Если (v && (CST_VAL_TYPE(v) == CST_VAL_TYPE_FLOAT))
156     Возвращает CST_VAL_FLOAT(v)
157   Иначе
157     Если (v && (CST_VAL_TYPE(v) == CST_VAL_TYPE_STRING))
158       Возвращает cst_atof(CST_VAL_STRING(v))
159     Иначе
161       Вызывает cst_errmsg("VAL: tried to access float in %d typed val\n", (v ? CST_VAL_TYPE(v) : -1))
163       Вызывает cst_error()
165 Возвращает 0
```

<a id="sym-332051"></a>

## val_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 168 · function

```
const char * val_string(const cst_val * v)
```

AST · строки 168–179

```
170 Если (v && (CST_VAL_TYPE(v) == CST_VAL_TYPE_STRING))
171   Возвращает CST_VAL_STRING(v)
172 Иначе
174   Вызывает cst_errmsg("VAL: tried to access string in %d typed val\n", (v ? CST_VAL_TYPE(v) : -1))
176   Вызывает cst_error()
178 Возвращает 0
```

<a id="sym-332052"></a>

## val_car

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 181 · function

```
const cst_val * val_car(const cst_val * v)
```

AST · строки 181–192

```
183 Если (v && cst_val_consp(v))
184   Возвращает CST_VAL_CAR(v)
185 Иначе
187   Вызывает cst_errmsg("VAL: tried to access car in %d typed val\n", (v ? CST_VAL_TYPE(v) : -1))
189   Вызывает cst_error()
191 Возвращает 0
```

<a id="sym-332053"></a>

## val_cdr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 194 · function

```
const cst_val * val_cdr(const cst_val * v)
```

AST · строки 194–205

```
196 Если (v && cst_val_consp(v))
197   Возвращает CST_VAL_CDR(v)
198 Иначе
200   Вызывает cst_errmsg("VAL: tried to access cdr in %d typed val\n", (v ? CST_VAL_TYPE(v) : -1))
202   Вызывает cst_error()
204 Возвращает 0
```

<a id="sym-332054"></a>

## val_generic

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 207 · function

```
void * val_generic(const cst_val * v,int type,const char * stype)
```

AST · строки 207–219

```
209 Если (v && CST_VAL_TYPE(v) == type)
210   Возвращает CST_VAL_VOID(v)
211 Иначе
213   Вызывает cst_errmsg("VAL: tried to access %s in %d type val\n", stype, (v ? CST_VAL_TYPE(v) : -1))
216   Вызывает cst_error()
218 Возвращает NULL
```

<a id="sym-332055"></a>

## val_void

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 221 · function

```
void * val_void(const cst_val * v)
```

AST · строки 221–236

```
224 Если ((v == NULL) || (CST_VAL_TYPE(v) == CST_VAL_TYPE_CONS) || (CST_VAL_TYPE(v) == CST_VAL_TYPE_INT) || (CST_VAL_TYPE(v) == CST_VAL_TYPE_FLOAT))
229   Вызывает cst_errmsg("VAL: tried to access void in %d typed val\n", (v ? CST_VAL_TYPE(v) : -1))
231   Вызывает cst_error()
232   Возвращает NULL
234 Иначе
235   Возвращает CST_VAL_VOID(v)
```

<a id="sym-332056"></a>

## cst_val_consp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 238 · function

```
int cst_val_consp(const cst_val * v)
```

AST · строки 238–264

```
244 Ветка препроцессора — #if 0
245   Объявляет — void *t;
246   Объявляет — int t1;
249   Записывает в t значение CST_VAL_CAR(v)
250   Записывает в t1 значение *(int *)&t
252   Если ((t1&0x1) == 0)
253     Возвращает TRUE
254   Иначе
255     Возвращает FALSE
257 Объявляет — const cst_val_atom *t;
259 Записывает в t значение (const cst_val_atom *)v
260 Если (t->type % 2 == 0)
261   Возвращает TRUE
262 Иначе
263   Возвращает FALSE
```

<a id="sym-332057"></a>

## set_cdr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 266 · function

```
const cst_val * set_cdr(cst_val * v1,const cst_val * v2)
```

AST · строки 266–286

```
270 Если (!cst_val_consp(v1))
272   Вызывает cst_errmsg("VAL: tried to set cdr of non-consp cell\n")
273   Вызывает cst_error()
274   Возвращает NULL
276 Иначе
278   Если (CST_VAL_CDR(v1))
280     Вызывает val_dec_refcount(CST_VAL_CDR(v1))
281     Вызывает val_inc_refcount(v1)
283   Записывает в CST_VAL_CDR(v1) значение (cst_val *)v2
285 Возвращает v1
```

<a id="sym-332058"></a>

## set_car

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 288 · function

```
const cst_val * set_car(cst_val * v1,const cst_val * v2)
```

AST · строки 288–305

```
292 Если (!cst_val_consp(v1))
294   Вызывает cst_errmsg("VAL: tried to set car of non-consp cell\n")
295   Вызывает cst_error()
296   Возвращает NULL
298 Иначе
300   Вызывает val_dec_refcount(CST_VAL_CAR(v1))
301   Вызывает val_inc_refcount(v1)
302   Записывает в CST_VAL_CAR(v1) значение (cst_val *)v2
304 Возвращает v1
```

<a id="sym-332059"></a>

## val_print

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 307 · function

```
void val_print(cst_file fd,const cst_val * v)
```

AST · строки 307–340

```
309 Объявляет — const cst_val *p;
311 Если (v == NULL)
312   Вызывает cst_fprintf(fd,"[null]")
313 Иначе
313   Если (CST_VAL_TYPE(v) == CST_VAL_TYPE_INT)
314     Вызывает cst_fprintf(fd,"%d",val_int(v))
315   Иначе
315     Если (CST_VAL_TYPE(v) == CST_VAL_TYPE_FLOAT)
316       Вызывает cst_fprintf(fd,"%f",val_float(v))
317     Иначе
317       Если (CST_VAL_TYPE(v) == CST_VAL_TYPE_STRING)
318         Вызывает cst_fprintf(fd,"%s",val_string(v))
319       Иначе
319         Если (cst_val_consp(v))
321           Вызывает cst_fprintf(fd,"(")
322           Цикл — for (p=v; p; )
324             Вызывает val_print(fd,val_car(p))
325             Записывает в p значение val_cdr(p)
326             Если (p)
327               Вызывает cst_fprintf(fd," ")
328             Если (p && !cst_val_consp(p))
330               Вызывает cst_fprintf(fd,". ")
331               Вызывает val_print(fd,p)
332               Выходит из ближайшего цикла или switch — break;
335           Вызывает cst_fprintf(fd,")")
337         Иначе
338           Вызывает cst_fprintf(fd,"[Val %s 0x%p]", cst_val_defs[CST_VAL_TYPE(v)/2].name,CST_VAL_VOID(v))
```

<a id="sym-332060"></a>

## val_reverse

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 342 · function

```
cst_val * val_reverse(cst_val * l)
```

AST · строки 342–351

```
344 Объявляет — cst_val *n,*np,*nl;
345 Цикл — for (nl=0,n=l; n; nl=n,n=np)
347   Записывает в np значение CST_VAL_CDR(n)
348   Записывает в CST_VAL_CDR(n) значение nl
350 Возвращает nl
```

<a id="sym-332061"></a>

## val_append

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 353 · function

```
cst_val * val_append(cst_val * l1,cst_val * l2)
```

AST · строки 353–366

```
356 Объявляет — cst_val *t;
358 Если (l1 == 0)
359   Возвращает l2
360 Иначе
362   Цикл — for (t=l1; val_cdr(t); t=CST_VAL_CDR(t))
362     Операция — ;
363   Записывает в CST_VAL_CDR(t) значение l2
364   Возвращает l1
```

<a id="sym-332062"></a>

## val_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 368 · function

```
int val_length(const cst_val * l)
```

AST · строки 368–377

```
370 Объявляет — const cst_val *n;
371 Объявляет — int i;
373 Цикл — for (i=0,n=l; n; n=val_cdr(n))
374   Операция — i++
376 Возвращает i
```

<a id="sym-332063"></a>

## val_equal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 379 · function

```
int val_equal(const cst_val * v1,const cst_val * v2)
```

AST · строки 379–401

```
381 Если (v1 == v2)
382   Возвращает TRUE
383 Иначе
383   Если (v1 == 0)
384     Возвращает FALSE
385   Иначе
385     Если (CST_VAL_TYPE(v1) == CST_VAL_TYPE(v2))
387       Если (cst_val_consp(v1))
388         Возвращает ((val_equal(val_car(v1),val_car(v2))) && (val_equal(val_cdr(v1),val_cdr(v2))))
390       Иначе
390         Если (CST_VAL_TYPE(v1) == CST_VAL_TYPE_INT)
391           Возвращает (val_int(v1) == val_int(v2))
392         Иначе
392           Если (CST_VAL_TYPE(v1) == CST_VAL_TYPE_FLOAT)
393             Возвращает (val_float(v1) == val_float(v2))
394           Иначе
394             Если (CST_VAL_TYPE(v1) == CST_VAL_TYPE_STRING)
395               Возвращает (cst_streq(CST_VAL_STRING(v1),CST_VAL_STRING(v2)))
396             Иначе
397               Возвращает CST_VAL_VOID(v1) == CST_VAL_VOID(v2)
399     Иначе
400       Возвращает FALSE
```

<a id="sym-332064"></a>

## val_less

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 403 · function

```
int val_less(const cst_val * v1,const cst_val * v2)
```

AST · строки 403–406

```
405 Возвращает val_float(v1) < val_float(v2)
```

<a id="sym-332065"></a>

## val_greater

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 408 · function

```
int val_greater(const cst_val * v1,const cst_val * v2)
```

AST · строки 408–411

```
410 Возвращает val_float(v1) > val_float(v2)
```

<a id="sym-332066"></a>

## val_member

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 413 · function

```
int val_member(const cst_val * v1,const cst_val * l)
```

AST · строки 413–423

```
415 Объявляет — const cst_val *i;
417 Цикл — for (i=l; i; i=val_cdr(i))
419   Если (val_equal(val_car(i),v1))
420     Возвращает TRUE
422 Возвращает FALSE
```

<a id="sym-332067"></a>

## val_member_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 425 · function

```
int val_member_string(const char * v1,const cst_val * l)
```

AST · строки 425–435

```
427 Объявляет — const cst_val *i;
429 Цикл — for (i=l; i; i=val_cdr(i))
431   Если (cst_streq(v1,val_string(val_car(i))))
432     Возвращает TRUE
434 Возвращает FALSE
```

<a id="sym-332068"></a>

## val_inc_refcount

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 437 · function

```
cst_val * val_inc_refcount(const cst_val * b)
```

AST · строки 437–451

```
439 Объявляет — cst_val *wb;
443 Записывает в wb значение (cst_val *)(void *)b
445 Если (CST_VAL_REFCOUNT(wb) == -1)
447   Возвращает wb
448 Иначе
448   Если (!cst_val_consp(wb))
449     Обновляет CST_VAL_REFCOUNT(wb) операцией += с 1
450 Возвращает wb
```

<a id="sym-332069"></a>

## val_dec_refcount

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 453 · function

```
int val_dec_refcount(const cst_val * b)
```

AST · строки 453–476

```
455 Объявляет — cst_val *wb;
457 Записывает в wb значение (cst_val *)(void *)b
459 Если (CST_VAL_REFCOUNT(wb) == -1)
461   Возвращает -1
462 Иначе
462   Если (cst_val_consp(wb))
463     Возвращает 0
464   Иначе
464     Если (CST_VAL_REFCOUNT(wb) == 0)
469       Возвращает 0
471     Иначе
473       Обновляет CST_VAL_REFCOUNT(wb) операцией -= с 1
474       Возвращает CST_VAL_REFCOUNT(wb)
```

<a id="sym-332070"></a>

## utf8_sequence_length

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 479 · function

```
int utf8_sequence_length(char c0)
```

AST · строки 479–487

```
486 Возвращает (( 0xE5000000 >> (( c0 >> 3 ) & 0x1E )) & 3 ) + 1
```

<a id="sym-332071"></a>

## cst_utf8_explode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 489 · function

```
cst_val * cst_utf8_explode(const cst_string * utf8string)
```

AST · строки 489–507

```
492 Объявляет — cst_val *chars=NULL;
494 Объявляет — const unsigned char *str = (const unsigned char*)utf8string;
495 Объявляет — char utf8char[5];
496 Объявляет — char c0;
497 Объявляет — int charlength;
499 Цикл с условием — while ((c0 = *str))
501   Записывает в charlength значение utf8_sequence_length(c0)
502   Вызывает cst_snprintf(utf8char, charlength + 1, "%s", str)
503   Записывает в chars значение cons_val(string_val(utf8char),chars)
504   Обновляет str операцией += с charlength
506 Возвращает val_reverse(chars)
```

<a id="sym-332072"></a>

## utf8_ord

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 509 · function

```
int utf8_ord(const char * utf8_seq)
```

AST · строки 509–562

```
511 Объявляет — unsigned int len;
512 Объявляет — int ord;
514 Объявляет — unsigned char c0, c1, c2, c3;
515 Записывает в c0 значение utf8_seq[0]
516 Записывает в len значение utf8_sequence_length(c0)
520 Если ( (len == 0) || (len != strlen(utf8_seq)))
522   Возвращает -1
525 Если (len == 1)
527   Возвращает c0
530 Записывает в c1 значение utf8_seq[1]
531 Если (len == 2)
532   Записывает в ord значение ((c0 & 0x1F) << 6) | (c1 & 0x3F)
533   Если (ord < 0x80)
534     Возвращает -1
535   Возвращает ord
538 Записывает в c2 значение utf8_seq[2]
539 Если (len == 3)
540   Если ((c2 & 0xC0) != 0x80)
541     Возвращает -1
542   Записывает в ord значение ((c0 & 0x0F) << 12) | ((c1 & 0x3F) << 6) | (c2 & 0x3F)
543   Если (ord < 0x800 || (ord >= 0xD800 && ord <= 0xDFFF))
545     Возвращает -1
546   Возвращает ord
549 Записывает в c3 значение utf8_seq[3]
550 Если (len == 4)
551   Если ((c3 & 0xC0) != 0x80)
552     Возвращает -1
553   Записывает в ord значение ((c0 & 0x7) << 18) | ((c1 & 0x3F) << 12) | ((c2 & 0x3F) << 6) | (c3 & 0x3F)
556   Если (ord < 0x10000 || ord > 0x10FFFF)
557     Возвращает -1
558   Возвращает ord
561 Возвращает -1
```

<a id="sym-332073"></a>

## cst_utf8_ord

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 564 · function

```
cst_val * cst_utf8_ord(const cst_val * utf8_char)
```

AST · строки 564–567

```
565 Объявляет — const char *ch=(const char *)val_string(utf8_char);
566 Возвращает int_val(utf8_ord(ch))
```

<a id="sym-332074"></a>

## cst_utf8_ord_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 568 · function

```
int cst_utf8_ord_string(const char * utf8_char)
```

Возвращает результат utf8_ord с аргументами utf8_char. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 568–571

```
570 Возвращает utf8_ord(utf8_char)
```

<a id="sym-332075"></a>

## utf8_chr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 573 · function

```
int utf8_chr(int ord,char * utf8char)
```

AST · строки 573–629

```
575 Объявляет — unsigned int utf8len;
576 Объявляет — int i = 0;
578 Если (ord < 0x80)
579   Записывает в utf8len значение 1
580 Иначе
580   Если (ord < 0x800)
581     Записывает в utf8len значение 2
582   Иначе
582     Если (ord <= 0xFFFF)
583       Записывает в utf8len значение 3
584     Иначе
584       Если (ord <= 0x200000)
585         Записывает в utf8len значение 4
586       Иначе
588         Записывает в utf8len значение 2
589         Записывает в ord значение 0xFFFD
592 Записывает в i значение utf8len
593 Записывает в utf8char[i--] значение 0
595 Выбор ветви — switch (utf8len)
597   Ветка 6
598     Записывает в utf8char[i--] значение (ord | 0x80) & 0xBF
599     Обновляет ord операцией >>= с 6
600   Ветка 5
601     Записывает в utf8char[i--] значение (ord | 0x80) & 0xBF
602     Обновляет ord операцией >>= с 6
603   Ветка 4
604     Записывает в utf8char[i--] значение (ord | 0x80) & 0xBF
605     Обновляет ord операцией >>= с 6
606   Ветка 3
607     Записывает в utf8char[i--] значение (ord | 0x80) & 0xBF
608     Обновляет ord операцией >>= с 6
609   Ветка 2
610     Записывает в utf8char[i--] значение (ord | 0x80) & 0xBF
611     Обновляет ord операцией >>= с 6
612   Ветка 1
613     Выбор ветви — switch (utf8len)
614       Ветка 0
615       Ветка 1
616         Записывает в utf8char[i--] значение ord
617         Выходит из ближайшего цикла или switch — break;
618       Ветка 2
619         Записывает в utf8char[i--] значение ord | 0xC0
620         Выходит из ближайшего цикла или switch — break;
621       Ветка 3
622         Записывает в utf8char[i--] значение ord | 0xE0
623         Выходит из ближайшего цикла или switch — break;
624       Ветка 4
625         Записывает в utf8char[i--] значение ord | 0xF0
628 Возвращает utf8len
```

<a id="sym-332076"></a>

## cst_utf8_chr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 631 · function

```
cst_val * cst_utf8_chr(const cst_val * ord)
```

AST · строки 631–641

```
632 Объявляет — char ch[5];
633 Объявляет — int utf8len;
635 Записывает в utf8len значение utf8_chr(val_int(ord),ch)
636 Если (utf8len == 0)
637   Возвращает 0
640 Возвращает string_val(ch)
```

<a id="sym-332077"></a>

## val_stringp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 643 · function

```
int val_stringp(const cst_val * v)
```

AST · строки 643–651

```
645 Если (cst_val_consp(v))
646   Возвращает FALSE
647 Иначе
647   Если (CST_VAL_TYPE(v) == CST_VAL_TYPE_STRING)
648     Возвращает TRUE
649   Иначе
650     Возвращает FALSE
```

<a id="sym-332078"></a>

## val_assoc_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 653 · function

```
const cst_val * val_assoc_string(const char * v1,const cst_val * al)
```

AST · строки 653–663

```
655 Объявляет — const cst_val *i;
657 Цикл — for (i=al; i; i=val_cdr(i))
659   Если (cst_streq(v1,val_string(val_car(val_car(i)))))
660     Возвращает val_car(i)
662 Возвращает NULL
```

<a id="sym-332079"></a>

## cst_implode

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 665 · function

```
cst_string * cst_implode(const cst_val * sl)
```

AST · строки 665–687

```
667 Объявляет — const cst_val *v;
668 Объявляет — int l=0;
669 Объявляет — char *s;
671 Цикл — for (v=sl; v; v=val_cdr(v))
673   Если (val_stringp(val_car(v)))
674     Обновляет l операцией += с cst_strlen(val_string(val_car(v)))
677 Записывает в s значение cst_alloc(cst_string,l+1)
679 Цикл — for (v=sl; v; v=val_cdr(v))
681   Если (val_stringp(val_car(v)))
682     Вызывает cst_sprintf(s,"%s%s",s,val_string(val_car(v)))
686 Возвращает s
```

<a id="sym-332080"></a>

## val_readlist_string

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val.c, строка 689 · function

```
cst_val * val_readlist_string(const char * str)
```

AST · строки 689–710

```
691 Объявляет — cst_tokenstream *ts;
692 Объявляет — cst_val *v = NULL;
693 Объявляет — const char *p;
695 Записывает в ts значение ts_open_string(str, cst_ts_default_whitespacesymbols, "", "", "")
701 Цикл с условием — while (!ts_eof(ts))
703   Записывает в p значение ts_get(ts)
704   Записывает в v значение cons_val(string_val(p),v)
707 Вызывает ts_close(ts)
709 Возвращает val_reverse(v)
```

<a id="sym-332081"></a>

## val_int_n

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val_const.c, строка 152 · function

```
const cst_val * val_int_n(int n)
```

AST · строки 152–158

```
154 Если (n < val_int_const_max)
155   Возвращает val_int_const[n]
156 Иначе
157   Возвращает val_int_const[val_int_const_max-1]
```

<a id="sym-332082"></a>

## val_string_n

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val_const.c, строка 162 · function

```
const cst_val * val_string_n(int n)
```

AST · строки 162–170

```
164 Если (n < 0)
165   Возвращает val_string_const[0]
166 Иначе
166   Если (n < val_int_const_max)
167     Возвращает val_string_const[n]
168   Иначе
169     Возвращает val_string_const[val_int_const_max-1]
```

<a id="sym-332083"></a>

## CST_VAL_REGISTER_TYPE_NODEL

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_val_user.c, строка 62 · prototype

```
CST_VAL_REGISTER_TYPE_NODEL(userdata,cst_userdata)
```

[Одноимённые определения макроса](macros.md#macro-195)

<a id="sym-332084"></a>

## cst_cstr2wstr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_wchar.c, строка 44 · function

```
wchar_t * cst_cstr2wstr(const char * s)
```

AST · строки 44–60

```
47 Объявляет — int i,l;
48 Объявляет — wchar_t *w;
50 Записывает в l значение cst_strlen(s)
51 Записывает в w значение cst_alloc(wchar_t,l+1)
53 Цикл — for (i=0; i<l; i++)
55   Записывает в w[i] значение (wchar_t)s[i]
57 Записывает в w[i] значение (wchar_t)'\0'
59 Возвращает w
```

<a id="sym-332085"></a>

## cst_wstr2cstr

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/utils/cst_wchar.c, строка 62 · function

```
char * cst_wstr2cstr(const wchar_t * w)
```

AST с фрагментами · строки 62–77

```
64 Объявляет — int i,l;
65 Объявляет — char *s;
67 Записывает в l значение cst_wstrlen(w)
68 Записывает в s значение cst_alloc(char,l+1)
70 Цикл — for (i=0; i<l; i++)
72   Записывает в s[i] значение (char)w[i]
74 Записывает в s[i] значение (wchar_t)'\0'
76 Возвращает s
```

<a id="sym-332086"></a>

## CST_VAL_REGISTER_TYPE_NODEL

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 69 · prototype

```
CST_VAL_REGISTER_TYPE_NODEL(clunit_db,cst_clunit_db)
```

[Одноимённые определения макроса](macros.md#macro-195)

<a id="sym-332087"></a>

## cl_cand

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 73 · prototype

```
cst_vit_cand * cl_cand(cst_item * i,struct cst_viterbi_struct * vd)
```

Реализация для этой записи пока не установлена.

<a id="sym-332088"></a>

## cl_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 75 · prototype

```
cst_vit_path * cl_path(cst_vit_path * p,cst_vit_cand * c,cst_viterbi * vd)
```

[Разбор связанной реализации](symbols-0333.md#sym-332099)

<a id="sym-332089"></a>

## clunit_get_tree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 78 · prototype

```
const cst_cart * clunit_get_tree(cst_clunit_db * cludb,const char * name)
```

[Разбор связанной реализации](symbols-0333.md#sym-332105)

<a id="sym-332090"></a>

## clunit_set_unit_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 79 · prototype

```
void clunit_set_unit_name(cst_item * s,cst_clunit_db * clunit_db)
```

[Разбор связанной реализации](symbols-0333.md#sym-332106)

<a id="sym-332091"></a>

## optimal_couple_frame

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 82 · prototype

```
int optimal_couple_frame(cst_clunit_db * cludb,int u0,int u1,cst_distfunc dfunc,int bestsofar)
```

[Разбор связанной реализации](symbols-0333.md#sym-332100)

<a id="sym-332092"></a>

## optimal_couple

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 84 · prototype

```
int optimal_couple(cst_clunit_db * cludb,int u0,int u1,int * u0_move,int * u1_move,cst_distfunc dfunc)
```

[Разбор связанной реализации](symbols-0333.md#sym-332101)

<a id="sym-332093"></a>

## frame_distance

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 88 · prototype

```
int frame_distance(const cst_clunit_db * cludb,int a,int b,const int * join_weights,int order,int best)
```

[Разбор связанной реализации](symbols-0333.md#sym-332102)

<a id="sym-332094"></a>

## frame_distanceb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 93 · prototype

```
int frame_distanceb(const cst_clunit_db * cludb,int a,int b,const int * join_weights,int order,int best)
```

[Разбор связанной реализации](symbols-0333.md#sym-332103)

<a id="sym-332095"></a>

## clunits_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 100 · function

```
cst_utterance * clunits_synth(cst_utterance * utt)
```

AST · строки 100–107

```
103 Вызывает clunits_select(utt)
104 Вызывает join_units(utt)
106 Возвращает utt
```

<a id="sym-332096"></a>

## clunits_dump_units

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 109 · function

```
cst_utterance * clunits_dump_units(cst_utterance * utt)
```

AST · строки 109–130

```
111 Объявляет — cst_clunit_db *clunit_db;
112 Объявляет — cst_item *s, *u;
113 Объявляет — int unit_entry;
115 Записывает в clunit_db значение val_clunit_db(feat_val(utt->features,"clunit_db"))
116 Цикл — for (s = relation_head(utt_relation(utt,"Segment")); s; s = item_next(s))
118   Записывает в u значение item_daughter(s)
119   Записывает в unit_entry значение item_feat_int(u,"unit_entry")
120   Вызывает cst_dbgmsg("for %s end %f selected %d %s start move %d end move %d\n", item_name(s), item_feat_float(s,"end"), unit_entry, item_name(u), item_feat_int(u,"unit_start") - clunit_db->units[unit_entry].start, item_feat_int(u,"unit_end") - clunit_db->units[unit_entry].end)
129 Возвращает utt
```

<a id="sym-332097"></a>

## clunits_select

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 132 · function

```
cst_utterance * clunits_select(cst_utterance * utt)
```

AST · строки 132–208

```
134 Объявляет — cst_viterbi *vd;
135 Объявляет — cst_relation *units,*segs;
136 Объявляет — cst_item *s,*u;
137 Объявляет — cst_clunit_db *clunit_db;
138 Объявляет — int unit_entry;
140 Записывает в segs значение utt_relation(utt,"Segment")
141 Записывает в vd значение new_viterbi(cl_cand,cl_path)
142 Записывает в vd->num_states значение -1
143 Записывает в vd->big_is_good значение FALSE
144 Вызывает feat_set(vd->f,"clunit_db",feat_val(utt->features,"clunit_db"))
145 Записывает в clunit_db значение val_clunit_db(feat_val(vd->f,"clunit_db"))
146 Вызывает utt_set_feat(utt,"sts_list",sts_list_val(clunit_db->sts))
148 Цикл — for (s=relation_head(segs); s; s=item_next(s))
149   Вызывает clunit_set_unit_name(s,clunit_db)
151 Вызывает viterbi_initialise(vd,segs)
152 Вызывает viterbi_decode(vd)
153 Если (!viterbi_result(vd,"selected_unit"))
155   Вызывает cst_errmsg("clunits: can't find path\n")
156   Вызывает cst_error()
158 Вызывает viterbi_copy_feature(vd, "unit_prev_move")
159 Вызывает viterbi_copy_feature(vd, "unit_this_move")
160 Вызывает delete_viterbi(vd)
163 Записывает в units значение utt_relation_create(utt,"Unit")
164 Цикл — for (s=relation_head(segs); s; s=item_next(s))
166   Записывает в u значение relation_append(units,NULL)
167   Вызывает item_set_string(u,"name",item_name(s))
169   Записывает в unit_entry значение item_feat_int(s,"selected_unit")
172   Вызывает item_set(u,"unit_entry",item_feat(s,"selected_unit"))
173   Вызывает item_set(u,"clunit_name",item_feat(s,"clunit_name"))
174   Ветка препроцессора — #if 0
175     Вызывает printf("awb_debug %s\n",item_feat_string(u,"clunit_name"))
179   Если (item_feat_present(s, "unit_this_move"))
180     Вызывает item_set_int(u,"unit_start", item_feat_int(s, "unit_this_move"))
181   Иначе
182     Вызывает item_set_int(u,"unit_start",clunit_db->units[unit_entry].start)
184   Если (item_next(s) && item_feat_present(item_next(s), "unit_prev_move"))
185     Вызывает item_set_int(u,"unit_end", item_feat_int(item_next(s), "unit_prev_move"))
186   Иначе
187     Вызывает item_set_int(u,"unit_end",clunit_db->units[unit_entry].end)
189   Если (item_feat_int(u,"unit_start") > item_feat_int(u, "unit_end"))
192     Вызывает cst_errmsg("start %d end %d\n", item_feat_int(u,"unit_start"), item_feat_int(u, "unit_end"))
197   Вызывает DPRINTF(0, ("selected %d=%s_%d %d %d\n", unit_entry, UNIT_TYPE(clunit_db,unit_entry), UNIT_INDEX(clunit_db,unit_entry), item_feat_int(u,"unit_start"), item_feat_int(u, "unit_end")))
203   Вызывает item_set_int(u,"target_end", (int)(item_feat_float(s,"end")*clunit_db->sts->sample_rate))
207 Возвращает utt
```

<a id="sym-332098"></a>

## cl_cand

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 215 · function

```
cst_vit_cand * cl_cand(cst_item * i,cst_viterbi * vd)
```

AST · строки 215–273

```
217 Объявляет — const char *unit_type;
218 Объявляет — unsigned short nu;
219 Объявляет — int idx;
220 Объявляет — int e;
221 Объявляет — const cst_val *clist,*c;
222 Объявляет — cst_vit_cand *p,*all,*gt,*lc;
223 Объявляет — cst_clunit_db *clunit_db;
224 Объявляет — int ccc;
226 Записывает в clunit_db значение val_clunit_db(feat_val(vd->f,"clunit_db"))
227 Записывает в unit_type значение item_feat_string(i,"clunit_name")
230 Записывает в clist значение cart_interpret(i,clunit_get_tree(clunit_db,unit_type))
232 Записывает в all значение 0
232 Записывает в ccc значение clunits_target_weight
233 Цикл — for (c=clist; c; c=val_cdr(c))
235   Записывает в idx значение clunit_get_unit_index(clunit_db, unit_type, val_int(val_car(c)))
236   Записывает в p значение new_vit_cand()
237   Записывает в p->next значение all
238   Записывает в p->item значение i
239   Записывает в p->score значение ccc
240   Обновляет ccc операцией += с clunits_target_weight
241   Вызывает vit_cand_set_int(p,idx)
242   Записывает в all значение p
245 Если ((clunit_db->extend_selections > 0) && (item_prev(i)))
247   Записывает в lc значение val_vit_cand(item_feat(item_prev(i),"clunit_cands"))
248   Цикл — for (e=0; lc && (e < clunit_db->extend_selections); lc=lc->next)
250     Записывает в nu значение clunit_db->units[lc->ival].next
251     Если (nu == CLUNIT_NONE)
252       Переходит к следующей итерации — continue;
253     Цикл — for (gt=all; gt; gt=gt->next)
254       Если (nu == gt->ival)
255         Выходит из ближайшего цикла или switch — break;
256     Если ((gt == 0) && (clunit_db->units[nu].type == clunit_db->units[all->ival].type))
260       Записывает в p значение new_vit_cand()
261       Записывает в p->next значение all
262       Записывает в p->item значение i
263       Записывает в p->score значение 0
264       Вызывает vit_cand_set_int(p, nu)
265       Записывает в all значение p
266       Операция — e++
270 Вызывает item_set(i,"clunit_cands",vit_cand_val(all))
272 Возвращает all
```

<a id="sym-332099"></a>

## cl_path

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 275 · function

```
cst_vit_path * cl_path(cst_vit_path * p,cst_vit_cand * c,cst_viterbi * vd)
```

AST · строки 275–328

```
279 Объявляет — int cost;
280 Объявляет — cst_vit_path *np;
281 Объявляет — cst_clunit_db *cludb;
282 Объявляет — cst_distfunc dfunc;
283 Объявляет — int u0,u1;
284 Объявляет — int u0_move = -1, u1_move = -1;
286 Записывает в np значение new_vit_path()
287 Записывает в cludb значение val_clunit_db(feat_val(vd->f,"clunit_db"))
288 Если (cludb->mcep->sts)
289   Записывает в dfunc значение frame_distance
290 Иначе
290   Если (cludb->mcep->sts_paged)
291     Записывает в dfunc значение frame_distance
292   Иначе
292     Если (cludb->mcep->frames)
293       Записывает в dfunc значение frame_distance
294     Иначе
295       Записывает в dfunc значение frame_distanceb
297 Записывает в np->cand значение c
298 Записывает в np->from значение p
300 Если ((p==0) || (p->cand == 0))
301   Записывает в cost значение 0
302 Иначе
304   Записывает в u0 значение p->cand->ival
305   Записывает в u1 значение c->ival
306   Если (cludb->optimal_coupling == 1)
307     Если (np->f == NULL)
308       Записывает в np->f значение new_features()
309     Записывает в cost значение optimal_couple(cludb, u0, u1, &u0_move, &u1_move, dfunc)
310     Если (u0_move != -1)
311       Вызывает feat_set(np->f, "unit_prev_move", int_val(u0_move))
312     Если (u1_move != -1)
313       Вызывает feat_set(np->f, "unit_this_move", int_val(u1_move))
314   Иначе
314     Если (cludb->optimal_coupling == 2)
315       Записывает в cost значение optimal_couple_frame(cludb, u0, u1, dfunc, INT_MAX)
316     Иначе
317       Записывает в cost значение 0
320 Обновляет cost операцией *= с 1
321 Записывает в np->state значение c->pos
322 Если (p==0)
323   Записывает в np->score значение cost + c->score
324 Иначе
325   Записывает в np->score значение cost + c->score + p->score
327 Возвращает np
```

<a id="sym-332100"></a>

## optimal_couple_frame

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 330 · function

```
int optimal_couple_frame(cst_clunit_db * cludb,int u0,int u1,cst_distfunc dfunc,int bestsofar)
```

AST · строки 330–350

```
334 Объявляет — int a,b;
336 Если (cludb->units[u1].prev == u0)
337   Возвращает 0
339 Если (cludb->units[u0].next != CLUNIT_NONE)
340   Записывает в a значение cludb->units[u0].end
341 Иначе
342   Записывает в a значение cludb->units[u0].end-1
343 Записывает в b значение cludb->units[u1].start
345 Возвращает (*dfunc)(cludb, a, b, cludb->join_weights, cludb->mcep->num_channels,bestsofar) + abs(get_frame_size(cludb->sts, a) - get_frame_size(cludb->sts,b)) * cludb->f0_weight
```

<a id="sym-332101"></a>

## optimal_couple

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 352 · function

```
int optimal_couple(cst_clunit_db * cludb,int u0,int u1,int * u0_move,int * u1_move,cst_distfunc dfunc)
```

AST · строки 352–440

```
357 Объявляет — int a,b;
358 Объявляет — int u1_p;
359 Объявляет — int i, fcount;
360 Объявляет — int u0_st, u1_p_st, u0_end, u1_p_end;
361 Объявляет — int best_u0, best_u1_p;
362 Объявляет — int dist, best_val;
364 Записывает в u1_p значение cludb->units[u1].prev
366 Если (u1_p == u0)
367   Возвращает 0
368 Если (u1_p == CLUNIT_NONE || cludb->units[u0].phone != cludb->units[u1_p].phone)
369   Возвращает 10 * optimal_couple_frame(cludb, u0, u1, dfunc,INT_MAX)
371 Вызывает DPRINTF(1,("optimal_coupling %s_%d (%d,%d) %s_%d (%d,%d)\n", UNIT_TYPE(cludb,u0), UNIT_INDEX(cludb,u0), cludb->units[u0].start, cludb->units[u0].end, UNIT_TYPE(cludb,u1), UNIT_INDEX(cludb,u1), cludb->units[u1].start, cludb->units[u1].end))
379 Записывает в u0_end значение cludb->units[u0].end - cludb->units[u0].start
380 Записывает в u1_p_end значение cludb->units[u1_p].end - cludb->units[u1_p].start
382 Записывает в u0_st значение u0_end / 3
383 Записывает в u1_p_st значение u1_p_end / 3
385 Если ((u0_end - u0_st) < (u1_p_end - u1_p_st))
387   Записывает в fcount значение u0_end - u0_st
390 Иначе
392   Записывает в fcount значение u1_p_end - u1_p_st
396 Вызывает DPRINTF(1,("%s == %s, sliding u0:(%d,%d) u1:(%d,%d)\n", UNIT_TYPE(cludb,u0), UNIT_TYPE(cludb,u1_p), u0_st, u0_end, u1_p_st, u1_p_end))
401 Записывает в best_u0 значение u0_end
402 Записывает в best_u1_p значение u1_p_end
403 Записывает в best_val значение INT_MAX
405 Цикл — for (i = 0; i < fcount; ++i)
406   Записывает в a значение cludb->units[u0].start + u0_st + i
407   Записывает в b значение cludb->units[u1_p].start + u1_p_st + i
409   Записывает в dist значение (*dfunc)(cludb, a, b, cludb->join_weights, cludb->mcep->num_channels, best_val) + abs(get_frame_size(cludb->sts, a) - get_frame_size(cludb->sts,b)) * cludb->f0_weight
417   Если (dist < best_val)
418     Записывает в best_val значение dist
419     Записывает в best_u0 значение u0_st + i
420     Записывает в best_u1_p значение u1_p_st + i
424 Если (best_val == INT_MAX)
425   Записывает в best_val значение BIG_BAD_NUMBER
434 Записывает в *u0_move значение cludb->units[u0].start + best_u0
435 Записывает в *u1_move значение cludb->units[u1_p].start + best_u1_p
436 Вызывает DPRINTF(1,("best_u0 %d = %d best_u1 %d = %d best_val %d\n", best_u0, *u0_move, best_u1_p, *u1_move, best_val))
439 Возвращает 30000 + best_val
```

<a id="sym-332102"></a>

## frame_distance

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 442 · function

```
int frame_distance(const cst_clunit_db * cludb,int a,int b,const int * join_weights,int order,int bestsofar)
```

AST · строки 442–480

```
448 Объявляет — int r,diff;
449 Объявляет — int i;
450 Объявляет — const unsigned short *av, *bv;
452 Записывает в bv значение get_sts_frame(cludb->mcep, b)
453 Записывает в av значение get_sts_frame(cludb->mcep, a)
455 Ветка препроцессора — #if CLUNITS_DEBUG > 2
456   Вызывает cst_dbgmsg("a(%d): ",a)
457   Цикл — for (i = 0; i < order; ++i)
458     Вызывает cst_dbgmsg("%.2f ", (double) av[i] * cludb->mcep->coeff_range / 65536 + cludb->mcep->coeff_min)
461   Вызывает cst_dbgmsg("\n")
462   Вызывает cst_dbgmsg("b(%d): ",b)
463   Цикл — for (i = 0; i < order; ++i)
464     Вызывает cst_dbgmsg("%.2f ", (double) bv[i] * cludb->mcep->coeff_range / 65536 + cludb->mcep->coeff_min)
467   Вызывает cst_dbgmsg("\n")
471 Цикл — for (r = 0, i = 0; i < order; i++)
473   Записывает в diff значение av[i]-bv[i]
474   Обновляет r операцией += с abs(diff) * join_weights[i] / 65536
475   Если (r > bestsofar)
476     Возвращает r
479 Возвращает r
```

<a id="sym-332103"></a>

## frame_distanceb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 482 · function

```
int frame_distanceb(const cst_clunit_db * cludb,int a,int b,const int * join_weights,int order,int bestsofar)
```

AST · строки 482–520

```
488 Объявляет — int r,diff;
489 Объявляет — int i;
490 Объявляет — const unsigned char *av, *bv;
492 Записывает в bv значение get_sts_residual_fixed(cludb->mcep, b)
493 Записывает в av значение get_sts_residual_fixed(cludb->mcep, a)
495 Ветка препроцессора — #if CLUNITS_DEBUG > 2
496   Вызывает cst_dbgmsg("a(%d): ",a)
497   Цикл — for (i = 0; i < order; ++i)
498     Вызывает cst_dbgmsg("%.2f ", (double) av[i] * cludb->mcep->coeff_range / 256 + cludb->mcep->coeff_min)
501   Вызывает cst_dbgmsg("\n")
502   Вызывает cst_dbgmsg("b(%d): ",b)
503   Цикл — for (i = 0; i < order; ++i)
504     Вызывает cst_dbgmsg("%.2f ", (double) bv[i] * cludb->mcep->coeff_range / 256 + cludb->mcep->coeff_min)
507   Вызывает cst_dbgmsg("\n")
511 Цикл — for (r = 0, i = 0; i < order; i++)
513   Записывает в diff значение (av[i]-bv[i]) * 256
514   Обновляет r операцией += с abs(diff) * join_weights[i] / 65536
515   Если (r > bestsofar)
516     Возвращает r
519 Возвращает r
```

<a id="sym-332104"></a>

## clunit_get_unit_type_index

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 522 · function

```
int clunit_get_unit_type_index(cst_clunit_db * cludb,const char * name)
```

AST · строки 522–543

```
524 Объявляет — int start,end,mid,c;
526 Записывает в start значение 0
527 Записывает в end значение cludb->num_types
529 Цикл с условием — while (start < end)
531   Записывает в mid значение (start+end)/2
532   Записывает в c значение strcmp(cludb->types[mid].name,name)
534   Если (c == 0)
535     Возвращает mid
536   Иначе
536     Если (c > 0)
537       Записывает в end значение mid
538     Иначе
539       Записывает в start значение mid + 1
542 Возвращает -1
```

<a id="sym-332105"></a>

## clunit_get_tree

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 545 · function

```
const cst_cart * clunit_get_tree(cst_clunit_db * cludb,const char * name)
```

AST · строки 545–556

```
547 Объявляет — int i;
549 Записывает в i значение clunit_get_unit_type_index(cludb, name)
550 Если (i == -1)
552   Вызывает cst_errmsg("clunits: can't find tree for %s\n",name)
553   Записывает в i значение 0
555 Возвращает cludb->trees[i]
```

<a id="sym-332106"></a>

## clunit_set_unit_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 558 · function

```
void clunit_set_unit_name(cst_item * s,cst_clunit_db * clunit_db)
```

AST · строки 558–576

```
560 Если (clunit_db->unit_name_func)
562   Объявляет — char *cname;
563   Записывает в cname значение (clunit_db->unit_name_func)(s)
564   Вызывает item_set_string(s,"clunit_name",cname)
568   Вызывает cst_free(cname)
570 Иначе
573   Вызывает item_set(s,"clunit_name",item_feat(s,"name"))
```

<a id="sym-332107"></a>

## clunits_ldom_phone_word

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 578 · function

```
char * clunits_ldom_phone_word(cst_item * s)
```

AST с фрагментами · строки 578–608

```
580 Объявляет — const char *name;
581 Объявляет — const char *pname;
582 Объявляет — const char *wname;
583 Объявляет — const char *silence;
584 Объявляет — char *clname;
585 Объявляет — char *dname, *p, *q;
587 Записывает в silence значение val_string(feat_val(item_utt(s)->features,"silence"))
588 Записывает в name значение item_name(s)
589 Если (cst_streq(name,silence))
591   Записывает в pname значение ffeature_string(s,"p.name")
592   Записывает в clname значение cst_alloc(char, cst_strlen(silence)+1+cst_strlen(pname)+1)
593   Вызывает cst_sprintf(clname,"%s_%s",silence,pname)
595 Иначе
598   Записывает в wname значение ffeature_string(s,"R:SylStructure.parent.parent.name")
599   Записывает в dname значение cst_downcase(wname)
600   Цикл — for (q=p=dname; *p != '\0'; p++)
601     Если (*p != '\'')
601       Записывает в *p значение *q++
602   Записывает в *q значение '\0'
603   Записывает в clname значение cst_alloc(char, cst_strlen(name)+1+cst_strlen(dname)+1)
604   Вызывает cst_sprintf(clname,"%s_%s",name,dname)
605   Вызывает cst_free(dname)
607 Возвращает clname
```

<a id="sym-332108"></a>

## clunit_get_unit_index

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 610 · function

```
int clunit_get_unit_index(cst_clunit_db * cludb,const char * unit_type,int instance)
```

AST · строки 610–632

```
614 Объявляет — int i;
616 Записывает в i значение clunit_get_unit_type_index(cludb, unit_type)
617 Если (i == -1)
620   Вызывает cst_errmsg("clunit_get_unit_index: can't find unit type %s, using 0\n", unit_type)
622   Записывает в i значение 0
624 Если (instance >= cludb->types[i].count)
626   Вызывает cst_errmsg("clunit_get_unit_index: can't find instance %d of %s, using 0\n", instance, unit_type)
628   Записывает в instance значение 0
631 Возвращает cludb->types[i].start + instance
```

<a id="sym-332109"></a>

## clunit_get_unit_index_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_clunits.c, строка 634 · function

```
int clunit_get_unit_index_name(cst_clunit_db * cludb,const char * name)
```

AST · строки 634–653

```
637 Объявляет — const char *c;
638 Объявляет — char *type;
639 Объявляет — int idx, i;
641 Записывает в c значение cst_strrchr(name, '_')
642 Если (c == NULL)
644   Вызывает cst_errmsg("clunit_get_unit_index_name: invalid unit name %s\n", name)
645   Возвращает -1
647 Записывает в idx значение atoi(c+1)
648 Записывает в type значение cst_substr(name, 0, c - name)
649 Записывает в i значение clunit_get_unit_index(cludb, type, idx)
650 Вызывает cst_free(type)
652 Возвращает i
```

<a id="sym-332110"></a>

## CST_VAL_REGISTER_TYPE_NODEL

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_diphone.c, строка 50 · prototype

```
CST_VAL_REGISTER_TYPE_NODEL(diphone_db,cst_diphone_db)
```

[Одноимённые определения макроса](macros.md#macro-195)

<a id="sym-332111"></a>

## get_diphone_entry_bsearch

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_diphone.c, строка 53 · prototype

```
int get_diphone_entry_bsearch(const cst_diphone_entry * entries,int start,int end,const char * key)
```

[Разбор связанной реализации](symbols-0333.md#sym-332115)

<a id="sym-332112"></a>

## diphone_synth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_diphone.c, строка 57 · function

```
cst_utterance * diphone_synth(cst_utterance * utt)
```

AST · строки 57–62

```
59 Вызывает get_diphone_units(utt)
60 Вызывает join_units(utt)
61 Возвращает utt
```

<a id="sym-332113"></a>

## get_diphone_units

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_diphone.c, строка 64 · function

```
cst_utterance * get_diphone_units(cst_utterance * utt)
```

AST · строки 64–139

```
67 Объявляет — cst_relation *units;
68 Объявляет — cst_item *s0, *s1, *u;
69 Объявляет — float end0,end1;
70 Объявляет — char diphone_name[22];
71 Объявляет — cst_diphone_db *udb;
72 Объявляет — int unit_entry = -1;
74 Записывает в udb значение val_diphone_db(utt_feat_val(utt,"diphone_db"))
75 Вызывает utt_set_feat(utt,"sts_list",sts_list_val(udb->sts))
77 Записывает в units значение utt_relation_create(utt,"Unit")
79 Цикл — for (s0=relation_head(utt_relation(utt,"Segment")); s0 && item_next(s0); s0=s1)
82   Записывает в s1 значение item_next(s0)
83   Записывает в unit_entry значение -1
84   Если (cst_streq("-",ffeature_string(s0,"ph_vc")) && cst_streq("-",ffeature_string(s0,"R:SylStructure.n.ph_vc")))
87     Вызывает cst_sprintf(diphone_name, "%.10s_-_%.10s", item_name(s0), item_name(s1))
91     Записывает в unit_entry значение get_diphone_entry(udb,diphone_name)
94   Если (unit_entry == -1)
96     Вызывает cst_sprintf(diphone_name, "%.10s-%.10s", item_name(s0), item_name(s1))
101     Записывает в unit_entry значение get_diphone_entry(udb,diphone_name)
104   Если (unit_entry == -1)
106     Вызывает cst_errmsg("flite: udb failed to find entry for: %s\n", diphone_name)
108     Записывает в unit_entry значение 0
112   Записывает в u значение relation_append(units,NULL)
113   Вызывает item_add_daughter(s0,u)
114   Вызывает item_set_string(u,"name",diphone_name)
115   Записывает в end0 значение item_feat_float(s0,"end")
116   Вызывает item_set_int(u,"target_end", (int)(end0*udb->sts->sample_rate))
117   Вызывает item_set_int(u,"unit_entry",unit_entry)
118   Вызывает item_set_int(u,"unit_start",udb->diphones[unit_entry].start_pm)
119   Вызывает item_set_int(u,"unit_end", udb->diphones[unit_entry].start_pm + udb->diphones[unit_entry].pb_pm)
123   Записывает в u значение relation_append(units,NULL)
124   Вызывает item_add_daughter(s1,u)
125   Вызывает item_set_string(u,"name",diphone_name)
126   Записывает в end1 значение item_feat_float(s1,"end")
127   Вызывает item_set_int(u,"target_end",(int)(((end0+end1)/2.0)*udb->sts->sample_rate))
128   Вызывает item_set_int(u,"unit_entry",unit_entry)
129   Вызывает item_set_int(u,"unit_start", udb->diphones[unit_entry].start_pm + udb->diphones[unit_entry].pb_pm)
132   Вызывает item_set_int(u,"unit_end", udb->diphones[unit_entry].start_pm + udb->diphones[unit_entry].pb_pm+ udb->diphones[unit_entry].end_pm)
138 Возвращает utt
```

<a id="sym-332114"></a>

## get_diphone_entry

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_diphone.c, строка 141 · function

```
int get_diphone_entry(cst_diphone_db * udb,const char * name)
```

Возвращает результат get_diphone_entry_bsearch с аргументами udb->diphones,0, udb->num_entries, name. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 141–146

```
143 Возвращает get_diphone_entry_bsearch(udb->diphones,0, udb->num_entries, name)
```

<a id="sym-332115"></a>

## get_diphone_entry_bsearch

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_diphone.c, строка 148 · function

```
int get_diphone_entry_bsearch(const cst_diphone_entry * entries,int start,int end,const char * key)
```

AST · строки 148–169

```
152 Объявляет — int mid,c;
154 Цикл с условием — while (start < end)
156   Записывает в mid значение (start+end)/2
158   Записывает в c значение strcmp(entries[mid].name,key)
160   Если (c == 0)
161     Возвращает mid
162   Иначе
162     Если (c > 0)
163       Записывает в end значение mid
164     Иначе
165       Записывает в start значение mid + 1
168 Возвращает -1
```

<a id="sym-332116"></a>

## lpc2ref

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_reflpc.c, строка 43 · function

```
void lpc2ref(const float * lpc,float * rfc,int order)
```

AST с фрагментами · строки 43–78

```
46 Объявляет — int i,j;
47 Объявляет — float f,ai;
48 Объявляет — float *vo,*vx;
49 Объявляет — float *vn = cst_alloc(float,order);
51 Записывает в i значение order-1
52 Записывает в rfc[i] значение ai = lpc[i]
53 Записывает в f значение 1-ai*ai
54 Операция — i--
56 Цикл — for (j=0; j<=i; j++)
57   Записывает в rfc[j] значение (lpc[j]+((ai*lpc[i-j])))/f
59 Записывает в vo значение rfc
61 Цикл — for ( ;i>0; )
63   Записывает в ai значение vo[i]
64   Записывает в f значение 1-ai*ai
65   Операция — i--
66   Цикл — for (j=0; j<=i; j++)
67     Записывает в vn[j] значение (vo[j]+((ai*vo[i-j])))/f
69   Записывает в rfc[i] значение vn[i]
71   Записывает в vx значение vn
72   Записывает в vn значение vo
73   Записывает в vo значение vx
76 Вызывает cst_free(vn)
```

<a id="sym-332117"></a>

## ref2lpc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_reflpc.c, строка 80 · function

```
void ref2lpc(const float * rfc,float * lpc,int order)
```

AST · строки 80–100

```
85 Объявляет — float a,b;
86 Объявляет — int n,k;
88 Цикл — for (n=0; n < order; n++)
90   Записывает в lpc[n] значение rfc[n]
91   Цикл — for (k=0; 2*(k+1) <= n+1; k++)
93     Записывает в a значение lpc[k]
94     Записывает в b значение lpc[n-(k+1)]
95     Записывает в lpc[k] значение a-b*lpc[n]
96     Записывает в lpc[n-(k+1)] значение b-a*lpc[n]
```

<a id="sym-332118"></a>

## lpc_resynth

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sigpr.c, строка 47 · function

```
cst_wave * lpc_resynth(cst_lpcres * lpcres)
```

AST с фрагментами · строки 47–98

```
49 Объявляет — cst_wave *w;
50 Объявляет — int i,j,r,o,k;
51 Объявляет — int ci,cr;
52 Объявляет — float *outbuf, *lpccoefs;
53 Объявляет — int pm_size_samps;
56 Записывает в w значение new_wave()
57 Вызывает cst_wave_resize(w,lpcres->num_samples,1)
58 Записывает в w->sample_rate значение lpcres->sample_rate
60 Записывает в outbuf значение cst_alloc(float,1+lpcres->num_channels)
62 Записывает в lpccoefs значение cst_alloc(float,lpcres->num_channels)
64 Цикл — for (r=0,o=lpcres->num_channels,i=0; i < lpcres->num_frames; i++)
66   Записывает в pm_size_samps значение lpcres->sizes[i]
69   Цикл — for (k=0; k<lpcres->num_channels; k++)
71     Записывает в lpccoefs[k] значение (float)((((double)lpcres->frames[i][k])/65535.0)* lpcres->lpc_range) + lpcres->lpc_min
79   Цикл — for (j=0; j < pm_size_samps; j++,r++)
81     Записывает в outbuf[o] значение (float)cst_ulaw_to_short(lpcres->residual[r])
82     Записывает в cr значение (o == 0 ? lpcres->num_channels : o-1)
83     Цикл — for (ci=0; ci < lpcres->num_channels; ci++)
85       Обновляет outbuf[o] операцией += с lpccoefs[ci] * outbuf[cr]
86       Записывает в cr значение (cr == 0 ? lpcres->num_channels : cr-1)
88     Записывает в w->samples[r] значение (short)(outbuf[o])
89     Записывает в o значение (o == lpcres->num_channels ? 0 : o+1)
93 Вызывает cst_free(outbuf)
94 Вызывает cst_free(lpccoefs)
96 Возвращает w
```

<a id="sym-332119"></a>

## lpc_resynth_windows

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sigpr.c, строка 100 · function

```
cst_wave * lpc_resynth_windows(cst_lpcres * lpcres)
```

AST с фрагментами · строки 100–149

```
102 Объявляет — cst_wave *w;
103 Объявляет — int i,j,r,o,k;
104 Объявляет — int ci,cr;
105 Объявляет — float *outbuf, *lpccoefs;
106 Объявляет — int pm_size_samps;
109 Записывает в w значение new_wave()
110 Вызывает cst_wave_resize(w,lpcres->num_samples,1)
111 Записывает в w->sample_rate значение lpcres->sample_rate
113 Записывает в outbuf значение cst_alloc(float,1+lpcres->num_channels)
115 Записывает в lpccoefs значение cst_alloc(float,lpcres->num_channels)
117 Цикл — for (r=0,o=lpcres->num_channels,i=0; i < lpcres->num_frames; i++)
119   Записывает в pm_size_samps значение lpcres->sizes[i]
122   Цикл — for (k=0; k<lpcres->num_channels; k++)
124     Записывает в lpccoefs[k] значение ((float)(((double)lpcres->frames[i][k])/65535.0)* lpcres->lpc_range) + lpcres->lpc_min
127   Вызывает memset(outbuf,0,sizeof(float)*(1+lpcres->num_channels))
130   Цикл — for (j=0; j < pm_size_samps; j++,r++)
132     Записывает в outbuf[o] значение (float)cst_ulaw_to_short(lpcres->residual[r])
133     Записывает в cr значение (o == 0 ? lpcres->num_channels : o-1)
134     Цикл — for (ci=0; ci < lpcres->num_channels; ci++)
136       Обновляет outbuf[o] операцией += с lpccoefs[ci] * outbuf[cr]
137       Записывает в cr значение (cr == 0 ? lpcres->num_channels : cr-1)
139     Записывает в w->samples[r] значение (short)(outbuf[o])
140     Записывает в o значение (o == lpcres->num_channels ? 0 : o+1)
144 Вызывает cst_free(outbuf)
145 Вызывает cst_free(lpccoefs)
147 Возвращает w
```

<a id="sym-332120"></a>

## lpc_resynth_fixedpoint

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sigpr.c, строка 186 · function

```
cst_wave * lpc_resynth_fixedpoint(cst_lpcres * lpcres)
```

AST с фрагментами · строки 186–267

```
189 Объявляет — cst_wave *w;
190 Объявляет — int i,j,r,o,k;
191 Объявляет — int stream_mark;
192 Объявляет — int ci,cr;
193 Объявляет — int *outbuf, *lpccoefs;
194 Объявляет — int pm_size_samps, ilpc_min, ilpc_range;
195 Объявляет — int rc = CST_AUDIO_STREAM_CONT;
198 Записывает в w значение new_wave()
199 Вызывает cst_wave_resize(w,lpcres->num_samples,1)
200 Записывает в w->sample_rate значение lpcres->sample_rate
202 Записывает в outbuf значение cst_alloc(int,1+lpcres->num_channels)
204 Записывает в lpccoefs значение cst_alloc(int,lpcres->num_channels)
205 Записывает в ilpc_min значение (int)(lpcres->lpc_min*32768.0)
207 Записывает в ilpc_range значение (int)(lpcres->lpc_range*2048.0)
209 Записывает в stream_mark значение 0
210 Цикл — for (r=0,o=lpcres->num_channels,i=0; (rc == CST_AUDIO_STREAM_CONT) && (i < lpcres->num_frames); i++)
214   Записывает в pm_size_samps значение lpcres->sizes[i]
216   Если (lpcres->delayed_decoding)
219     Вызывает add_residual_g721vuv(lpcres->sizes[i], &lpcres->residual[r], lpcres->sizes[i], lpcres->packed_residuals[i])
226   Цикл — for (k=0; k<lpcres->num_channels; k++)
227     Записывает в lpccoefs[k] значение ((lpcres->frames[i][k]/2*ilpc_range)/2048+ilpc_min)/2
230   Цикл — for (j=0; j < pm_size_samps; j++,r++)
232     Записывает в outbuf[o] значение (int)ulaw_to_short_table[lpcres->residual[r]]
233     Обновляет outbuf[o] операцией *= с 16384
234     Записывает в cr значение (o == 0 ? lpcres->num_channels : o-1)
235     Цикл — for (ci=0; ci < lpcres->num_channels; ci++)
237       Обновляет outbuf[o] операцией += с lpccoefs[ci]*outbuf[cr]
238       Записывает в cr значение (cr == 0 ? lpcres->num_channels : cr-1)
240     Обновляет outbuf[o] операцией /= с 16384
241     Записывает в w->samples[r] значение (short)outbuf[o]
242     Записывает в o значение (o == lpcres->num_channels ? 0 : o+1)
244   Если (lpcres->asi && (r-stream_mark > lpcres->asi->min_buffsize))
246     Записывает в rc значение (*lpcres->asi->asc)(w,stream_mark,r-stream_mark,0, lpcres->asi)
248     Записывает в stream_mark значение r
252 Если ((lpcres->asi) && (rc == CST_AUDIO_STREAM_CONT))
253   Вызывает (*lpcres->asi->asc)(w,stream_mark,r-stream_mark,1,lpcres->asi)
255 Вызывает cst_free(outbuf)
256 Вызывает cst_free(lpccoefs)
257 Записывает в w->num_samples значение r
259 Если (rc == CST_AUDIO_STREAM_STOP)
261   Вызывает delete_wave(w)
262   Возвращает NULL
264 Иначе
265   Возвращает w
```

<a id="sym-332121"></a>

## lpc_resynth_sfp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sigpr.c, строка 269 · function

```
cst_wave * lpc_resynth_sfp(cst_lpcres * lpcres)
```

AST с фрагментами · строки 269–318

```
272 Объявляет — cst_wave *w;
273 Объявляет — int i,j,r,o,k;
274 Объявляет — int ci,cr;
275 Объявляет — int *outbuf, *lpccoefs;
276 Объявляет — int pm_size_samps, ilpc_min, ilpc_range;
279 Записывает в w значение new_wave()
280 Вызывает cst_wave_resize(w,lpcres->num_samples,1)
281 Записывает в w->sample_rate значение lpcres->sample_rate
283 Записывает в outbuf значение cst_alloc(int,1+lpcres->num_channels)
285 Записывает в lpccoefs значение cst_alloc(int,lpcres->num_channels)
286 Записывает в ilpc_min значение (int)(lpcres->lpc_min*32768.0)
288 Записывает в ilpc_range значение (int)(lpcres->lpc_range*2048.0)
290 Цикл — for (r=0,o=lpcres->num_channels,i=0; i < lpcres->num_frames; i++)
292   Записывает в pm_size_samps значение lpcres->sizes[i]
295   Цикл — for (k=0; k<lpcres->num_channels; k++)
296     Записывает в lpccoefs[k] значение ((lpcres->frames[i][k]/2*ilpc_range)/2048+ilpc_min)/2
299   Цикл — for (j=0; j < pm_size_samps; j++,r++)
301     Записывает в outbuf[o] значение (int)cst_ulaw_to_short(lpcres->residual[r])
302     Записывает в cr значение (o == 0 ? lpcres->num_channels : o-1)
303     Цикл — for (ci=0; ci < lpcres->num_channels; ci++)
305       Обновляет outbuf[o] операцией += с (lpccoefs[ci]*outbuf[cr])/16384
306       Записывает в cr значение (cr == 0 ? lpcres->num_channels : cr-1)
308     Записывает в w->samples[r] значение (short)outbuf[o]
309     Записывает в o значение (o == lpcres->num_channels ? 0 : o+1)
313 Вызывает cst_free(outbuf)
314 Вызывает cst_free(lpccoefs)
316 Возвращает w
```

<a id="sym-332122"></a>

## CST_VAL_REGISTER_TYPE_NODEL

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sts.c, строка 49 · function

```
CST_VAL_REGISTER_TYPE_NODEL(sts_list,cst_sts_list)
```

Границы Ctags с фрагментами · строки 49–55

```
53 Объявляет — cst_sts_list *l = cst_alloc(struct cst_sts_list_struct,1);
54 Возвращает l
```

<a id="sym-332123"></a>

## delete_sts_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sts.c, строка 57 · function

```
void delete_sts_list(cst_sts_list * l)
```

AST · строки 57–65

```
59 Если (l)
62   Вызывает cst_free(l)
64 Завершает вызов без значения
```

<a id="sym-332124"></a>

## get_unit_size

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sts.c, строка 67 · function

```
int get_unit_size(const cst_sts_list * s,int start,int end)
```

AST · строки 67–76

```
70 Объявляет — int i,size;
72 Цикл — for (i=start,size=0; i<end; i++)
73   Обновляет size операцией += с get_frame_size(s, i)
75 Возвращает size
```

<a id="sym-332125"></a>

## get_frame_size

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sts.c, строка 78 · function

```
int get_frame_size(const cst_sts_list * sts_list,int frame)
```

AST · строки 78–96

```
80 Если (sts_list->sts)
82   Возвращает sts_list->sts[frame].size
84 Иначе
84   Если (sts_list->sts_paged)
86     Возвращает sts_list->sts_paged[frame].res_size
88   Иначе
88     Если (sts_list->ressizes)
89       Возвращает sts_list->ressizes[frame]
90     Иначе
94       Возвращает sts_list->resoffs[frame+1] - sts_list->resoffs[frame]
```

<a id="sym-332126"></a>

## get_sts_frame

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sts.c, строка 98 · function

```
const unsigned short * get_sts_frame(const cst_sts_list * sts_list,int frame)
```

AST · строки 98–106

```
100 Если (sts_list->sts)
101   Возвращает sts_list->sts[frame].frame
102 Иначе
102   Если (sts_list->sts_paged)
103     Возвращает &sts_list->sts_paged[frame].frame_page[sts_list->num_channels * sts_list->sts_paged[frame].frame_offset]
104   Иначе
105     Возвращает sts_list->frames + (frame * sts_list->num_channels)
```

<a id="sym-332127"></a>

## get_sts_residual

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sts.c, строка 108 · function

```
const unsigned char * get_sts_residual(const cst_sts_list * sts_list,int frame)
```

AST · строки 108–116

```
110 Если (sts_list->sts)
111   Возвращает sts_list->sts[frame].residual
112 Иначе
112   Если (sts_list->sts_paged)
113     Возвращает &sts_list->sts_paged[frame].res_page[sts_list->sts_paged[frame].res_offset]
114   Иначе
115     Возвращает sts_list->residuals + sts_list->resoffs[frame]
```

<a id="sym-332128"></a>

## get_sts_residual_fixed

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_sts.c, строка 118 · function

```
const unsigned char * get_sts_residual_fixed(const cst_sts_list * sts_list,int frame)
```

AST · строки 118–130

```
121 Если (sts_list->sts)
122   Возвращает sts_list->sts[frame].residual
123 Иначе
123   Если (sts_list->sts_paged)
124     Возвращает &sts_list->sts_paged[frame].res_page[sts_list->sts_paged[frame].res_offset]
125   Иначе
126     Возвращает (const unsigned char *)sts_list->residuals + (frame * sts_list->num_channels)
```

<a id="sym-332129"></a>

## nearest_pm

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 49 · prototype

```
int nearest_pm(cst_sts_list * sts_list,int start,int end,float u_index)
```

[Разбор связанной реализации](symbols-0333.md#sym-332136)

<a id="sym-332130"></a>

## join_units

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 51 · function

```
cst_utterance * join_units(cst_utterance * utt)
```

AST с фрагментами · строки 51–70

```
54 Объявляет — const char *join_type;
56 Записывает в join_type значение get_param_string(utt->features,"join_type", "modified_lpc")
58 Если (cst_streq(join_type,"none"))
59   Возвращает utt
60 Ветка препроцессора — #if 0
61   Объявляет — else if (cst_streq(join_type,"windowed_join"))
62   Вызывает join_units_windowed(utt)
64 Объявляет — else if (cst_streq(join_type,"simple_join"))
65 Вызывает join_units_simple(utt)
66 Объявляет — else if (cst_streq(join_type,"modified_lpc"))
67 Вызывает join_units_modified_lpc(utt)
69 Возвращает utt
```

<a id="sym-332131"></a>

## join_units_simple

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 72 · function

```
cst_utterance * join_units_simple(cst_utterance * utt)
```

AST · строки 72–104

```
74 Объявляет — cst_wave *w = 0;
75 Объявляет — cst_lpcres *lpcres;
76 Объявляет — const char *resynth_type;
77 Объявляет — const cst_val *streaming_info_val;
79 Записывает в resynth_type значение get_param_string(utt->features,"resynth_type", "fixed")
81 Вызывает asis_to_pm(utt)
82 Вызывает concat_units(utt)
84 Записывает в lpcres значение val_lpcres(utt_feat_val(utt,"target_lpcres"))
86 Записывает в streaming_info_val значение get_param_val(utt->features,"streaming_info",NULL)
87 Если (streaming_info_val)
89   Записывает в lpcres->asi значение val_audio_streaming_info(streaming_info_val)
90   Записывает в lpcres->asi->utt значение utt
93 Если (cst_streq(resynth_type, "fixed"))
94   Записывает в w значение lpc_resynth_fixedpoint(lpcres)
95 Иначе
97   Вызывает cst_errmsg("unknown resynthesis type %s\n", resynth_type)
98   Вызывает cst_error()
101 Вызывает utt_set_wave(utt,w)
103 Возвращает utt
```

<a id="sym-332132"></a>

## join_units_modified_lpc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 106 · function

```
cst_utterance * join_units_modified_lpc(cst_utterance * utt)
```

AST · строки 106–149

```
108 Объявляет — cst_wave *w = 0;
109 Объявляет — cst_lpcres *lpcres;
110 Объявляет — const char *resynth_type;
111 Объявляет — const cst_val *streaming_info_val;
113 Записывает в resynth_type значение get_param_string(utt->features,"resynth_type", "float")
115 Вызывает f0_targets_to_pm(utt)
116 Вызывает concat_units(utt)
118 Записывает в lpcres значение val_lpcres(utt_feat_val(utt,"target_lpcres"))
120 Записывает в streaming_info_val значение get_param_val(utt->features,"streaming_info",NULL)
121 Если (streaming_info_val)
123   Записывает в lpcres->asi значение val_audio_streaming_info(streaming_info_val)
124   Записывает в lpcres->asi->utt значение utt
127 Если (cst_streq(resynth_type, "float"))
128   Записывает в w значение lpc_resynth(lpcres)
129 Иначе
129   Если (cst_streq(resynth_type, "fixed"))
131     Записывает в w значение lpc_resynth_fixedpoint(lpcres)
133   Иначе
135     Вызывает cst_errmsg("unknown resynthesis type %s\n", resynth_type)
136     Вызывает cst_error()
139 Если (w == NULL)
142   Вызывает utt_set_feat_int(utt,"Interrupted",1)
143   Записывает в w значение new_wave()
146 Вызывает utt_set_wave(utt,w)
148 Возвращает utt
```

<a id="sym-332133"></a>

## asis_to_pm

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 151 · function

```
cst_utterance * asis_to_pm(cst_utterance * utt)
```

AST · строки 151–193

```
154 Объявляет — cst_item *u;
155 Объявляет — cst_lpcres *target_lpcres;
156 Объявляет — int unit_start, unit_end;
157 Объявляет — int utt_pms, utt_size, i;
158 Объявляет — cst_sts_list *sts_list;
160 Записывает в sts_list значение val_sts_list(utt_feat_val(utt,"sts_list"))
161 Записывает в target_lpcres значение new_lpcres()
164 Записывает в utt_pms значение utt_size = 0
165 Цикл — for (u=relation_head(utt_relation(utt,"Unit")); u; u=item_next(u))
169   Записывает в unit_start значение item_feat_int(u,"unit_start")
170   Записывает в unit_end значение item_feat_int(u,"unit_end")
171   Обновляет utt_size операцией += с get_unit_size(sts_list,unit_start,unit_end)
172   Обновляет utt_pms операцией += с unit_end - unit_start
173   Вызывает item_set_int(u,"target_end",utt_size)
175 Вызывает lpcres_resize_frames(target_lpcres,utt_pms)
178 Записывает в utt_pms значение utt_size = 0
179 Цикл — for (u=relation_head(utt_relation(utt,"Unit")); u; u=item_next(u))
183   Записывает в unit_start значение item_feat_int(u,"unit_start")
184   Записывает в unit_end значение item_feat_int(u,"unit_end")
185   Цикл — for (i=unit_start; i<unit_end; i++,utt_pms++)
187     Обновляет utt_size операцией += с get_frame_size(sts_list, i)
188     Записывает в target_lpcres->times[utt_pms] значение utt_size
191 Вызывает utt_set_feat(utt,"target_lpcres",lpcres_val(target_lpcres))
192 Возвращает utt
```

<a id="sym-332134"></a>

## f0_targets_to_pm

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 195 · function

```
cst_utterance * f0_targets_to_pm(cst_utterance * utt)
```

AST · строки 195–247

```
197 Объявляет — cst_item *t;
198 Объявляет — float pos,lpos,f0,lf0,m;
199 Объявляет — double time;
200 Объявляет — int pm;
201 Объявляет — cst_sts_list *sts_list;
202 Объявляет — cst_lpcres *target_lpcres;
204 Записывает в sts_list значение val_sts_list(utt_feat_val(utt,"sts_list"))
205 Записывает в lpos значение 0
206 Записывает в lf0 значение 120
207 Записывает в pm значение 0
208 Записывает в time значение 0
210 Цикл — for (t=relation_head(utt_relation(utt,"Target")); t; t=item_next(t), lf0 = f0, lpos = pos) /* changed by dhopkins */
214   Записывает в pos значение item_feat_float(t,"pos")
215   Записывает в f0 значение item_feat_float(t,"f0")
216   Если (time == pos)
216     Переходит к следующей итерации — continue;
217   Записывает в m значение (f0-lf0)/(pos-lpos)
218   Цикл — for ( ; time < pos; pm++)
220     Обновляет time операцией += с 1/(lf0 + ((time-lpos)*m))
223 Записывает в target_lpcres значение new_lpcres()
224 Вызывает lpcres_resize_frames(target_lpcres,pm)
226 Записывает в lpos значение 0
227 Записывает в lf0 значение 120
228 Записывает в pm значение 0
229 Записывает в time значение 0
231 Цикл — for (t=relation_head(utt_relation(utt,"Target")); t; t=item_next(t), lf0 = f0, lpos = pos) /* changed by dhopkins */
235   Записывает в pos значение item_feat_float(t,"pos")
236   Записывает в f0 значение item_feat_float(t,"f0")
237   Если (time == pos)
237     Переходит к следующей итерации — continue;
238   Записывает в m значение (f0-lf0)/(pos-lpos)
239   Цикл — for ( ; time < pos; pm++)
241     Обновляет time операцией += с 1/(lf0 + ((time-lpos)*m))
242     Записывает в target_lpcres->times[pm] значение sts_list->sample_rate * time
245 Вызывает utt_set_feat(utt,"target_lpcres",lpcres_val(target_lpcres))
246 Возвращает utt
```

<a id="sym-332135"></a>

## concat_units

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 249 · function

```
cst_utterance * concat_units(cst_utterance * utt)
```

AST с фрагментами · строки 249–359

```
251 Объявляет — cst_lpcres *target_lpcres;
252 Объявляет — cst_item *u;
253 Объявляет — int pm_i;
254 Объявляет — int unit_size, unit_start, unit_end;
255 Объявляет — int rpos, nearest_u_pm;
256 Объявляет — int target_end, target_start;
257 Объявляет — float m, u_index;
258 Объявляет — cst_sts_list *sts_list;
259 Объявляет — const char *residual_type;
261 Записывает в sts_list значение val_sts_list(utt_feat_val(utt,"sts_list"))
262 Если (sts_list->codec == NULL)
263   Записывает в residual_type значение "ulaw"
264 Иначе
265   Записывает в residual_type значение sts_list->codec
266 Записывает в target_lpcres значение val_lpcres(utt_feat_val(utt,"target_lpcres"))
268 Записывает в target_lpcres->lpc_min значение sts_list->coeff_min
269 Записывает в target_lpcres->lpc_range значение sts_list->coeff_range
270 Записывает в target_lpcres->num_channels значение sts_list->num_channels
271 Записывает в target_lpcres->sample_rate значение sts_list->sample_rate
272 Вызывает lpcres_resize_samples(target_lpcres, target_lpcres->times[target_lpcres->num_frames-1])
274 Если (utt_feat_val(utt,"delayed_decoding"))
276   Записывает в target_lpcres->delayed_decoding значение 1
277   Записывает в target_lpcres->packed_residuals значение cst_alloc(const unsigned char *,target_lpcres->num_frames)
281 Записывает в target_start значение 0.0
281 Записывает в rpos значение 0
281 Записывает в pm_i значение 0
281 Записывает в u_index значение 0
282 Цикл — for (u=relation_head(utt_relation(utt,"Unit")); u; u=item_next(u))
284   Записывает в unit_start значение item_feat_int(u,"unit_start")
285   Записывает в unit_end значение item_feat_int(u,"unit_end")
286   Записывает в unit_size значение get_unit_size(sts_list,unit_start,unit_end)
287   Записывает в target_end значение item_feat_int(u,"target_end")
289   Записывает в u_index значение 0
290   Записывает в m значение (float)unit_size/(float)(target_end-target_start)
293   Цикл — for ( /* pm_start=pm_i */ ; (pm_i < target_lpcres->num_frames) && (target_lpcres->times[pm_i] <= target_end); pm_i++)
298     Записывает в nearest_u_pm значение nearest_pm(sts_list,unit_start,unit_end,u_index)
300     Записывает в target_lpcres->frames[pm_i] значение get_sts_frame(sts_list, nearest_u_pm)
302     Записывает в target_lpcres->sizes[pm_i] значение target_lpcres->times[pm_i] - (pm_i > 0 ? target_lpcres->times[pm_i-1] : 0)
305     Ветка препроцессора — #if 0
306       Если (cst_streq(residual_type,"pulse"))
307         Вызывает add_residual_pulse(target_lpcres->sizes[pm_i], &target_lpcres->residual[rpos], get_frame_size(sts_list, nearest_u_pm), get_sts_residual(sts_list, nearest_u_pm))
311       Фрагмент с неоднозначным синтаксисом — else
313     Если (cst_streq(residual_type,"g721"))
314       Вызывает add_residual_g721(target_lpcres->sizes[pm_i], &target_lpcres->residual[rpos], get_frame_size(sts_list, nearest_u_pm), get_sts_residual(sts_list, nearest_u_pm))
318     Иначе
318       Если (cst_streq(residual_type,"g721vuv"))
320         Если (target_lpcres->delayed_decoding)
322           Записывает в target_lpcres->packed_residuals[pm_i] значение get_sts_residual(sts_list, nearest_u_pm)
325         Иначе
327           Вызывает add_residual_g721vuv(target_lpcres->sizes[pm_i], &target_lpcres->residual[rpos], get_frame_size(sts_list, nearest_u_pm), get_sts_residual(sts_list, nearest_u_pm))
333       Иначе
333         Если (cst_streq(residual_type,"vuv"))
334           Вызывает add_residual_vuv(target_lpcres->sizes[pm_i], &target_lpcres->residual[rpos], get_frame_size(sts_list, nearest_u_pm), get_sts_residual(sts_list, nearest_u_pm))
347         Иначе
348           Вызывает add_residual(target_lpcres->sizes[pm_i], &target_lpcres->residual[rpos], get_frame_size(sts_list, nearest_u_pm), get_sts_residual(sts_list, nearest_u_pm))
352     Обновляет rpos операцией += с target_lpcres->sizes[pm_i]
353     Обновляет u_index операцией += с (float)target_lpcres->sizes[pm_i]*m
355   Записывает в target_start значение target_end
357 Записывает в target_lpcres->num_frames значение pm_i
358 Возвращает utt
```

<a id="sym-332136"></a>

## nearest_pm

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 361 · function

```
int nearest_pm(cst_sts_list * sts_list,int start,int end,float u_index)
```

AST · строки 361–377

```
364 Объявляет — int i, i_size, n_size;
365 Записывает в i_size значение 0
367 Цикл — for (i=start; i < end; i++)
369   Записывает в n_size значение i_size + get_frame_size(sts_list, i)
370   Если (fabs((double)(u_index-(float)i_size)) < fabs((double)(u_index-(float)n_size)))
372     Возвращает i
373   Записывает в i_size значение n_size
376 Возвращает end-1
```

<a id="sym-332137"></a>

## add_residual

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 425 · function

```
void add_residual(int targ_size,unsigned char * targ_residual,int unit_size,const unsigned char * unit_residual)
```

AST · строки 425–453

```
431 Если (unit_size < targ_size)
432   Вызывает memmove(&targ_residual[((targ_size-unit_size)/2)], &unit_residual[0], unit_size*sizeof(unsigned char))
435 Иначе
437   Вызывает memmove(&targ_residual[0], &unit_residual[((unit_size-targ_size)/2)], targ_size*sizeof(unsigned char))
441 Ветка препроцессора — #if 0
442   Если (unit_size < targ_size)
443     Вызывает memmove(&targ_residual[0], &unit_residual[0], unit_size*sizeof(unsigned char))
446   Иначе
448     Вызывает memmove(&targ_residual[0], &unit_residual[0], targ_size*sizeof(unsigned char))
```

<a id="sym-332138"></a>

## add_residual_g721

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 455 · function

```
void add_residual_g721(int targ_size,unsigned char * targ_residual,int uunit_size,const unsigned char * unit_residual)
```

AST · строки 455–477

```
459 Объявляет — unsigned char *unit_residual_unpacked;
460 Объявляет — int unit_size;
462 Записывает в unit_residual_unpacked значение cst_g721_decode(&unit_size, (uunit_size+CST_G721_LEADIN+1)/2, unit_residual)
465 Если (uunit_size < targ_size)
466   Вызывает memmove(&targ_residual[((targ_size-uunit_size)/2)], &unit_residual_unpacked[CST_G721_LEADIN], uunit_size*sizeof(unsigned char))
469 Иначе
471   Вызывает memmove(&targ_residual[0], &unit_residual_unpacked[CST_G721_LEADIN+((uunit_size-targ_size)/2)], targ_size*sizeof(unsigned char))
476 Вызывает cst_free(unit_residual_unpacked)
```

<a id="sym-332139"></a>

## plus_or_minus_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 479 · function

```
double plus_or_minus_one()
```

AST · строки 479–487

```
483 Если (rand() > RAND_MAX/2.0)
484   Возвращает 1.0
485 Иначе
486   Возвращает -1.0
```

<a id="sym-332140"></a>

## rand_zero_to_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 489 · function

```
double rand_zero_to_one()
```

AST · строки 489–493

```
492 Возвращает rand()/(float)RAND_MAX
```

<a id="sym-332141"></a>

## add_residual_g721vuv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 495 · function

```
void add_residual_g721vuv(int targ_size,unsigned char * targ_residual,int uunit_size,const unsigned char * unit_residual)
```

AST с фрагментами · строки 495–540

```
499 Объявляет — unsigned char *unit_residual_unpacked;
500 Объявляет — int p, j;
501 Объявляет — float m, q;
502 Объявляет — int unit_size;
503 Объявляет — int offset;
505 Если (unit_residual[0] == 0)
507   Записывает в unit_size значение uunit_size
508   Записывает в unit_residual_unpacked значение cst_alloc(unsigned char,unit_size)
509   Записывает в p значение unit_residual[4]
509   Записывает в p значение p << 8
510   Обновляет p операцией += с unit_residual[3]
510   Записывает в p значение p << 8
511   Обновляет p операцией += с unit_residual[2]
511   Записывает в p значение p << 8
512   Обновляет p операцией += с unit_residual[1]
513   Записывает в m значение ((float)p)
514   Цикл — for (j=0; j<unit_size; j++)
516     Записывает в q значение m*2*rand_zero_to_one()*plus_or_minus_one()
517     Записывает в unit_residual_unpacked[j] значение cst_short_to_ulaw((short)q)
519   Записывает в offset значение 0
521 Иначе
523   Записывает в unit_residual_unpacked значение cst_g721_decode(&unit_size, (uunit_size+CST_G721_LEADIN+1)/2, unit_residual)
525   Записывает в offset значение CST_G721_LEADIN
528 Если (uunit_size < targ_size)
529   Вызывает memmove(&targ_residual[((targ_size-uunit_size)/2)], &unit_residual_unpacked[offset], uunit_size*sizeof(unsigned char))
532 Иначе
534   Вызывает memmove(&targ_residual[0], &unit_residual_unpacked[offset+((uunit_size-targ_size)/2)], targ_size*sizeof(unsigned char))
539 Вызывает cst_free(unit_residual_unpacked)
```

<a id="sym-332142"></a>

## add_residual_vuv

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/src/wavesynth/cst_units.c, строка 542 · function

```
void add_residual_vuv(int targ_size,unsigned char * targ_residual,int uunit_size,const unsigned char * unit_residual)
```

AST с фрагментами · строки 542–586

```
546 Объявляет — unsigned char *unit_residual_unpacked;
547 Объявляет — int p, j;
548 Объявляет — float m, q;
549 Объявляет — int unit_size;
551 Если (unit_residual[0] == 0)
553   Записывает в unit_size значение uunit_size
554   Записывает в unit_residual_unpacked значение cst_alloc(unsigned char,unit_size)
555   Записывает в p значение unit_residual[4]
555   Записывает в p значение p << 8
556   Обновляет p операцией += с unit_residual[3]
556   Записывает в p значение p << 8
557   Обновляет p операцией += с unit_residual[2]
557   Записывает в p значение p << 8
558   Обновляет p операцией += с unit_residual[1]
559   Записывает в m значение ((float)p)
560   Цикл — for (j=0; j<unit_size; j++)
562     Записывает в q значение m*2*rand_zero_to_one()*plus_or_minus_one()
563     Записывает в unit_residual_unpacked[j] значение cst_short_to_ulaw((short)q)
566 Иначе
570   Записывает в unit_residual_unpacked значение (unsigned char *)(void *)unit_residual
573 Если (uunit_size < targ_size)
574   Вызывает memmove(&targ_residual[((targ_size-uunit_size)/2)], &unit_residual_unpacked[0], uunit_size*sizeof(unsigned char))
577 Иначе
579   Вызывает memmove(&targ_residual[0], &unit_residual_unpacked[((uunit_size-targ_size)/2)], targ_size*sizeof(unsigned char))
584 Если (unit_residual[0] == 0)
585   Вызывает cst_free(unit_residual_unpacked)
```

<a id="sym-332143"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/asciiS2U_main.c, строка 43 · function

```
int main(int argc,char ** argv)
```

AST · строки 43–51

```
45 Объявляет — int s;
47 Цикл с условием — while (scanf("%d\n",&s) != EOF)
48   Вызывает printf("%d\n",(int)cst_short_to_ulaw(s))
50 Возвращает 0
```

<a id="sym-332144"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/asciiU2S_main.c, строка 43 · function

```
int main(int argc,char ** argv)
```

AST · строки 43–51

```
45 Объявляет — int s;
47 Цикл с условием — while (scanf("%d\n",&s) != EOF)
48   Вызывает printf("%d\n",(int)cst_ulaw_to_short((int)s))
50 Возвращает 0
```

<a id="sym-332145"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/bin2ascii_main.c, строка 44 · function

```
int main(int argc,char ** argv)
```

AST · строки 44–115

```
46 Объявляет — cst_val *files;
47 Объявляет — const cst_val *f;
48 Объявляет — cst_features *args;
49 Объявляет — int i,n;
50 Объявляет — const char *datatype;
51 Объявляет — FILE *fd;
52 Объявляет — int channels;
53 Объявляет — int d_int;
54 Объявляет — float d_flt;
55 Объявляет — double d_dbl;
56 Объявляет — int swap = FALSE;
58 Записывает в args значение new_features()
59 Записывает в files значение cst_args(argv,argc, "usage: bin2ascii OPTIONS\n" "Convert a binary file to ascii\n" "-type <string>  int, float or double\n" "-swap           Swap data\n" "-c <int>        Number of channels\n", args)
68 Записывает в channels значение get_param_int(args,"-c",12)
69 Если (feat_present(args,"-swap"))
70   Записывает в swap значение TRUE
71 Записывает в datatype значение get_param_string(args,"-type","int")
73 Цикл — for (f=files; f; f=val_cdr(f))
75   Записывает в fd значение fopen(val_string(val_car(f)),"rb")
76   Записывает в n значение 0
77   Цикл с условием — while (! feof(fd))
79     Цикл — for (i=0; i<channels; i++)
81       Если (cst_streq(datatype,"int"))
83         Записывает в n значение fread(&d_int,4,1,fd)
84         Если (n != 1)
84           Выходит из ближайшего цикла или switch — break;
85         Если (swap)
85           Записывает в d_int значение SWAPINT(d_int)
86         Вызывает printf("%d ",d_int)
88       Иначе
88         Если (cst_streq(datatype,"float"))
90           Записывает в n значение fread(&d_flt,4,1,fd)
91           Если (n != 1)
91             Выходит из ближайшего цикла или switch — break;
92           Если (swap)
92             Вызывает swapfloat(&d_flt)
93           Вызывает printf("%f ",d_flt)
95         Иначе
95           Если (cst_streq(datatype,"double"))
97             Записывает в n значение fread(&d_dbl,8,1,fd)
98             Если (n != 1)
98               Выходит из ближайшего цикла или switch — break;
99             Если (swap)
99               Вызывает swapdouble(&d_dbl)
100             Вызывает printf("%g ",d_dbl)
102           Иначе
104             Вызывает fprintf(stderr,"bin2ascii: unknown data type \"%s\"",datatype)
105             Возвращает -1
108     Если (n==0 && i == 0)
109       Выходит из ближайшего цикла или switch — break;
110     Вызывает printf("\n")
114 Возвращает 0
```

<a id="sym-332146"></a>

## register_cmu_us_kal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/by_word_main.c, строка 46 · prototype

```
cst_voice * register_cmu_us_kal()
```

Реализация для этой записи пока не установлена.

<a id="sym-332147"></a>

## audio_stream_chunk_by_word

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/by_word_main.c, строка 48 · function

```
int audio_stream_chunk_by_word(const cst_wave * w,int start,int size,int last,cst_audio_streaming_info * asi)
```

AST · строки 48–103

```
56 Объявляет — int n;
57 Объявляет — static cst_audiodev *ad = 0;
58 Объявляет — float start_time;
59 Объявляет — int start_sample;
60 Объявляет — const char *ws, *prepunc, *token, *postpunc;
64 Если (start == 0)
65   Записывает в ad значение audio_open(w->sample_rate,w->num_channels,CST_AUDIO_LINEAR16)
67 Если (asi->item == NULL)
68   Записывает в asi->item значение relation_head(utt_relation(asi->utt,"Token"))
69 Если (asi->item)
71   Записывает в start_time значение flite_ffeature_float(asi->item,"R:Token.daughter1.R:SylStructure.daughter1.daughter1.R:Segment.p.end")
72   Записывает в start_sample значение (int)(start_time * (float)w->sample_rate)
75   Если ((start_sample >= start) && (start_sample < start+size))
78     Записывает в ws значение flite_ffeature_string(asi->item,"whitespace")
79     Записывает в prepunc значение flite_ffeature_string(asi->item,"prepunctuation")
80     Если (cst_streq("0",prepunc))
81       Записывает в prepunc значение ""
82     Записывает в token значение flite_ffeature_string(asi->item,"name")
83     Записывает в postpunc значение flite_ffeature_string(asi->item,"punc")
84     Если (cst_streq("0",postpunc))
85       Записывает в postpunc значение ""
86     Вызывает printf("%s%s%s%s",ws,prepunc,token,postpunc)
87     Вызывает fflush(stdout)
88     Записывает в asi->item значение item_next(asi->item)
92 Записывает в n значение audio_write(ad,&w->samples[start],size*sizeof(short))
94 Если (last == 1)
96   Вызывает audio_close(ad)
97   Записывает в asi->item значение NULL
98   Записывает в ad значение NULL
102 Возвращает CST_AUDIO_STREAM_CONT
```

<a id="sym-332148"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/by_word_main.c, строка 107 · function

```
int main(int argc,char ** argv)
```

AST · строки 107–129

```
109 Объявляет — cst_voice *v;
110 Объявляет — cst_audio_streaming_info *asi;
112 Если (argc != 2)
114   Вызывает fprintf(stderr,"usage: TEXTFILE\n")
115   Возвращает 1
118 Вызывает flite_init()
120 Записывает в v значение register_cmu_us_kal()
122 Записывает в asi значение new_audio_streaming_info()
123 Записывает в asi->asc значение audio_stream_chunk_by_word
124 Вызывает feat_set(v->features,"streaming_info",audio_streaming_info_val(asi))
126 Вызывает flite_file_to_speech(argv[1],v,"none")
128 Возвращает 0
```

<a id="sym-332149"></a>

## decode_time

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/combine_waves_main.c, строка 44 · function

```
float decode_time(const char * ctime)
```

AST · строки 44–49

```
48 Возвращает 0.0
```

<a id="sym-332150"></a>

## get_wavelist

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/combine_waves_main.c, строка 51 · function

```
cst_val * get_wavelist(const char * wavelistfile)
```

AST · строки 51–85

```
53 Объявляет — cst_val *l = 0;
54 Объявляет — cst_tokenstream *ts;
55 Объявляет — const char *token;
56 Объявляет — int i=0;
58 Записывает в ts значение ts_open(wavelistfile, cst_ts_default_whitespacesymbols, cst_ts_default_singlecharsymbols, cst_ts_default_prepunctuationsymbols, cst_ts_default_postpunctuationsymbols)
63 Если (!ts)
65   Вызывает fprintf(stderr,"combine_waves: can't open \"%s\"\n",wavelistfile)
66   Возвращает 0
69 Цикл с условием — while ((token=ts_get(ts)) != 0)
71   Записывает в l значение cons_val(string_val(token),l)
72   Операция — i++
75 Если (i%2 != 0)
77   Вызывает fprintf(stderr,"combine_waves: doesn't have matched pairs \"%s\"\n",wavelistfile)
78   Вызывает delete_val(l)
79   Записывает в l значение 0
82 Вызывает ts_close(ts)
84 Возвращает val_reverse(l)
```

<a id="sym-332151"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/combine_waves_main.c, строка 88 · function

```
int main(int argc,char ** argv)
```

AST · строки 88–146

```
90 Объявляет — cst_wave *nw, *all;
91 Объявляет — cst_val *files;
92 Объявляет — const cst_val *w;
93 Объявляет — cst_val *wavelist;
94 Объявляет — cst_features *args;
95 Объявляет — int i,j;
96 Объявляет — float ntime;
97 Объявляет — int stime;
98 Объявляет — const char *nwfile;
100 Записывает в args значение new_features()
101 Записывает в files значение cst_args(argv,argc, "usage: combine_waves OPTIONS\n" "Combine waves into single waveform\n" "-o <string>  Output waveform\n" "-f <int>     Input sample rate (for raw input)\n" "-itype <string>  Input type, raw or headered\n" "-wavelist <string>  File containing times and wave filenames\n", args)
111 Записывает в wavelist значение get_wavelist(get_param_string(args,"-wavelist","-"))
113 Если (wavelist == 0)
114   Возвращает -1
116 Записывает в all значение new_wave()
117 Цикл — for (w = wavelist; w; w = val_cdr(w))
119   Записывает в ntime значение decode_time(val_string(val_car(w)))
120   Записывает в nwfile значение val_string(val_car(val_cdr(w)))
122   Записывает в nw значение new_wave()
123   Если (cst_wave_load_riff(nw,nwfile) != CST_OK_FORMAT)
125     Вызывает fprintf(stderr, "combine_waves: can't read file or wrong format \"%s\"\n", nwfile)
128     Переходит к следующей итерации — continue;
131   Записывает в stime значение ntime * nw->sample_rate
133   Вызывает cst_wave_resize(all,stime+nw->num_samples,1)
135   Цикл — for (i=0,j=stime; i<nw->num_samples; i++,j++)
138     Обновляет all->samples[j] операцией += с nw->samples[i]
140   Вызывает delete_wave(nw)
143 Вызывает cst_wave_save_riff(all,get_param_string(args,"-o","-"))
145 Возвращает 0
```

<a id="sym-332152"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/compare_wave_main.c, строка 45 · function

```
int main(int argc,char ** argv)
```

AST · строки 45–149

```
47 Объявляет — cst_wave *w1, *w2;
48 Объявляет — cst_val *files;
49 Объявляет — cst_features *args;
50 Объявляет — int i1, i2, l;
51 Объявляет — double d,s;
52 Объявляет — double b;
53 Объявляет — int best,x, y;
54 Объявляет — const char *f1, *f2;
55 Объявляет — float v1,v2,v3,c;
56 Объявляет — float xsum,xsumsq,xcount;
57 Объявляет — float ysum,ysumsq,ycount;
58 Объявляет — float xxsum,xxsumsq,xxcount;
59 Объявляет — float yysum,yysumsq,yycount;
60 Объявляет — float xysum,xysumsq,xycount;
62 Записывает в args значение new_features()
63 Записывает в files значение cst_args(argv,argc, "usage: compare_waves OPTIONS WAVE1 WAVE2\n" "Compare two waveformfiles\n", args)
69 Записывает в f1 значение val_string(val_car(files))
70 Записывает в f2 значение val_string(val_car(val_cdr(files)))
71 Записывает в w1 значение new_wave()
72 Записывает в w2 значение new_wave()
74 Если (cst_wave_load_riff(w1,f1) != CST_OK_FORMAT)
76   Вызывает fprintf(stderr, "compare_wave: can't read file or wrong format \"%s\"\n", f1)
79   Возвращает -1
82 Если (cst_wave_load_riff(w2,f2) != CST_OK_FORMAT)
84   Вызывает fprintf(stderr, "compare_wave: can't read file or wrong format \"%s\"\n", f2)
87   Возвращает -1
90 Записывает в s значение 0.0
91 Если (w1->num_samples > w2->num_samples)
92   Записывает в l значение w2->num_samples
93 Иначе
94   Записывает в l значение w1->num_samples
95 Записывает в b значение -1
96 Записывает в best значение -80
98 Цикл — for (y=-80; y < 80; y++)
100   Цикл — for (i1=80,i2=80; i1 < l-160; i1++,i2++)
102     Записывает в d значение abs(w1->samples[i1+y]) - ((1.0+(x/100.0)) * (float)abs(w2->samples[i2]))
103     Обновляет s операцией += с d*d
105   Обновляет s операцией /= с (l-160)-80
107   Если (b < 0)
108     Записывает в b значение s
109   Если (s < b)
111     Записывает в b значение s
112     Записывает в best значение y
118 Записывает в xcount значение xsum = xsumsq = 0
119 Записывает в ycount значение ysum = ysumsq = 0
120 Записывает в xycount значение xysum = xysumsq = 0
121 Записывает в xxcount значение xxsum = xxsumsq = 0
122 Записывает в yycount значение yysum = yysumsq = 0
123 Цикл — for (i1=80+best,i2=80; i1 < l-160; i1++,i2++)
125   Операция — xcount++
125   Обновляет xsum операцией += с w1->samples[i1]
126   Обновляет xsumsq операцией += с w1->samples[i1]*w1->samples[i1]
128   Операция — ycount++
128   Обновляет ysum операцией += с w2->samples[i2]
129   Обновляет ysumsq операцией += с w2->samples[i2]*w2->samples[i2]
131   Операция — xxcount++
131   Обновляет xxsum операцией += с w1->samples[i1] * w1->samples[i1]
132   Обновляет xxsumsq операцией += с w1->samples[i1]*w1->samples[i1]*w1->samples[i1]*w1->samples[i1]
134   Операция — yycount++
134   Обновляет yysum операцией += с w2->samples[i2] * w2->samples[i2]
135   Обновляет yysumsq операцией += с w2->samples[i2]*w2->samples[i2] * w2->samples[i2]*w2->samples[i2]
137   Операция — xycount++
137   Обновляет xysum операцией += с w1->samples[i1] * w2->samples[i2]
138   Обновляет xysumsq операцией += с w1->samples[i1]*w1->samples[i1]*w2->samples[i2]*w2->samples[i2]
141 Записывает в v1 значение (xysum/xycount)-((xsum/xcount)*(ysum/ycount))
142 Записывает в v2 значение (xxsum/xxcount)-((xsum/xcount)*(xsum/xcount))
143 Записывает в v3 значение (yysum/yycount)-((ysum/ycount)*(ysum/ycount))
144 Записывает в c значение v1/sqrt(v2*v3)
146 Вызывает printf("%2.3f %0.3f %d\n",sqrt(b),c,best)
148 Возвращает 0
```

<a id="sym-332153"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/dcoffset_wave_main.c, строка 44 · function

```
int main(int argc,char ** argv)
```

AST · строки 44–85

```
46 Объявляет — cst_wave *in, *out;
47 Объявляет — cst_val *files;
48 Объявляет — cst_features *args;
49 Объявляет — int i,j;
50 Объявляет — int w, a, t;
52 Записывает в args значение new_features()
53 Записывает в files значение cst_args(argv,argc, "usage: dcoffset_wave OPTIONS\n" "Subtract window average from waveform\n" "-i <string>  Input waveform\n" "-o <string>  Output waveform\n" "-w <int>     Window size (in samples)\n", args)
62 Записывает в w значение flite_get_param_int(args,"-w",20)
63 Записывает в in значение new_wave()
64 Вызывает cst_wave_load_riff(in,flite_get_param_string(args,"-i","-"))
66 Записывает в out значение copy_wave(in)
68 Цикл — for (i=0; i<=out->num_samples; i++)
70   Цикл — for (t=a=0,j=i-w/2; j < i+w/2; j++)
72     Если ((j > 0) && (j < out->num_samples))
74       Обновляет t операцией += с 1
75       Обновляет a операцией += с in->samples[j]
79   Обновляет out->samples[i] операцией -= с a/t
82 Вызывает cst_wave_save_riff(out,flite_get_param_string(args,"-o","-"))
84 Возвращает 0
```

<a id="sym-332154"></a>

## usenglish_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/flite_test_main.c, строка 45 · prototype

```
void usenglish_init(cst_voice * v)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 72](symbols-0332.md#sym-331029) · [строка 64](symbols-0332.md#sym-331032) · [строка 63](symbols-0332.md#sym-331035) · [строка 63](symbols-0332.md#sym-331039)

<a id="sym-332155"></a>

## cmulex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/flite_test_main.c, строка 46 · prototype

```
cst_lexicon * cmulex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-332156"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/flite_test_main.c, строка 48 · function

```
int main(int argc,char ** argv)
```

AST · строки 48–92

```
50 Объявляет — cst_voice *v;
51 Объявляет — cst_wave *w;
52 Объявляет — cst_utterance *u;
53 Объявляет — const char *voice_pathname;
54 Объявляет — const char *text;
55 Объявляет — const char *outfile;
57 Если (argc != 4)
59   Вызывает fprintf(stderr,"usage: VOICE.flitevox TEXT WAVEFILE\n")
60   Возвращает 1
63 Записывает в voice_pathname значение argv[1]
64 Записывает в text значение argv[2]
65 Записывает в outfile значение argv[3]
68 Вызывает flite_init()
69 Вызывает flite_add_lang("eng",usenglish_init,cmulex_init)
70 Вызывает flite_add_lang("usenglish",usenglish_init,cmulex_init)
73 Записывает в v значение flite_voice_select(voice_pathname)
74 Если (v == NULL)
76   Вызывает fprintf(stderr,"failed to load voice: %s\n",voice_pathname)
77   Возвращает 1
80 Записывает в u значение flite_synth_text(text,v)
81 Записывает в w значение utt_wave(u)
84 Если (cst_streq(outfile,"play"))
85   Вызывает play_wave(w)
86 Иначе
86   Если (!cst_streq(outfile,"none"))
87     Вызывает cst_wave_save_riff(w,outfile)
89 Вызывает delete_utterance(u)
91 Возвращает 0
```

<a id="sym-332157"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/hrg_test_main.c, строка 43 · function

```
int main(int argc,char ** argv)
```

AST · строки 43–77

```
45 Объявляет — cst_utterance *u;
46 Объявляет — cst_relation *r;
47 Объявляет — cst_item *item=0;
48 Объявляет — int i;
50 Записывает в u значение new_utterance()
51 Записывает в r значение utt_relation_create(u,"Segment")
53 Цикл — for (i=0; i<10; i++)
55   Объявляет — char buff[20];
56   Вызывает sprintf(buff,"seg_%03d",i)
57   Если (i==0)
58     Записывает в item значение relation_append(r,NULL)
59   Иначе
60     Записывает в item значение item_append(item,NULL)
61   Вызывает item_set_string(item,"name",buff)
62   Вызывает item_set_float(item,"duration",i*0.20)
65 Цикл — for (i=0,item=relation_head(utt_relation(u,"Segment")); item; item=item_next(item),i++)
68   Вызывает printf("Segment %d %s %f\n", i, item_feat_string(item,"name"), item_feat_float(item,"duration"))
74 Вызывает delete_utterance(u)
76 Возвращает 0
```

<a id="sym-332158"></a>

## register_cmu_us_kal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/kal_test_main.c, строка 45 · prototype

```
cst_voice * register_cmu_us_kal()
```

Реализация для этой записи пока не установлена.

<a id="sym-332159"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/kal_test_main.c, строка 47 · function

```
int main(int argc,char ** argv)
```

AST · строки 47–86

```
49 Объявляет — cst_voice *v;
50 Объявляет — cst_wave *w;
51 Объявляет — cst_utterance *u;
52 Объявляет — int i;
53 Объявляет — float durs;
54 Объявляет — int *fff;
59 Если (argc != 3)
61   Вызывает fprintf(stderr,"usage: TEXT WAVEFILE\n")
62   Возвращает 1
65 Вызывает flite_init()
67 Записывает в v значение register_cmu_us_kal()
68 Записывает в durs значение 0.0
70 Цикл — for (i=0; i<2; i++)
72   Записывает в u значение flite_synth_text(argv[1],v)
73   Записывает в w значение utt_wave(u)
74   Обновляет durs операцией += с (float)w->num_samples/(float)w->sample_rate
76   Если (cst_streq(argv[2],"play"))
77     Вызывает play_wave(w)
78   Иначе
78     Если (!cst_streq(argv[2],"none"))
79       Вызывает cst_wave_save_riff(w,argv[2])
80   Вызывает delete_utterance(u)
82 Вызывает printf("%f seconds of speech synthesized\n",durs)
85 Возвращает 0
```

<a id="sym-332160"></a>

## cmu_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lex_lookup_main.c, строка 44 · prototype

```
void cmu_lex_init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 341](symbols-0332.md#sym-331061) · [строка 78](symbols-0333.md#sym-332162) · [строка 60](symbols-0333.md#sym-332165) · [строка 60](symbols-0333.md#sym-332211)

<a id="sym-332161"></a>

## lookup_and_print

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lex_lookup_main.c, строка 46 · function

```
void lookup_and_print(cst_lexicon * l,const char * word,const char * pos)
```

AST · строки 46–60

```
48 Объявляет — cst_val *p;
50 Записывает в p значение lex_lookup(l,word,pos,NULL)
51 Вызывает val_print(stdout,p)
52 Вызывает printf("\n")
53 Если (l->lts_function)
54   Записывает в p значение l->lts_function(l,word,pos,NULL)
55 Иначе
55   Если (l->lts_rule_set)
56     Записывает в p значение lts_apply(word,"",l->lts_rule_set)
57 Вызывает val_print(stdout,p)
58 Вызывает printf("\n")
59 Вызывает delete_val(p)
```

<a id="sym-332162"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lex_lookup_main.c, строка 62 · function

```
int main(int argc,char ** argv)
```

AST · строки 62–83

```
64 Объявляет — char *word;
65 Объявляет — char *pos = NULL;
67 Если (argc == 1)
69   Вызывает fprintf(stderr,"usage: lex_lookup WORD [PartOfSpeech]\n")
70   Возвращает 1
72 Иначе
73   Записывает в word значение argv[1]
75 Если (argc > 2)
76   Записывает в pos значение argv[2]
78 Вызывает cmu_lex_init()
80 Вызывает lookup_and_print(&cmu_lex,word,pos)
82 Возвращает 0
```

<a id="sym-332163"></a>

## cmu_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lex_test_main.c, строка 44 · prototype

```
void cmu_lex_init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 341](symbols-0332.md#sym-331061) · [строка 78](symbols-0333.md#sym-332162) · [строка 60](symbols-0333.md#sym-332165) · [строка 60](symbols-0333.md#sym-332211)

<a id="sym-332164"></a>

## lookup_and_print

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lex_test_main.c, строка 46 · function

```
void lookup_and_print(cst_lexicon * l,const char * word,const char * pos)
```

AST · строки 46–55

```
48 Объявляет — cst_val *p;
50 Вызывает printf("Lookup: %s %s\n",word,pos)
51 Записывает в p значение lex_lookup(l,word,pos,NULL)
52 Вызывает val_print(stdout,p)
53 Вызывает printf("\n")
54 Вызывает delete_val(p)
```

<a id="sym-332165"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lex_test_main.c, строка 57 · function

```
int main(int argc,char ** argv)
```

AST · строки 57–73

```
60 Вызывает cmu_lex_init()
62 Вызывает lookup_and_print(&cmu_lex,"sleekit",NULL)
63 Вызывает lookup_and_print(&cmu_lex,"chair",NULL)
64 Вызывает lookup_and_print(&cmu_lex,"project","n")
65 Вызывает lookup_and_print(&cmu_lex,"project","v")
66 Вызывает lookup_and_print(&cmu_lex,"project","j")
67 Вызывает lookup_and_print(&cmu_lex,"bbcc",NULL)
68 Вызывает lookup_and_print(&cmu_lex,"zzzz",NULL)
69 Вызывает lookup_and_print(&cmu_lex,"crax",NULL)
70 Вызывает lookup_and_print(&cmu_lex,"a","dt")
72 Возвращает 0
```

<a id="sym-332166"></a>

## lpc2ref

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_resynth_main.c, строка 47 · prototype

```
void lpc2ref(const float * lpc,float * rfc,int order)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-0333.md#sym-332205)

<a id="sym-332167"></a>

## ref2lpc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_resynth_main.c, строка 48 · prototype

```
void ref2lpc(const float * rfc,float * lpc,int order)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 171](symbols-0333.md#sym-332170) · [строка 87](symbols-0333.md#sym-332205)

<a id="sym-332168"></a>

## plus_or_minus_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_resynth_main.c, строка 50 · function

```
double plus_or_minus_one()
```

AST · строки 50–58

```
54 Если (rand() > RAND_MAX/2.0)
55   Возвращает 1.0
56 Иначе
57   Возвращает -1.0
```

<a id="sym-332169"></a>

## rand_zero_to_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_resynth_main.c, строка 60 · function

```
double rand_zero_to_one()
```

AST · строки 60–64

```
63 Возвращает rand()/(float)RAND_MAX
```

<a id="sym-332170"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_resynth_main.c, строка 66 · function

```
int main(int argc,char ** argv)
```

AST с фрагментами · строки 66–320

```
68 Объявляет — cst_track *t1;
69 Объявляет — cst_track *me_filters=NULL;
70 Объявляет — cst_wave *w1, *w2, *res=NULL;
71 Объявляет — cst_val *files;
72 Объявляет — cst_features *args;
73 Объявляет — int i, j;
74 Объявляет — int order, o, s;
75 Объявляет — int frame_length;
76 Объявляет — float *lpcs, *residual;
77 Объявляет — float m;
78 Объявляет — const char *f1, *f2;
79 Объявляет — const char *resfn = NULL;
80 Объявляет — int last_peak = 0, next_peak;
81 Объявляет — int period;
82 Объявляет — float power;
83 Объявляет — int rfc=0;
84 Объявляет — int str=0;
85 Объявляет — int fn, fo, ss;
86 Объявляет — float xpulse, xnoise;
87 Объявляет — float fxpulse, fxnoise;
88 Объявляет — float x, me;
89 Объявляет — float *hpulse=NULL, *hnoise=NULL;
90 Объявляет — float *xpulsesig=NULL, *xnoisesig=NULL;
91 Объявляет — int q=0;
92 Объявляет — int position;
93 Объявляет — int lpc_start = 0;
95 Записывает в args значение new_features()
96 Записывает в files значение cst_args(argv,argc, "usage: lpc_resynth OPTIONS INTRACK OUTWAVE\n" "Resynth an lpc track\n" "-res <string> residual (as waveform)\n" "-save_res Save the generated residual\n" "-lpc_start <int> start of lpc params in lpc track {1}\n" "-order <int> LPC order {16}\n" "-str mixed excitation strengths\n" "-me_filters <string> mixed excitation filters\n" "-rfc Coefficents are reflection coefficients\n", args)
109 Записывает в f1 значение val_string(val_car(files))
110 Записывает в f2 значение val_string(val_car(val_cdr(files)))
111 Записывает в t1 значение new_track()
113 Записывает в lpc_start значение flite_get_param_int(args,"-lpc_start",1)
114 Если (feat_present(args,"-rfc"))
115   Записывает в rfc значение 1
116 Если (feat_present(args,"-str"))
117   Записывает в str значение 1
118 Если (feat_present(args,"-me_filters"))
120   Записывает в me_filters значение new_track()
121   Если (cst_track_load_est(me_filters,flite_get_param_string(args,"-me_filters","me_filters.track")) != CST_OK_FORMAT)
123     Вызывает fprintf(stderr, "lpc_resynth: can't read file or wrong format \"%s\"\n", f1)
126     Возвращает -1
128   Записывает в hpulse значение cst_alloc(float,me_filters->num_channels)
129   Записывает в hnoise значение cst_alloc(float,me_filters->num_channels)
130   Записывает в xpulsesig значение cst_alloc(float,me_filters->num_channels)
131   Записывает в xnoisesig значение cst_alloc(float,me_filters->num_channels)
134 Если (cst_track_load_est(t1,f1) != CST_OK_FORMAT)
136   Вызывает fprintf(stderr, "lpc_resynth: can't read file or wrong format \"%s\"\n", f1)
139   Возвращает -1
142 Записывает в w1 значение new_wave()
143 Записывает в w1->sample_rate значение 16000
144 Вызывает cst_wave_resize(w1,160+(int)(t1->times[t1->num_frames-1]*w1->sample_rate),1)
146 Если (feat_present(args,"-res"))
148   Записывает в res значение new_wave()
149   Записывает в resfn значение flite_get_param_string(args,"-res","res.wav")
150   Если (cst_wave_load_riff(res,resfn) != CST_OK_FORMAT)
152     Вызывает fprintf(stderr, "lpc_resynth: can't read file or wrong format \"%s\"\n", resfn)
157 Записывает в w2 значение copy_wave(w1)
159 Записывает в order значение flite_get_param_int(args,"-order",16)
160 Записывает в lpcs значение cst_alloc(float,order)
161 Записывает в s значение order
162 Записывает в residual значение NULL
164 Цикл — for (i=1; i<t1->num_frames; i++)
166   Записывает в frame_length значение 10+(int)(w1->sample_rate*t1->times[i])-s
167   Вызывает cst_free(residual)
168   Записывает в residual значение cst_alloc(float,frame_length)
170   Если (rfc == 1)
171     Вызывает ref2lpc(&(t1->frames[i][lpc_start]),lpcs,order)
172   Иначе
174     Цикл — for (o=0; o<order; o++)
175       Записывает в lpcs[o] значение t1->frames[i][lpc_start+o]
180   Если (str)
182     Цикл — for (fo=0; fo<me_filters->num_channels; fo++)
184       Записывает в hpulse[fo] значение hnoise[fo] = 0.0
185       Записывает в ss значение order+2
186       Цикл — for (fn=0; fn<me_filters->num_frames; fn++)
188         Записывает в me значение me_filters->frames[fn][fo]
189         Обновляет hpulse[fo] операцией += с t1->frames[i][ss+fn] * me
190         Обновляет hnoise[fo] операцией += с (1 - t1->frames[i][ss+fn]) * me
194     Цикл — for (j=0; j<frame_length; j++)
196       Записывает в xnoise значение plus_or_minus_one()
197       Если (t1->frames[i][0] == 0)
199         Записывает в xpulse значение 0.0
201       Иначе
203         Записывает в period значение w1->sample_rate/t1->frames[i][0]
204         Записывает в next_peak значение last_peak + period
205         Ветка препроцессора — #if 0
206           Если (next_peak < (s + j))
208             Записывает в xpulse значение sqrt(period)
209             Записывает в last_peak значение next_peak
212         Ветка препроцессора — #if 1
213           Если (q == 3)
215             Записывает в xpulse значение sqrt(period)/4.0
215             Операция — q--
217           Иначе
217             Если (q == 2)
219               Записывает в xpulse значение sqrt(period)/2.0
219               Операция — q--
221             Иначе
221               Если (q == 1)
223                 Записывает в xpulse значение sqrt(period)/4.0
223                 Операция — q--
225               Иначе
225                 Если (next_peak < (s + j))
227                   Записывает в xpulse значение sqrt(period)/4.0
228                   Записывает в q значение 3
229                   Записывает в last_peak значение next_peak
232         Объявляет — else xpulse = 0;
235       Записывает в fxpulse значение fxnoise = 0.0
236       Цикл — for (fo=me_filters->num_channels-1; fo>0; fo--)
238         Обновляет fxpulse операцией += с hpulse[fo] * xpulsesig[fo]
239         Обновляет fxnoise операцией += с hnoise[fo] * xnoisesig[fo]
241         Записывает в xpulsesig[fo] значение xpulsesig[fo-1]
242         Записывает в xnoisesig[fo] значение xnoisesig[fo-1]
244       Обновляет fxpulse операцией += с hpulse[0] * xpulse
245       Обновляет fxnoise операцией += с hnoise[0] * xnoise
246       Записывает в xpulsesig[0] значение xpulse
247       Записывает в xnoisesig[0] значение xnoise
249       Записывает в x значение fxpulse + fxnoise
251       Записывает в residual[j] значение x * sqrt(t1->frames[i][1])
255   Иначе
255     Если (resfn)
257       Цикл — for (j=0; j<frame_length; j++)
258         Записывает в residual[j] значение res->samples[s-order+j]
261     Иначе
261       Если ((t1->frames[i][0] == 0) || (t1->frames[i][t1->num_channels-1] == 0))
264         Вызывает printf("awb_debug unvoiced %d\n",i)
265         Записывает в m значение sqrt(t1->frames[i][1])
266         Цикл — for (j=0; j<frame_length; j++)
267           Записывает в residual[j] значение m*rand_zero_to_one()*plus_or_minus_one()
268         Записывает в last_peak значение s
270       Иначе
272         Вызывает printf("awb_debug voiced %d\n",i)
273         Записывает в period значение w1->sample_rate/t1->frames[i][0]
274         Записывает в next_peak значение last_peak + period
275         Вызывает memset(residual,0,sizeof(float)*frame_length)
276         Если (next_peak < (s + frame_length))
278           Вызывает printf("awb_debug ping voiced %d\n",i)
279           Записывает в power значение sqrt(t1->frames[i][1])*frame_length
280           Если (next_peak-s < 2)
281             Записывает в position значение 2
282           Иначе
283             Записывает в position значение next_peak-s
285           Записывает в residual[position-2] значение power/4
286           Записывает в residual[position-1] значение power/2
287           Записывает в residual[position] значение power/4
288           Записывает в last_peak значение next_peak
293   Цикл — for (j=0; j< frame_length; j++)
295     Записывает в w1->samples[s] значение residual[j]
296     Записывает в w2->samples[s] значение residual[j]
297     Цикл — for (o=0; (o < order) && ((s-order) > 0); o++)
298       Обновляет w1->samples[s] операцией += с lpcs[o]*w1->samples[s-o-1]
299     Операция — s++
303 Вызывает cst_wave_save_riff(w1,f2)
304 Если (feat_present(args,"-save_res"))
305   Вызывает cst_wave_save_riff(w2,"residual.wav")
307 Вызывает cst_free(residual)
308 Вызывает cst_free(hpulse)
309 Вызывает cst_free(hnoise)
310 Вызывает cst_free(xpulsesig)
311 Вызывает cst_free(xnoisesig)
312 Вызывает delete_features(args)
313 Вызывает delete_wave(w1)
314 Вызывает delete_wave(w2)
315 Вызывает delete_wave(res)
316 Вызывает delete_track(t1)
317 Вызывает delete_track(me_filters)
319 Возвращает 0
```

<a id="sym-332171"></a>

## inv_lpc_filterd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_test2_main.c, строка 47 · function

```
void inv_lpc_filterd(short * sig,float * a,int order,double * res,int size)
```

AST · строки 47–66

```
49 Объявляет — int i, j;
50 Объявляет — double r;
51 Цикл — for (i = 0; i < order; i++)
53   Записывает в r значение sig[i]
54   Цикл — for (j = 1; j < order; j++) /* if (i-j >= 0) */
56     Обновляет r операцией -= с a[j] * (double)sig[i - j]
57   Записывает в res[i] значение r
59 Цикл — for (i = order; i < size; i++)
61   Записывает в r значение sig[i]
62   Цикл — for (j = 1; j < order; j++)
63     Обновляет r операцией -= с a[j] * (double)sig[i - j]
64   Записывает в res[i] значение r
```

<a id="sym-332172"></a>

## find_residual

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_test2_main.c, строка 68 · function

```
cst_wave * find_residual(cst_wave * sig,cst_track * lpc)
```

AST с фрагментами · строки 68–98

```
70 Объявляет — cst_wave *res;
71 Объявляет — int i;
72 Объявляет — double *resd;
73 Объявляет — int size,start,end;
75 Записывает в res значение new_wave()
76 Вызывает cst_wave_resize(res,sig->num_samples,1)
77 Записывает в res->sample_rate значение sig->sample_rate
78 Записывает в resd значение cst_alloc(double,sig->num_samples)
80 Записывает в start значение lpc->num_channels
81 Цикл — for (i=0; i<lpc->num_frames; i++)
83   Записывает в end значение (int)((float)sig->sample_rate * lpc->times[i])
84   Записывает в size значение end - start
86   Вызывает inv_lpc_filterd(&sig->samples[start],lpc->frames[i],lpc->num_channels, &resd[start],size)
89   Записывает в start значение end
92 Цикл — for (i=0; i<res->num_samples; i++)
93   Записывает в res->samples[i] значение resd[i]
95 Вызывает cst_free(resd)
97 Возвращает res
```

<a id="sym-332173"></a>

## lpc_filterd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_test2_main.c, строка 100 · function

```
void lpc_filterd(short * res,float * a,int order,double * sig,int size)
```

AST · строки 100–119

```
102 Объявляет — int i, j;
103 Объявляет — double r;
104 Цикл — for (i = 0; i < order; i++)
106   Записывает в r значение res[i]
107   Цикл — for (j = 1; j < order; j++) /* if (i-j >= 0) */
109     Обновляет r операцией += с a[j] * (double)sig[i - j]
110   Записывает в sig[i] значение r
112 Цикл — for (i = order; i < size; i++)
114   Записывает в r значение res[i]
115   Цикл — for (j = 1; j < order; j++)
116     Обновляет r операцией += с a[j] * (double)sig[i - j]
117   Записывает в sig[i] значение r
```

<a id="sym-332174"></a>

## reconstruct_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_test2_main.c, строка 121 · function

```
cst_wave * reconstruct_wave(cst_wave * res,cst_track * lpc)
```

AST с фрагментами · строки 121–152

```
123 Объявляет — cst_wave *sig;
124 Объявляет — int i;
125 Объявляет — double *sigd;
126 Объявляет — int start, end, size;
128 Записывает в sig значение new_wave()
129 Вызывает cst_wave_resize(sig,res->num_samples,1)
130 Записывает в sig->sample_rate значение res->sample_rate
131 Записывает в sigd значение cst_alloc(double,sig->num_samples)
133 Записывает в start значение 0
134 Цикл — for (i=0; i<lpc->num_frames; i++)
136   Записывает в end значение (int)((float)sig->sample_rate * lpc->times[i])
137   Записывает в size значение end - start
139   Вызывает lpc_filterd(&res->samples[start], lpc->frames[i],lpc->num_channels, &sigd[start],size)
143   Записывает в start значение end
146 Цикл — for (i=0; i<sig->num_samples; i++)
147   Записывает в sig->samples[i] значение sigd[i]
149 Вызывает cst_free(sigd)
151 Возвращает sig
```

<a id="sym-332175"></a>

## lpc_filterde

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_test2_main.c, строка 157 · function

```
void lpc_filterde(unsigned char * resulaw,unsigned short * as,int order,short * sig,int size)
```

AST с фрагментами · строки 157–195

```
162 Объявляет — int i, j;
163 Объявляет — float r;
164 Объявляет — float *a;
165 Объявляет — float *sigf;
167 Записывает в a значение cst_alloc(float,order)
168 Цикл — for (i=1; i<order; i++)
169   Записывает в a[i] значение (((float)as[i]/65535.0)*lpc_range)+lpc_min
170 Записывает в sigf значение cst_alloc(float,size)
171 Цикл — for (i=0; i<size; i++)
172   Записывает в sigf[i] значение sig[i]
174 Цикл — for (i = 0; i < order; i++)
176   Записывает в r значение cst_ulaw_to_short(resulaw[i])
177   Цикл — for (j = 1; j < order; j++) /* if (i-j >= 0) */
179     Обновляет r операцией += с a[j] * (float)sigf[i - j]
180   Записывает в sigf[i] значение r
182 Цикл — for (i = order; i < size; i++)
184   Записывает в r значение cst_ulaw_to_short(resulaw[i])
185   Цикл — for (j = 1; j < order; j++)
186     Обновляет r операцией += с a[j] * (float)sigf[i - j]
187   Записывает в sigf[i] значение r
190 Цикл — for (i=0; i<size; i++)
191   Записывает в sig[i] значение sigf[i]
193 Вызывает cst_free(sigf)
```

<a id="sym-332176"></a>

## reconstruct_wavee

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_test2_main.c, строка 197 · function

```
cst_wave * reconstruct_wavee(cst_wave * res,cst_track * lpc)
```

AST с фрагментами · строки 197–238

```
199 Объявляет — cst_wave *sig;
200 Объявляет — int i,j;
201 Объявляет — short *sigd;
202 Объявляет — int start, end, size;
203 Объявляет — unsigned short *as;
204 Объявляет — unsigned char *resulaw;
206 Записывает в sig значение new_wave()
207 Вызывает cst_wave_resize(sig,res->num_samples,1)
208 Записывает в sig->sample_rate значение res->sample_rate
209 Записывает в sigd значение cst_alloc(short,sig->num_samples)
210 Записывает в as значение cst_alloc(unsigned short,lpc->num_channels)
212 Записывает в resulaw значение cst_alloc(unsigned char, res->num_samples)
213 Цикл — for (i=0; i<res->num_samples; i++)
214   Записывает в resulaw[i] значение cst_short_to_ulaw(res->samples[i])
216 Записывает в start значение 0
217 Цикл — for (i=0; i<lpc->num_frames; i++)
219   Записывает в end значение (int)((float)sig->sample_rate * lpc->times[i])
220   Записывает в size значение end - start
222   Цикл — for (j=1; j<lpc->num_channels; j++)
223     Записывает в as[j] значение (((lpc->frames[i][j]-lpc_min)/lpc_range)*65535.0)
225   Вызывает lpc_filterde(&resulaw[start], as,lpc->num_channels, &sigd[start],size)
229   Записывает в start значение end
232 Цикл — for (i=0; i<sig->num_samples; i++)
233   Записывает в sig->samples[i] значение sigd[i]
235 Вызывает cst_free(sigd)
237 Возвращает sig
```

<a id="sym-332177"></a>

## dumdum

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_test2_main.c, строка 240 · function

```
cst_wave * dumdum(cst_wave * res,cst_track * lpc)
```

AST с фрагментами · строки 240–286

```
242 Объявляет — cst_lpcres *lpcres;
243 Объявляет — int i,j,s;
244 Объявляет — unsigned short *bbb;
245 Объявляет — int start,end,size;
246 Объявляет — FILE *ofd;
248 Записывает в lpcres значение new_lpcres()
249 Вызывает lpcres_resize_frames(lpcres,lpc->num_frames)
250 Записывает в lpcres->num_channels значение lpc->num_channels-1
251 Записывает в start значение 0
252 Цикл — for (i=0; i<lpc->num_frames; i++)
254   Записывает в bbb значение cst_alloc(unsigned short,lpc->num_channels-1)
255   Цикл — for (j=1; j<lpc->num_channels; j++)
256     Записывает в bbb[j-1] значение (unsigned short) (((lpc->frames[i][j]-lpc_min)/lpc_range)*65535)
258   Записывает в lpcres->frames[i] значение bbb
259   Записывает в end значение lpc->times[i]*res->sample_rate
260   Записывает в lpcres->times[i] значение lpc->times[i]
261   Записывает в size значение end - start
262   Записывает в lpcres->sizes[i] значение size
263   Записывает в start значение end
265 Вызывает lpcres_resize_samples(lpcres,res->num_samples)
266 Записывает в lpcres->lpc_min значение lpc_min
267 Записывает в lpcres->lpc_range значение lpc_range
268 Записывает в lpcres->sample_rate значение res->sample_rate
269 Цикл — for (i=0; i<res->num_samples; i++)
270   Записывает в lpcres->residual[i] значение cst_short_to_ulaw(res->samples[i])
272 Записывает в ofd значение fopen("lpc1.lpc","w")
273 Цикл — for (s=0,i=0; i<lpcres->num_frames; i++)
275   Вызывает fprintf(ofd,"%d %d %d\n",i,lpcres->times[i],lpcres->sizes[i])
276   Цикл — for (j=0; j < lpcres->num_channels; j++)
277     Вызывает fprintf(ofd,"%d ",lpcres->frames[i][j])
278   Вызывает fprintf(ofd,"\n")
279   Цикл — for (j=0; j < lpcres->sizes[i]; j++,s++)
280     Вызывает fprintf(ofd,"%d ",lpcres->residual[s])
281   Вызывает fprintf(ofd,"\n")
283 Вызывает fclose(ofd)
285 Возвращает lpc_resynth(lpcres)
```

<a id="sym-332178"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_test2_main.c, строка 288 · function

```
int main(int argc,char ** argv)
```

AST · строки 288–336

```
291 Объявляет — cst_wave *w,*res,*sig,*w2, *w3;
292 Объявляет — cst_track *lpc;
293 Объявляет — int i;
294 Объявляет — double r;
296 Если (argc != 3)
298   Вызывает fprintf(stderr,"usage: lpc_test2 LPC WAVEFILE\n")
299   Возвращает 1
302 Записывает в lpc значение new_track()
303 Вызывает cst_track_load_est(lpc,argv[1])
304 Записывает в sig значение new_wave()
305 Вызывает cst_wave_load_riff(sig,argv[2])
307 Записывает в res значение find_residual(sig,lpc)
309 Записывает в w значение reconstruct_wave(res,lpc)
311 Вызывает cst_wave_save_riff(res,"res.wav")
312 Вызывает cst_wave_save_riff(w,"new.wav")
314 Записывает в w2 значение reconstruct_wavee(res,lpc)
315 Вызывает cst_wave_save_riff(w2,"newe.wav")
317 Записывает в w3 значение dumdum(res,lpc)
318 Вызывает cst_wave_save_riff(w3,"newr.wav")
320 Цикл — for (r=0.0,i=0; i<sig->num_samples; i++)
321   Обновляет r операцией += с ((float)sig->samples[i]-(float)w->samples[i]) * ((float)sig->samples[i]-(float)w->samples[i])
323 Обновляет r операцией /= с sig->num_samples
324 Вызывает printf("orig/new %f\n",sqrt(r))
325 Цикл — for (r=0.0,i=0; i<sig->num_samples; i++)
326   Обновляет r операцией += с ((float)sig->samples[i]-(float)w2->samples[i]) * ((float)sig->samples[i]-(float)w2->samples[i])
328 Обновляет r операцией /= с sig->num_samples
329 Вызывает printf("orig/newe %f\n",sqrt(r))
330 Цикл — for (r=0.0,i=0; i<sig->num_samples; i++)
331   Обновляет r операцией += с ((float)sig->samples[i]-(float)w3->samples[i]) * ((float)sig->samples[i]-(float)w3->samples[i])
333 Обновляет r операцией /= с sig->num_samples
334 Вызывает printf("orig/newr %f\n",sqrt(r))
335 Возвращает 0
```

<a id="sym-332179"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/lpc_test_main.c, строка 45 · function

```
int main(int argc,char ** argv)
```

AST с фрагментами · строки 45–91

```
48 Объявляет — cst_wave *w,*res;
49 Объявляет — cst_track *lpc;
50 Объявляет — cst_lpcres *lpcres;
51 Объявляет — int i,j;
52 Объявляет — float lpcmin = -2.709040;
53 Объявляет — float lpcrange = 2.328840+2.709040;
54 Объявляет — unsigned short *bbb;
56 Если (argc != 4)
58   Вызывает fprintf(stderr,"usage: lpc_test LPC RESIDUAL WAVEFILE\n")
59   Возвращает 1
62 Записывает в lpc значение new_track()
63 Вызывает cst_track_load_est(lpc,argv[1])
64 Записывает в res значение new_wave()
65 Вызывает cst_wave_load_riff(res,argv[2])
67 Записывает в lpcres значение new_lpcres()
68 Вызывает lpcres_resize_frames(lpcres,lpc->num_frames)
69 Записывает в lpcres->num_channels значение lpc->num_channels-1
70 Цикл — for (i=0; i<lpc->num_frames; i++)
72   Записывает в bbb значение cst_alloc(unsigned short,lpc->num_channels-1)
73   Цикл — for (j=1; j<lpc->num_channels; j++)
74     Записывает в bbb[j-1] значение (unsigned short) (((lpc->frames[i][j]-lpcmin)/lpcrange)*65535)
76   Записывает в lpcres->frames[i] значение bbb
77   Записывает в lpcres->sizes[i] значение track_frame_shift(lpc,i)*res->sample_rate
79 Вызывает lpcres_resize_samples(lpcres,res->num_samples)
80 Записывает в lpcres->lpc_min значение lpcmin
81 Записывает в lpcres->lpc_range значение lpcrange
82 Записывает в lpcres->sample_rate значение res->sample_rate
83 Цикл — for (i=0; i<res->num_samples; i++)
84   Записывает в lpcres->residual[i] значение cst_short_to_ulaw(res->samples[i])
86 Записывает в w значение lpc_resynth(lpcres)
88 Вызывает cst_wave_save_riff(w,argv[3])
90 Возвращает 0
```

<a id="sym-332180"></a>

## register_cmu_us_slt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/multi_thread_main.c, строка 49 · prototype

```
cst_voice * register_cmu_us_slt(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-332181"></a>

## flite_set_voice_list

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/multi_thread_main.c, строка 51 · function

```
cst_val * flite_set_voice_list(const char * voxdir)
```

AST · строки 51–56

```
53 Записывает в flite_voice_list значение cons_val(voice_val(register_cmu_us_slt(voxdir)),flite_voice_list)
54 Записывает в flite_voice_list значение val_reverse(flite_voice_list)
55 Возвращает flite_voice_list
```

<a id="sym-332182"></a>

## init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/multi_thread_main.c, строка 58 · function

```
void init()
```

AST · строки 58–63

```
59 Вызывает flite_init()
60 Вызывает flite_set_voice_list(NULL)
61 Записывает в voice значение flite_voice_select("cmu_us_slt")
```

<a id="sym-332183"></a>

## synth_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/multi_thread_main.c, строка 65 · function

```
float synth_text(char * text)
```

AST · строки 65–69

```
66 Объявляет — float dur;
67 Записывает в dur значение flite_text_to_speech(text, voice, "none")
68 Возвращает dur
```

<a id="sym-332184"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/multi_thread_main.c, строка 71 · function

```
int main()
```

AST · строки 71–80

```
72 Вызывает init()
73 Объявляет — int i;
74 Операция — #pragma omp parallel for
75 Цикл — for (i=0; i<50; i++)
76   Вызывает printf("%d %d %f\n", omp_get_thread_num(), i, synth_text("Hello"))
79 Возвращает 0
```

<a id="sym-332185"></a>

## print_and_delete

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/nums_test_main.c, строка 45 · function

```
void print_and_delete(cst_val * p)
```

AST · строки 45–50

```
47 Вызывает val_print(stdout,p)
48 Вызывает printf("\n")
49 Вызывает delete_val(p)
```

<a id="sym-332186"></a>

## nums

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/nums_test_main.c, строка 52 · function

```
void nums(const char * w)
```

AST · строки 52–56

```
54 Вызывает printf("Number: %s\n",w)
55 Вызывает print_and_delete(en_exp_number(w))
```

<a id="sym-332187"></a>

## digits

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/nums_test_main.c, строка 58 · function

```
void digits(const char * w)
```

AST · строки 58–62

```
60 Вызывает printf("Digits: %s\n",w)
61 Вызывает print_and_delete(en_exp_digits(w))
```

<a id="sym-332188"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/nums_test_main.c, строка 64 · function

```
int main(int argc,char ** argv)
```

AST · строки 64–85

```
66 Операция — (void)argc
67 Операция — (void)argv
69 Вызывает nums("13")
70 Вызывает nums("1986")
71 Вызывает nums("1234567890")
72 Вызывает nums("100")
73 Вызывает nums("10001")
74 Вызывает nums("10101")
75 Вызывает nums("432567")
76 Вызывает nums("432500")
77 Вызывает nums("1000523")
78 Вызывает nums("1111111111111")
80 Вызывает digits("123")
81 Вызывает digits("1")
82 Вызывает digits("1234567809")
84 Возвращает 0
```

<a id="sym-332189"></a>

## play_client_main_usage

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/play_client_main.c, строка 45 · function

```
int play_client_main_usage()
```

AST · строки 45–56

```
47 Вызывает printf("simple audio server: client program\n")
48 Вызывает printf("usage:  play_client [-s SERVERNAME] [-p PORTNUMBER] [-e ENCODING ] WAVEFORM0 ...\n")
49 Вызывает printf("Send waveforms to a named audio sever\n")
50 Вызывает printf("Default server is \"localhost\" default port is %d\n", CST_AUDIO_DEFAULT_PORT)
52 Вызывает printf("Default encoding is short, but you can choose ulaw too\n")
53 Вызывает printf("If encoding is ulaw, transfer is as 8 bit mulaw (i.e. quicker)\n")
55 Возвращает 0
```

<a id="sym-332190"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/play_client_main.c, строка 58 · function

```
int main(int argc,char ** argv)
```

AST · строки 58–136

```
60 Объявляет — cst_wave *w;
61 Объявляет — int port;
62 Объявляет — char *server;
63 Объявляет — char *encoding;
64 Объявляет — int i,iw;
66 Записывает в port значение CST_AUDIO_DEFAULT_PORT
67 Записывает в server значение CST_AUDIO_DEFAULT_SERVER
68 Записывает в encoding значение CST_AUDIO_DEFAULT_ENCODING
70 Если (argc == 1)
72   Вызывает play_client_main_usage()
73   Возвращает 1
76 Если ((cst_streq("-h",argv[1])) || (cst_streq("-help",argv[1])) || (cst_streq("--help",argv[1])))
80   Вызывает play_client_main_usage()
81   Возвращает 1
83 Записывает в iw значение 1
85 Если (cst_streq("-s",argv[iw]))
87   Если (argc < iw+1)
89     Вызывает fprintf(stderr,"ERROR: no servername given\n")
90     Вызывает play_client_main_usage()
91     Возвращает 1
93   Записывает в server значение argv[iw+1]
94   Обновляет iw операцией += с 2
97 Если (cst_streq("-p",argv[iw]))
99   Если (argc < iw+1)
101     Вызывает fprintf(stderr,"ERROR: no port given\n")
102     Вызывает play_client_main_usage()
103     Возвращает 1
105   Записывает в port значение atoi(argv[iw+1])
106   Обновляет iw операцией += с 2
109 Если (cst_streq("-e",argv[iw]))
111   Если (argc < iw+1)
113     Вызывает fprintf(stderr,"ERROR: no encoding given\n")
114     Вызывает play_client_main_usage()
115     Возвращает 1
117   Записывает в encoding значение argv[iw+1]
118   Обновляет iw операцией += с 2
121 Цикл — for (i=iw; i<argc; i++)
123   Записывает в w значение new_wave()
124   Если (cst_wave_load_riff(w,argv[i]) != CST_OK_FORMAT)
126     Вызывает fprintf(stderr, "play_wave: can't read file or wrong format \"%s\"\n", argv[i])
129     Переходит к следующей итерации — continue;
131   Вызывает play_wave_client(w,server,port,encoding)
132   Вызывает delete_wave(w)
135 Возвращает 0
```

<a id="sym-332191"></a>

## play_server_main_usage

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/play_server_main.c, строка 45 · function

```
int play_server_main_usage()
```

AST · строки 45–53

```
47 Вызывает printf("simple audio server\n")
48 Вызывает printf("usage:  play_server [PORTNUMBER]\n")
49 Вызывает printf("Sit and listen on socket number PORTNUMBER and play waveforms\n")
50 Вызывает printf("Send to it, default PORTNUMBER is %d\n", CST_AUDIO_DEFAULT_PORT)
52 Возвращает 0
```

<a id="sym-332192"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/play_server_main.c, строка 55 · function

```
int main(int argc,char ** argv)
```

AST · строки 55–82

```
57 Объявляет — int port;
59 Записывает в port значение CST_AUDIO_DEFAULT_PORT
61 Если (argc > 1)
63   Если ((cst_streq("-h",argv[1])) || (cst_streq("-help",argv[1])) || (cst_streq("--help",argv[1])))
67     Вызывает play_server_main_usage()
68     Возвращает -1
70   Записывает в port значение atoi(argv[1])
71   Если (port <= 0)
73     Вызывает fprintf(stderr,"invalid port number: %d\n",port)
74     Возвращает -1
78 Вызывает auserver(port)
80 Возвращает 0
```

<a id="sym-332193"></a>

## my_call_back

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/play_sync_main.c, строка 45 · function

```
int my_call_back(cst_item * i)
```

AST · строки 45–60

```
47 Объявляет — const char *name;
49 Записывает в name значение item_feat_string(i,"name")
50 Если (cst_streq(name,"__silence__"))
51   Вызывает printf("\n")
52 Иначе
55   Вызывает printf("%s ",name)
56   Вызывает fflush(stdout)
59 Возвращает CST_OK_FORMAT
```

<a id="sym-332194"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/play_sync_main.c, строка 62 · function

```
int main(int argc,char ** argv)
```

AST · строки 62–85

```
64 Объявляет — cst_wave *w;
65 Объявляет — cst_relation *r;
66 Объявляет — cst_utterance *u;
68 Если (argc != 3)
70   Вызывает fprintf(stderr,"usage: play_wave_sync WAVEFILE LABELFILE\n")
71   Возвращает 1
74 Записывает в w значение new_wave()
75 Если (cst_wave_load_riff(w,argv[1]) != CST_OK_FORMAT)
76   Возвращает -1
77 Записывает в u значение new_utterance()
78 Записывает в r значение utt_relation_create(u,"FOO")
79 Если (relation_load(r,argv[2]) != CST_OK_FORMAT)
80   Возвращает -1
82 Вызывает play_wave_sync(w,r,my_call_back)
84 Возвращает 0
```

<a id="sym-332195"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/play_wave_main.c, строка 44 · function

```
int main(int argc,char ** argv)
```

AST · строки 44–71

```
47 Объявляет — cst_wave *w;
48 Объявляет — int i;
50 Если (argc == 1)
52   Вызывает fprintf(stderr,"usage: play_wave WAVEFILE\n")
53   Возвращает 1
56 Цикл — for (i=1; i<argc; i++)
58   Записывает в w значение new_wave()
59   Если (cst_wave_load_riff(w,argv[i]) != CST_OK_FORMAT)
61     Вызывает fprintf(stderr, "play_wave: can't read file or wrong format \"%s\"\n", argv[i])
64     Переходит к следующей итерации — continue;
66   Вызывает play_wave(w)
67   Вызывает delete_wave(w)
70 Возвращает 0
```

<a id="sym-332196"></a>

## audio_set_sample_rate_vw

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/record_in_noise_main.c, строка 58 · function

```
int audio_set_sample_rate_vw(int afd,int sample_rate)
```

AST · строки 58–92

```
60 Объявляет — int fmt;
61 Объявляет — int sfmts;
62 Объявляет — int stereo=0;
63 Объявляет — int sstereo=0;
64 Объявляет — int osample_rate;
65 Объявляет — int channels=1;
67 Вызывает ioctl(afd,SNDCTL_DSP_RESET,0)
68 Записывает в sstereo значение stereo
69 Вызывает ioctl(afd,SNDCTL_DSP_STEREO,&sstereo)
71 Если (sstereo != stereo)
72   Записывает в osample_rate значение sample_rate / 2
73 Иначе
74   Записывает в osample_rate значение sample_rate
75 Вызывает ioctl(afd,SNDCTL_DSP_SPEED,&osample_rate)
76 Вызывает ioctl(afd,SNDCTL_DSP_CHANNELS,&channels)
77 Вызывает ioctl(afd,SNDCTL_DSP_GETFMTS,&sfmts)
79 Если (sfmts == AFMT_U8)
80   Записывает в fmt значение AFMT_U8
81 Иначе
81   Если (CST_LITTLE_ENDIAN)
82     Записывает в fmt значение AFMT_S16_LE
83   Иначе
84     Записывает в fmt значение AFMT_S16_BE
86 Вызывает ioctl(afd,SNDCTL_DSP_SETFMT,&fmt)
88 Если (fmt == AFMT_U8)
89   Возвращает -1
90 Иначе
91   Возвращает 0
```

<a id="sym-332197"></a>

## sigint_handler

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/record_in_noise_main.c, строка 95 · function

```
void sigint_handler(int a)
```

Выполняет присваивание still_record из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в still_record значение 0
```

<a id="sym-332198"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/record_in_noise_main.c, строка 100 · function

```
int main(int argc,char ** argv)
```

AST · строки 100–178

```
103 Объявляет — cst_wave *w, *noise;
104 Объявляет — cst_features *args;
105 Объявляет — cst_val *files;
106 Объявляет — int r, n, d, i, j, m;
107 Объявляет — int desired_samples;
108 Объявляет — float nscale;
109 Объявляет — const char *ofile;
110 Объявляет — const char *nfile;
112 Записывает в args значение new_features()
113 Записывает в files значение cst_args(argv,argc, "usage: record_in_noise OPTIONS\n" "Record a waveform while playing noise\n" "-noise <string> waveform contain noise\n" "-nscale <float> noise scale\n" "-f <int>        frequency for recording\n" "-o <string>     Output filename for recording\n" "-t <float>      Desired time in seconds\n", args)
124 Записывает в desired_rate значение get_param_int(args,"-f",16000)
125 Записывает в desired_time значение get_param_float(args,"-t",3.0)
126 Записывает в ofile значение get_param_string(args,"-o","record.wav")
127 Записывает в nfile значение get_param_string(args,"-noise","noise.wav")
128 Записывает в nscale значение get_param_float(args,"-nscale",1.0)
130 Записывает в noise значение new_wave()
131 Если (cst_wave_load_riff(noise,nfile) < 0)
133   Вызывает cst_error()
135 Вызывает cst_wave_rescale(noise,(int)(65535.0 * nscale))
137 Записывает в r значение open(vw_audio_device,O_RDWR)
138 Вызывает audio_set_sample_rate_vw(r,desired_rate)
140 Вызывает signal(SIGINT,sigint_handler)
142 Записывает в w значение new_wave()
143 Записывает в w->sample_rate значение desired_rate
144 Записывает в desired_samples значение desired_time * desired_rate
146 Вызывает cst_wave_resize(w,desired_samples,1)
148 Записывает в d значение 256
148 Записывает в n значение d
149 Цикл — for (i=0,j=0; still_record && ((desired_time < 0) || (i < desired_samples)); i+=n,j+=m)
153   Если (j+256 >= noise->num_samples)
154     Записывает в j значение 0
155   Если (desired_time < 0)
157     Если (i+n > w->num_samples)
158       Вызывает cst_wave_resize(w,w->num_samples*1.25,1)
160   Иначе
160     Если (i+n > w->num_samples)
161       Записывает в d значение w->num_samples - i
163   Записывает в m значение write(r,&noise->samples[j],d*sizeof(short))
164   Записывает в n значение read(r,&w->samples[i],d*sizeof(short))
165   Обновляет n операцией /= с 2
166   Обновляет m операцией /= с 2
169 Вызывает cst_wave_resize(w,i,1)
171 Вызывает cst_wave_save_riff(w,ofile)
173 Если (desired_time < 0)
174   Вызывает printf("wrote %d samples %f to %s\n", i,(float)i/(float)desired_rate,ofile)
177 Возвращает 0
```

<a id="sym-332199"></a>

## audio_set_sample_rate_vw

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/record_wave_main.c, строка 58 · function

```
int audio_set_sample_rate_vw(int afd,int sample_rate)
```

AST · строки 58–92

```
60 Объявляет — int fmt;
61 Объявляет — int sfmts;
62 Объявляет — int stereo=0;
63 Объявляет — int sstereo=0;
64 Объявляет — int osample_rate;
65 Объявляет — int channels=1;
67 Вызывает ioctl(afd,SNDCTL_DSP_RESET,0)
68 Записывает в sstereo значение stereo
69 Вызывает ioctl(afd,SNDCTL_DSP_STEREO,&sstereo)
71 Если (sstereo != stereo)
72   Записывает в osample_rate значение sample_rate / 2
73 Иначе
74   Записывает в osample_rate значение sample_rate
75 Вызывает ioctl(afd,SNDCTL_DSP_SPEED,&osample_rate)
76 Вызывает ioctl(afd,SNDCTL_DSP_CHANNELS,&channels)
77 Вызывает ioctl(afd,SNDCTL_DSP_GETFMTS,&sfmts)
79 Если (sfmts == AFMT_U8)
80   Записывает в fmt значение AFMT_U8
81 Иначе
81   Если (CST_LITTLE_ENDIAN)
82     Записывает в fmt значение AFMT_S16_LE
83   Иначе
84     Записывает в fmt значение AFMT_S16_BE
86 Вызывает ioctl(afd,SNDCTL_DSP_SETFMT,&fmt)
88 Если (fmt == AFMT_U8)
89   Возвращает -1
90 Иначе
91   Возвращает 0
```

<a id="sym-332200"></a>

## sigint_handler

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/record_wave_main.c, строка 95 · function

```
void sigint_handler(int a)
```

Выполняет присваивание still_record из 0. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 95–98

```
97 Записывает в still_record значение 0
```

<a id="sym-332201"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/record_wave_main.c, строка 100 · function

```
int main(int argc,char ** argv)
```

AST · строки 100–169

```
103 Объявляет — cst_wave *w;
104 Объявляет — int r, n, d, i;
105 Объявляет — int desired_samples;
106 Объявляет — char * ofile="record.wav";
108 Если (argc == 1)
110   Вызывает fprintf(stderr,"usage: record_wave -f FREQ -t TIME WAVEFILE\n")
111   Возвращает 1
114 Цикл — for (i=1; i<argc; i++)
116   Если ((i+1 < argc) && (cst_streq(argv[i],"-f")))
118     Записывает в desired_rate значение atoi(argv[i+1])
119     Операция — i++
121   Иначе
121     Если ((i+1 < argc) && (cst_streq(argv[i],"-t")))
123       Записывает в desired_time значение atof(argv[i+1])
124       Операция — i++
126     Иначе
127       Записывает в ofile значение argv[i]
130 Записывает в r значение open(vw_audio_device,O_RDONLY)
131 Вызывает audio_set_sample_rate_vw(r,desired_rate)
133 Вызывает signal(SIGINT,sigint_handler)
135 Записывает в w значение new_wave()
136 Записывает в w->sample_rate значение desired_rate
137 Если (desired_time > 0)
138   Записывает в desired_samples значение desired_time * desired_rate
139 Иначе
140   Записывает в desired_samples значение 5 * desired_rate
142 Вызывает cst_wave_resize(w,desired_samples,1)
144 Записывает в d значение 256
144 Записывает в n значение d
145 Цикл — for (i=0; still_record && ((desired_time < 0) || (i < desired_samples)); i+=n)
149   Если (desired_time < 0)
151     Если (i+n > w->num_samples)
152       Вызывает cst_wave_resize(w,w->num_samples*1.25,1)
154   Иначе
154     Если (i+n > w->num_samples)
155       Записывает в d значение w->num_samples - i
157   Записывает в n значение read(r,&w->samples[i],d*sizeof(short))
158   Обновляет n операцией /= с 2
161 Вызывает cst_wave_resize(w,i,1)
162 Вызывает cst_wave_save(w,ofile,"riff")
164 Если (desired_time < 0)
165   Вызывает printf("wrote %d samples %f to %s\n", i,(float)i/(float)desired_rate,ofile)
168 Возвращает 0
```

<a id="sym-332202"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/regex_test_main.c, строка 57 · function

```
int main(int argc,char ** argv)
```

AST · строки 57–97

```
59 Объявляет — int i;
60 Объявляет — cst_regex *commaint;
62 Записывает в commaint значение new_cst_regex("[0-9][0-9]?[0-9]?,\\([0-9][0-9][0-9],\\)*[0-9][0-9][0-9]\\(\\.[0-9]+\\)?")
64 Цикл — for (i=0; rtests[i]; i++)
66   Вызывает printf("\"%s\"\n",rtests[i])
67   Вызывает printf(" %.8s %c\n", "white",(cst_regex_match(cst_rx_white,rtests[i]) ? 't' : 'f'))
69   Вызывает printf(" %.8s %c\n", "alpha",(cst_regex_match(cst_rx_alpha,rtests[i]) ? 't' : 'f'))
71   Вызывает printf(" %.8s %c\n", "upper", (cst_regex_match(cst_rx_uppercase,rtests[i]) ? 't' : 'f'))
74   Вызывает printf(" %.8s %c\n", "lower", (cst_regex_match(cst_rx_lowercase,rtests[i]) ? 't' : 'f'))
77   Вызывает printf(" %.8s %c\n", "alphanum", (cst_regex_match(cst_rx_alphanum,rtests[i]) ? 't' : 'f'))
80   Вызывает printf(" %.8s %c\n", "ident", (cst_regex_match(cst_rx_identifier,rtests[i]) ? 't' : 'f'))
83   Вызывает printf(" %.8s %c\n", "int", (cst_regex_match(cst_rx_int,rtests[i]) ? 't' : 'f'))
86   Вызывает printf(" %.8s %c\n", "double", (cst_regex_match(cst_rx_double,rtests[i]) ? 't' : 'f'))
89   Вызывает printf(" %.8s %c\n", "commaint", (cst_regex_match(commaint,rtests[i]) ? 't' : 'f'))
94 Вызывает delete_cst_regex(commaint)
96 Возвращает 0
```

<a id="sym-332203"></a>

## lpc2ref

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/rfc_main.c, строка 45 · prototype

```
void lpc2ref(const float * lpc,float * rfc,int order)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 89](symbols-0333.md#sym-332205)

<a id="sym-332204"></a>

## ref2lpc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/rfc_main.c, строка 46 · prototype

```
void ref2lpc(const float * rfc,float * lpc,int order)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 171](symbols-0333.md#sym-332170) · [строка 87](symbols-0333.md#sym-332205)

<a id="sym-332205"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/rfc_main.c, строка 48 · function

```
int main(int argc,char ** argv)
```

AST · строки 48–97

```
50 Объявляет — cst_track *t1, *t2;
51 Объявляет — cst_val *files;
52 Объявляет — cst_features *args;
53 Объявляет — int i;
54 Объявляет — int tolpc = 0;
55 Объявляет — const char *f1, *f2;
57 Записывает в args значение new_features()
58 Записывает в files значение cst_args(argv,argc, "usage: rfc OPTIONS INTRACK1 OUTTRACK2\n" "Convert between LPC and RFC\n" "-tolpc    from RFC to LPC\n" "-torfc    from LPC to RFC\n", args)
66 Записывает в f1 значение val_string(val_car(files))
67 Записывает в f2 значение val_string(val_car(val_cdr(files)))
68 Записывает в t1 значение new_track()
70 Если (cst_track_load_est(t1,f1) != CST_OK_FORMAT)
72   Вызывает fprintf(stderr, "rfc: can't read file or wrong format \"%s\"\n", f1)
75   Возвращает -1
77 Если (feat_present(args,"-tolpc"))
78   Записывает в tolpc значение 1
79 Если (feat_present(args,"-torfc"))
80   Записывает в tolpc значение 0
82 Записывает в t2 значение cst_track_copy(t1)
84 Цикл — for (i=0; i<t2->num_frames; i++)
86   Если (tolpc)
87     Вызывает ref2lpc(&(t1->frames[i][1]),&(t2->frames[i][1]),t2->num_channels-1)
88   Иначе
89     Вызывает lpc2ref(&(t1->frames[i][1]),&(t2->frames[i][1]),t2->num_channels-1)
94 Вызывает cst_track_save_est(t2,f2)
96 Возвращает 0
```

<a id="sym-332206"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/token_test_main.c, строка 43 · function

```
int main(int argc,char ** argv)
```

AST · строки 43–72

```
46 Объявляет — cst_tokenstream *fd;
47 Объявляет — const char *token;
49 Записывает в fd значение ts_open("data.one", cst_ts_default_whitespacesymbols, cst_ts_default_singlecharsymbols, cst_ts_default_prepunctuationsymbols, cst_ts_default_postpunctuationsymbols)
55 Цикл с условием — while (!ts_eof(fd))
57   Записывает в token значение ts_get(fd)
59   Вызывает printf("ws >%s<\n",fd->whitespace)
60   Вызывает printf("pp >%s<\n",fd->prepunctuation)
61   Вызывает printf("tk >%s<\n",token)
62   Вызывает printf("pp >%s<\n",fd->postpunctuation)
63   Вызывает printf("fp >%d<\n",fd->file_pos)
64   Вызывает printf("ln >%d<\n",fd->line_number)
65   Вызывает printf("\n")
69 Вызывает ts_close(fd)
71 Возвращает 0
```

<a id="sym-332207"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/tris1_main.c, строка 47 · function

```
int main(int argc,char ** argv)
```

AST с фрагментами · строки 47–135

```
49 Объявляет — cst_track *bt, *nd, *ot;
50 Объявляет — cst_val *files;
51 Объявляет — cst_features *args;
52 Объявляет — cst_ss ***sss;
53 Объявляет — int i, j, f;
54 Объявляет — const char *btf, *ndf, *otf;
56 Записывает в args значение new_features()
57 Записывает в files значение cst_args(argv,argc, "usage: tris1 -base_track BT -new_data ND -out_track OT\n" "Build a new param file from data\n" "-base_track <string> original params file\n" "-new_data <string> new data for params\n" "-out_track <string> new params output file\n", args)
66 Записывает в btf значение flite_get_param_string(args,"-base_track","bt.track")
67 Записывает в ndf значение flite_get_param_string(args,"-new_data","nd.track")
68 Записывает в otf значение flite_get_param_string(args,"-out_track","new.track")
70 Записывает в bt значение new_track()
71 Если (cst_track_load_est(bt,btf) != CST_OK_FORMAT)
73   Вызывает fprintf(stderr, "tris1: can't read file or wrong format \"%s\"\n", btf)
76   Возвращает -1
78 Записывает в nd значение new_track()
79 Если (cst_track_load_est(nd,ndf) != CST_OK_FORMAT)
81   Вызывает fprintf(stderr, "tris1: can't read file or wrong format \"%s\"\n", ndf)
84   Возвращает -1
86 Записывает в ot значение cst_track_copy(bt)
88 Записывает в sss значение cst_alloc(cst_ss **,ot->num_frames)
89 Цикл — for (i=0; i<ot->num_frames; i++)
91   Записывает в sss[i] значение cst_alloc(cst_ss *,nd->num_channels-1)
92   Цикл — for (j=0; j<nd->num_channels-1; j++)
93     Записывает в sss[i][j] значение new_ss()
96 Цикл — for (i=0; i<nd->num_frames; i++)
98   Записывает в f значение nd->frames[i][0]
100   Цикл — for (j=1; j<nd->num_channels; j++)
101     Вызывает ss_cummulate(sss[f][j-1],nd->frames[i][j])
104 Цикл — for (i=0; i<ot->num_frames; i++)
106   Если (sss[i][0]->num_samples > 5)
108     Вызывает printf("awb_debug: %d %d new data\n",i,(int)sss[i][0]->num_samples)
109     Цикл — for (j=0; j<nd->num_channels-1; j++)
111       Записывает в ot->frames[i][j*2] значение ss_mean(sss[i][j])
112       Записывает в ot->frames[i][(j*2)+1] значение ss_stddev(sss[i][j])
115   Иначе
115     Если (sss[i][0]->num_samples > 0)
117       Вызывает printf("awb_debug: %d %d new mean\n",i,(int)sss[i][0]->num_samples)
118       Цикл — for (j=0; j<nd->num_channels-1; j++)
120         Записывает в ot->frames[i][j*2] значение ss_mean(sss[i][j])
123     Иначе
124       Вызывает printf("awb_debug: %d %d no new data\n",i,(int)sss[i][0]->num_samples)
128 Вызывает cst_track_save_est_binary(ot,otf)
130 Вызывает delete_track(ot)
131 Вызывает delete_track(nd)
132 Вызывает delete_track(bt)
134 Возвращает 0
```

<a id="sym-332208"></a>

## cmu_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/utt_test_main.c, строка 48 · prototype

```
void cmu_lex_init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 341](symbols-0332.md#sym-331061) · [строка 78](symbols-0333.md#sym-332162) · [строка 60](symbols-0333.md#sym-332165) · [строка 60](symbols-0333.md#sym-332211)

<a id="sym-332209"></a>

## bbb_relation_load

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/utt_test_main.c, строка 50 · prototype

```
int bbb_relation_load(cst_relation * r,const char * filename)
```

[Разбор связанной реализации](symbols-0333.md#sym-332213)

<a id="sym-332210"></a>

## WordSylSeg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/utt_test_main.c, строка 51 · prototype

```
int WordSylSeg(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0333.md#sym-332212)

<a id="sym-332211"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/utt_test_main.c, строка 53 · function

```
int main(int argc,char ** argv)
```

AST · строки 53–85

```
55 Объявляет — cst_utterance *u;
56 Объявляет — cst_relation *r;
57 Объявляет — cst_item *item=0;
58 Объявляет — int i;
60 Вызывает cmu_lex_init()
62 Записывает в u значение new_utterance()
63 Записывает в r значение utt_relation_create(u,"Word")
65 Вызывает bbb_relation_load(r,"ttt.txt")
67 Вызывает WordSylSeg(u)
69 Цикл — for (i=0,item=item_next(relation_head(utt_relation(u,"Segment"))); item; item=item_next(item),i++)
72   Вызывает printf("Segment %s %s %s %s\n", ffeature_string(item,"name"), ffeature_string(item,"n.name"), ffeature_string(item,"p.name"), ffeature_string(item,"R:SylStructure.parent.name") /* ffeature_string(item,"R:SylStructure.parent.R:Word.n.name"), */ /* item_feat_float(item,"duration")); */ )
82 Вызывает delete_utterance(u)
84 Возвращает 0
```

<a id="sym-332212"></a>

## WordSylSeg

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/utt_test_main.c, строка 87 · function

```
int WordSylSeg(cst_utterance * u)
```

AST · строки 87–116

```
89 Объявляет — cst_item *word;
90 Объявляет — cst_relation *sylstructure,*seg;
91 Объявляет — cst_val *phones;
92 Объявляет — const cst_val *p;
93 Объявляет — cst_item *ssword,*segitem;
95 Записывает в sylstructure значение utt_relation_create(u,"SylStructure")
96 Записывает в seg значение utt_relation_create(u,"Segment")
98 Цикл — for (word=relation_head(utt_relation(u,"Word")); word; word=item_next(word))
101   Вызывает printf("word: %s\n",item_feat_string(word,"name"))
102   Записывает в ssword значение relation_append(sylstructure,word)
103   Записывает в phones значение lex_lookup((cst_lexicon *)&cmu_lex,item_feat_string(word,"name"),NULL,NULL)
104   Цикл — for (p=phones; p; p=val_cdr(p))
106     Записывает в segitem значение relation_append(seg,NULL)
107     Вызывает item_set(segitem,"name",val_car(p))
108     Вызывает printf("seg: %s\n",item_feat_string(segitem,"name"))
109     Вызывает item_add_daughter(ssword,segitem)
111   Вызывает delete_val_list(phones)
114 Возвращает TRUE
```

<a id="sym-332213"></a>

## bbb_relation_load

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/testsuite/utt_test_main.c, строка 118 · function

```
int bbb_relation_load(cst_relation * r,const char * filename)
```

AST · строки 118–149

```
120 Объявляет — const char *token;
121 Объявляет — cst_item *item;
122 Объявляет — cst_tokenstream *fd;
124 Записывает в fd значение ts_open(filename, cst_ts_default_whitespacesymbols, cst_ts_default_singlecharsymbols, cst_ts_default_prepunctuationsymbols, cst_ts_default_postpunctuationsymbols)
129 Если (fd == 0)
130   Возвращает 0
132 Цикл с условием — while (!ts_eof(fd))
134   Записывает в token значение ts_get(fd)
135   Если (cst_streq(token,""))
136     Переходит к следующей итерации — continue;
137   Записывает в item значение relation_append(r,NULL)
138   Вызывает item_set_string(item,"name",token)
139   Вызывает item_set_string(item,"whitespace",fd->whitespace)
140   Вызывает item_set_string(item,"prepunctuation",fd->prepunctuation)
141   Вызывает item_set_string(item,"punc",fd->postpunctuation)
142   Вызывает item_set_int(item,"file_pos",fd->file_pos)
143   Вызывает item_set_int(item,"line_number",fd->line_number)
146 Вызывает ts_close(fd)
148 Возвращает 1
```

<a id="sym-332214"></a>

## cmu_LANGNAME_tokentowords

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/LANGNAME_lang.c, строка 44 · function

```
cst_val * cmu_LANGNAME_tokentowords(cst_item * token,const char * name)
```

AST · строки 44–68

```
47 Объявляет — cst_val *r;
51 Если (item_feat_present(token,"phones"))
52   Возвращает cons_val(string_val(name),NULL)
54 Ветка препроцессора — #if 0
55   Если (item_feat_present(token,"nsw"))
56     Записывает в nsw значение item_feat_string(token,"nsw")
58   Записывает в utt значение item_utt(token)
59   Записывает в lex значение val_lexicon(feat_val(utt->features,"lexicon"))
62 Если (cst_strlen(name) > 0)
63   Записывает в r значение cons_val(string_val(name),0)
64 Иначе
65   Записывает в r значение NULL
67 Возвращает r
```

<a id="sym-332215"></a>

## cmu_LANGNAME_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/LANGNAME_lang.c, строка 70 · function

```
void cmu_LANGNAME_lang_init(cst_voice * v)
```

AST · строки 70–106

```
73 Вызывает feat_set_string(v->features,"language","cmu_LANGNAME_lang")
76 Вызывает feat_set(v->features,"utt_break",breakfunc_val(&default_utt_break))
79 Вызывает feat_set(v->features,"phoneset",phoneset_val(&cmu_LANGNAME_phoneset))
80 Вызывает feat_set_string(v->features,"silence",cmu_LANGNAME_phoneset.silence)
85 Вызывает feat_set_string(v->features,"text_whitespace", cst_ts_default_whitespacesymbols)
87 Вызывает feat_set_string(v->features,"text_postpunctuation", cst_ts_default_prepunctuationsymbols)
89 Вызывает feat_set_string(v->features,"text_prepunctuation", cst_ts_default_postpunctuationsymbols)
91 Вызывает feat_set_string(v->features,"text_singlecharsymbols", cst_ts_default_singlecharsymbols)
95 Вызывает feat_set(v->features,"tokentowords_func",itemfunc_val(&cmu_LANGNAME_tokentowords))
100 Вызывает feat_set_string(v->features,"no_intonation_accent_model","1")
103 Вызывает basic_ff_register(v->ffunctions)
105 Завершает вызов без значения
```

<a id="sym-332216"></a>

## cmu_LANGNAME_lang_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/LANGNAME_lang.h, строка 50 · prototype

```
void cmu_LANGNAME_lang_init(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-332217"></a>

## cmu_LANGNAME_lex_lts_function

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/LANGNAME_lex.c, строка 44 · function

```
cst_val * cmu_LANGNAME_lex_lts_function(const struct lexicon_struct * l,const char * word,const char * pos)
```

AST · строки 44–48

```
47 Возвращает NULL
```

<a id="sym-332218"></a>

## cmu_LANGNAME_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/LANGNAME_lex.c, строка 50 · function

```
cst_lexicon * cmu_LANGNAME_lex_init(void)
```

AST · строки 50–63

```
54 Объявляет — cst_lexicon *l;
56 Записывает в l значение cst_alloc(cst_lexicon,1)
57 Записывает в l->name значение "cmu_LANGNAME_lex"
59 Записывает в l->lts_function значение cmu_LANGNAME_lex_lts_function
61 Возвращает l
```

<a id="sym-332219"></a>

## cmu_LANGNAME_lex_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/LANGNAME_lex.h, строка 44 · prototype

```
cst_lexicon * cmu_LANGNAME_lex_init(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-332220"></a>

## register___VOICENAME__

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_cg.c, строка 55 · function

```
cst_voice * register___VOICENAME__(const char * voxdir)
```

AST · строки 55–101

```
57 Объявляет — cst_voice *vox;
58 Объявляет — cst_lexicon *lex;
60 Если (__VOICENAME___cg)
61   Возвращает __VOICENAME___cg
63 Записывает в vox значение new_voice()
64 Записывает в vox->name значение "__NICKNAME__"
67 Вызывает __FLITELANG___init(vox)
70 Вызывает flite_feat_set_string(vox->features,"name","__VOICENAME__")
73 Операция — #include "__VOICENAME___voice_feats.c"
76 Записывает в lex значение __FLITELEX___init()
77 Вызывает flite_feat_set(vox->features,"lexicon",lexicon_val(lex))
78 Вызывает flite_feat_set(vox->features,"postlex_func",uttfunc_val(lex->postlex))
80 Ветка препроцессора — #ifdef CG_GRAPHEME
82   Если (feat_present(vox->features,"grapheme"))
84     Вызывает flite_feat_set(vox->features,"phoneset",phoneset_val(&__VOICENAME___phoneset))
90 Вызывает flite_feat_set_string(vox->features,"no_segment_duration_model","1")
91 Вызывает flite_feat_set_string(vox->features,"no_f0_target_model","1")
94 Вызывает flite_feat_set(vox->features,"wave_synth_func",uttfunc_val(&cg_synth))
95 Вызывает flite_feat_set(vox->features,"cg_db",cg_db_val(&__VOICENAME___cg_db))
96 Вызывает flite_feat_set_int(vox->features,"sample_rate",__VOICENAME___cg_db.sample_rate)
98 Записывает в __VOICENAME___cg значение vox
100 Возвращает __VOICENAME___cg
```

<a id="sym-332221"></a>

## unregister___VOICENAME__

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_cg.c, строка 103 · function

```
void unregister___VOICENAME__(cst_voice * vox)
```

AST · строки 103–109

```
105 Если (vox != __VOICENAME___cg)
106   Завершает вызов без значения
107 Вызывает delete_voice(vox)
108 Записывает в __VOICENAME___cg значение NULL
```

<a id="sym-332222"></a>

## __VOICENAME___unit_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_clunits.c, строка 47 · prototype

```
char * __VOICENAME___unit_name(cst_item * s)
```

[Разбор связанной реализации](symbols-0333.md#sym-332226)

<a id="sym-332223"></a>

## register___VOICENAME__

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_clunits.c, строка 55 · function

```
cst_voice * register___VOICENAME__(const char * voxdir)
```

AST · строки 55–100

```
57 Объявляет — cst_voice *v;
58 Объявляет — cst_lexicon *lex;
60 Если (__VOICENAME___clunits)
61   Возвращает __VOICENAME___clunits
63 Записывает в v значение new_voice()
64 Записывает в v->name значение "__NICKNAME__"
67 Вызывает __FLITELANG___init(v)
70 Вызывает flite_feat_set_string(v->features,"name","__VOICENAME__")
73 Вызывает flite_feat_set(v->features,"dur_cart",cart_val(&__VOICENAME___dur_cart))
74 Вызывает flite_feat_set(v->features,"dur_stats",dur_stats_val((dur_stats *)__VOICENAME___dur_stats))
77 Записывает в lex значение __FLITELEX___init()
78 Вызывает flite_feat_set(v->features,"lexicon",lexicon_val(lex))
79 Вызывает flite_feat_set(v->features,"postlex_func",uttfunc_val(lex->postlex))
82 Вызывает flite_feat_set(v->features,"wave_synth_func",uttfunc_val(&clunits_synth))
83 Вызывает flite_feat_set(v->features,"clunit_db",clunit_db_val(&__VOICENAME___db))
84 Вызывает flite_feat_set_int(v->features,"sample_rate",__VOICENAME___db.sts->sample_rate)
85 Вызывает flite_feat_set_string(v->features,"join_type","simple_join")
86 Вызывает flite_feat_set_string(v->features,"resynth_type","fixed")
88 Если ((voxdir != NULL) && (__VOICENAME___db.sts->sts == NULL) && (__VOICENAME___db.sts->sts_paged == NULL) && (__VOICENAME___db.sts->frames == NULL))
92   Вызывает flite_mmap_clunit_voxdata(voxdir,v)
95 Записывает в __VOICENAME___db.unit_name_func значение __VOICENAME___unit_name
97 Записывает в __VOICENAME___clunits значение v
99 Возвращает __VOICENAME___clunits
```

<a id="sym-332224"></a>

## unregister___VOICENAME__

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_clunits.c, строка 102 · function

```
void unregister___VOICENAME__(cst_voice * vox)
```

AST · строки 102–108

```
104 Если (vox != __VOICENAME___clunits)
105   Завершает вызов без значения
106 Вызывает delete_voice(vox)
107 Записывает в __VOICENAME___clunits значение NULL
```

<a id="sym-332225"></a>

## __VOICENAME___nextvoicing

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_clunits.c, строка 110 · function

```
const char * __VOICENAME___nextvoicing(cst_item * s)
```

AST · строки 110–118

```
112 Если (cst_streq("+",flite_ffeature_string(s,"n.ph_vc")))
113   Возвращает "V"
114 Иначе
114   Если (cst_streq("+",flite_ffeature_string(s,"n.ph_cvox")))
115     Возвращает "CVox"
116   Иначе
117     Возвращает "UV"
```

<a id="sym-332226"></a>

## __VOICENAME___unit_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_clunits.c, строка 120 · function

```
char * __VOICENAME___unit_name(cst_item * s)
```

AST с фрагментами · строки 120–146

```
122 Объявляет — const char *name;
124 Объявляет — char cname[30];
126 Записывает в name значение flite_ffeature_string(s,"name")
128 Ветка препроцессора — #if 1
129   Если (1 == 1)
130     Возвращает cst_strdup(name)
131   Фрагмент с неоднозначным синтаксисом — else
133 Если (cst_streq("+",flite_ffeature_string(s,"ph_vc")))
135   Вызывает cst_sprintf(cname,"%s_%s_%s",name, flite_ffeature_string(s,"R:SylStructure.parent.stress"), __VOICENAME___nextvoicing(s))
139 Иначе
141   Вызывает cst_sprintf(cname,"%s_%s",name, __VOICENAME___nextvoicing(s))
145 Возвращает cst_strdup(cname)
```

<a id="sym-332227"></a>

## register___VOICENAME__

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_diphone.c, строка 51 · function

```
cst_voice * register___VOICENAME__(const char * voxdir)
```

AST · строки 51–88

```
53 Объявляет — cst_voice *v;
54 Объявляет — cst_lexicon *lex;
56 Если (__VOICENAME___diphone)
57   Возвращает __VOICENAME___diphone
59 Записывает в v значение new_voice()
60 Записывает в v->name значение "__NICKNAME__"
63 Вызывает usenglish_init(v)
65 Вызывает feat_set_string(v->features,"name","__VOICENAME__")
67 Вызывает feat_set_float(v->features,"int_f0_target_mean",110.0)
68 Вызывает feat_set_float(v->features,"int_f0_target_stddev",15.0)
70 Вызывает feat_set_float(v->features,"duration_stretch",1.0)
73 Записывает в lex значение cmu_lex_init()
74 Вызывает feat_set(v->features,"lexicon",lexicon_val(lex))
75 Вызывает feat_set(v->features,"postlex_func",uttfunc_val(lex->postlex))
78 Вызывает feat_set(v->features,"wave_synth_func",uttfunc_val(&diphone_synth))
79 Вызывает feat_set(v->features,"diphone_db",diphone_db_val(&__VOICENAME___db))
80 Вызывает feat_set_int(v->features,"sample_rate",__VOICENAME___db.sts->sample_rate)
82 Вызывает feat_set_string(v->features,"join_type","modified_lpc")
83 Вызывает feat_set_string(v->features,"resynth_type","fixed")
85 Записывает в __VOICENAME___diphone значение v
87 Возвращает __VOICENAME___diphone
```

<a id="sym-332228"></a>

## unregister___VOICENAME__

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_diphone.c, строка 90 · function

```
void unregister___VOICENAME__(cst_voice * vox)
```

AST · строки 90–96

```
92 Если (vox != __VOICENAME___diphone)
93   Завершает вызов без значения
94 Вызывает delete_voice(vox)
95 Записывает в __VOICENAME___diphone значение NULL
```

<a id="sym-332229"></a>

## __VOICENAME___unit_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_ldom.c, строка 47 · prototype

```
char * __VOICENAME___unit_name(cst_item * s)
```

[Разбор связанной реализации](symbols-0333.md#sym-332232)

<a id="sym-332230"></a>

## register___VOICENAME__

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_ldom.c, строка 52 · function

```
cst_voice * register___VOICENAME__(const char * voxdir)
```

AST · строки 52–81

```
54 Объявляет — cst_voice *v = new_voice();
56 Записывает в v->name значение "__NICKNAME__"
59 Вызывает usenglish_init(v)
62 Вызывает feat_set_string(v->features,"name","__VOICENAME__")
65 Вызывает cmu_lex_init()
66 Вызывает feat_set(v->features,"lexicon",lexicon_val(&cmu_lex))
69 Вызывает feat_set(v->features,"wave_synth_func",uttfunc_val(&clunits_synth))
70 Вызывает feat_set(v->features,"clunit_db",clunit_db_val(&__VOICENAME___db))
71 Вызывает feat_set_int(v->features,"sample_rate",__VOICENAME___db.sts->sample_rate)
72 Вызывает feat_set_string(v->features,"join_type","simple_join")
73 Вызывает feat_set_string(v->features,"resynth_type","fixed")
76 Записывает в __VOICENAME___db.unit_name_func значение __VOICENAME___unit_name
78 Записывает в __VOICENAME___clunits значение v
80 Возвращает __VOICENAME___clunits
```

<a id="sym-332231"></a>

## unregister___VOICENAME__

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_ldom.c, строка 83 · function

```
void unregister___VOICENAME__(cst_voice * vox)
```

AST · строки 83–89

```
85 Если (vox != __VOICENAME___clunits)
86   Завершает вызов без значения
87 Вызывает delete_voice(vox)
88 Записывает в __VOICENAME___clunits значение NULL
```

<a id="sym-332232"></a>

## __VOICENAME___unit_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/VOICE_ldom.c, строка 91 · function

```
char * __VOICENAME___unit_name(cst_item * s)
```

Возвращает результат clunits_ldom_phone_word с аргументами s. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–94

```
93 Возвращает clunits_ldom_phone_word(s)
```

<a id="sym-332233"></a>

## inv_lpc_filterd

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/find_sts_main.c, строка 57 · function

```
void inv_lpc_filterd(short * sig,float * a,int order,double * res,int size)
```

AST · строки 57–70

```
60 Объявляет — int i, j;
61 Объявляет — double r;
63 Цикл — for (i = 0; i < size; i++)
65   Записывает в r значение sig[i]
66   Цикл — for (j = 1; j < order; j++)
67     Обновляет r операцией -= с a[j] * (double)sig[i - j]
68   Записывает в res[i] значение r
```

<a id="sym-332234"></a>

## voiced_frame

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/find_sts_main.c, строка 72 · function

```
int voiced_frame(cst_track * lpc,int i,cst_track * vuv)
```

AST · строки 72–92

```
74 Объявляет — int p;
76 Записывает в p значение lpc->times[i]/(vuv->times[1]-vuv->times[0])
78 Если (p < 2)
79   Возвращает 0
80 Иначе
80   Если (p+2 >= vuv->num_frames)
81     Возвращает 0
82   Иначе
82     Если (vuv->frames[p][0] == 1)
83       Возвращает 1
84     Иначе
84       Если ((vuv->frames[p-2][0] == 0) && (vuv->frames[p-1][0] == 0) && (vuv->frames[p+1][0] == 0) && (vuv->frames[p+2][0] == 0) )
89         Возвращает 0
90       Иначе
91         Возвращает 1
```

<a id="sym-332235"></a>

## find_sts

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/find_sts_main.c, строка 94 · function

```
cst_sts * find_sts(cst_wave * sig,cst_track * lpc)
```

AST с фрагментами · строки 94–221

```
96 Объявляет — cst_sts *sts;
97 Объявляет — int i,j;
98 Объявляет — double *resd;
99 Объявляет — int size,start,end;
100 Объявляет — short *sigplus;
101 Объявляет — unsigned char *ulaw_res, *power;
102 Объявляет — int ipower;
103 Объявляет — float sump;
104 Объявляет — int packed_size;
105 Ветка препроцессора — #if 0
106   Объявляет — unsigned char *residual_unpacked;
107   Объявляет — int frame_size;
110 Записывает в sts значение cst_alloc(cst_sts,lpc->num_frames)
111 Записывает в sigplus значение cst_alloc(short,sig->num_samples+lpc->num_channels)
112 Вызывает memset(sigplus,0,sizeof(short)*lpc->num_channels)
113 Вызывает memmove(&sigplus[lpc->num_channels], sig->samples, sizeof(short)*sig->num_samples)
118 Записывает в start значение (int)((float)sig->sample_rate * lpc->times[0]/2)
119 Цикл — for (i=0; i<lpc->num_frames; i++)
121   Если (i+1 == lpc->num_frames)
122     Записывает в end значение (int)((float)sig->sample_rate * lpc->times[i])
123   Иначе
124     Записывает в end значение (int)((float)sig->sample_rate * (lpc->times[i]+lpc->times[i+1]))/2
126   Записывает в size значение end - start
127   Если (size == 0)
128     Вызывает printf("frame size at %f is 0\n",lpc->times[i])
129   Записывает в resd значение cst_alloc(double,size)
131   Вызывает inv_lpc_filterd(&sigplus[start+lpc->num_channels], lpc->frames[i],lpc->num_channels, resd, size)
135   Записывает в sts[i].size значение size
136   Записывает в sts[i].frame значение cst_alloc(unsigned short,lpc->num_channels-1)
137   Цикл — for (j=1; j < lpc->num_channels; j++)
138     Записывает в sts[i].frame[j-1] значение (unsigned short) (((lpc->frames[i][j]-lpc_min)/lpc_range)*65535)
140   Если (cst_streq(residual_codec,"ulaw"))
142     Записывает в sts[i].residual значение cst_alloc(unsigned char,size)
143     Цикл — for (j=0; j < size; j++)
144       Записывает в sts[i].residual[j] значение cst_short_to_ulaw((short)resd[j])
146   Иначе
146     Если (cst_streq(residual_codec,"g721"))
148       Записывает в ulaw_res значение cst_alloc(unsigned char,size+CST_G721_LEADIN)
149       Цикл — for (j=0; j < size+CST_G721_LEADIN; j++)
150         Записывает в ulaw_res[j] значение cst_short_to_ulaw((short)resd[j-CST_G721_LEADIN])
151       Записывает в sts[i].residual значение cst_g721_encode(&packed_size,size+CST_G721_LEADIN,ulaw_res)
152       Вызывает cst_free(ulaw_res)
154     Иначе
154       Если (cst_streq(residual_codec,"g721vuv"))
156         Записывает в sump значение 0.0
157         Цикл — for (j=0; j < size; j++)
158           Обновляет sump операцией += с resd[j]*resd[j]
159         Записывает в ipower значение (int)sqrt(sump/size)
160         Если (voiced_frame(lpc,i,vuv) || (ipower > 250))
162           Записывает в ulaw_res значение cst_alloc(unsigned char,size+CST_G721_LEADIN)
163           Цикл — for (j=0; j < size+CST_G721_LEADIN; j++)
164             Записывает в ulaw_res[j] значение cst_short_to_ulaw((short)resd[j-CST_G721_LEADIN])
165           Записывает в sts[i].residual значение cst_g721_encode(&packed_size,size+CST_G721_LEADIN,ulaw_res)
166           Вызывает cst_free(ulaw_res)
168         Иначе
170           Записывает в power значение cst_alloc(unsigned char,6)
171           Записывает в power[0] значение 0
172           Записывает в power[1] значение (unsigned char)ipower%256
173           Записывает в ipower значение ipower >> 8
174           Записывает в power[2] значение (unsigned char)ipower%256
175           Записывает в ipower значение ipower >> 8
176           Записывает в power[3] значение (unsigned char)ipower%256
177           Записывает в ipower значение ipower >> 8
178           Записывает в power[4] значение (unsigned char)ipower%256
179           Записывает в sts[i].residual значение power
182       Иначе
182         Если (cst_streq(residual_codec,"vuv"))
184           Записывает в sump значение 0.0
185           Цикл — for (j=0; j < size; j++)
186             Обновляет sump операцией += с resd[j]*resd[j]
187           Записывает в ipower значение (int)sqrt(sump/size)
188           Если (voiced_frame(lpc,i,vuv) || ipower > 250)
190             Записывает в sts[i].residual значение cst_alloc(unsigned char,size)
191             Цикл — for (j=0; j < size; j++)
192               Записывает в sts[i].residual[j] значение cst_short_to_ulaw((short)resd[j])
194           Иначе
196             Записывает в sump значение 0.0
197             Цикл — for (j=0; j < size; j++)
198               Обновляет sump операцией += с resd[j]*resd[j]
199             Записывает в power значение cst_alloc(unsigned char,6)
200             Записывает в power[0] значение 0
201             Записывает в power[1] значение (unsigned char)ipower%256
202             Записывает в ipower значение ipower >> 8
203             Записывает в power[2] значение (unsigned char)ipower%256
204             Записывает в ipower значение ipower >> 8
205             Записывает в power[3] значение (unsigned char)ipower%256
206             Записывает в ipower значение ipower >> 8
207             Записывает в power[4] значение (unsigned char)ipower%256
208             Записывает в sts[i].residual значение power
211         Иначе
213           Вызывает fprintf(stderr,"unknown codec \'%s\"\n",residual_codec)
214           Вызывает exit(-1)
216   Записывает в start значение end
219 Вызывает cst_free(sigplus)
220 Возвращает sts
```

<a id="sym-332236"></a>

## plus_or_minus_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/find_sts_main.c, строка 223 · function

```
double plus_or_minus_one()
```

AST · строки 223–231

```
227 Если (rand() > RAND_MAX/2.0)
228   Возвращает 1.0
229 Иначе
230   Возвращает -1.0
```

<a id="sym-332237"></a>

## rand_zero_to_one

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/find_sts_main.c, строка 233 · function

```
double rand_zero_to_one()
```

AST · строки 233–237

```
236 Возвращает rand()/(float)RAND_MAX
```

<a id="sym-332238"></a>

## reconstruct_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/find_sts_main.c, строка 239 · function

```
cst_wave * reconstruct_wave(cst_wave * sig,cst_sts * sts,cst_track * lpc)
```

AST · строки 239–353

```
241 Объявляет — cst_lpcres *lpcres;
242 Объявляет — int i,j,r;
243 Объявляет — int start;
244 Объявляет — int num_samples;
245 Объявляет — unsigned char *residual_unpacked;
246 Объявляет — int frame_size;
247 Объявляет — int p;
248 Объявляет — float m, q;
250 Объявляет — FILE *ofd;
250 Объявляет — int s;
252 Цикл — for (num_samples = 0, i=0; i < lpc->num_frames; i++)
253   Обновляет num_samples операцией += с sts[i].size
255 Записывает в lpcres значение new_lpcres()
256 Вызывает lpcres_resize_frames(lpcres,lpc->num_frames)
257 Записывает в lpcres->num_channels значение lpc->num_channels-1
258 Записывает в start значение (int)((float)sig->sample_rate * lpc->times[0]/2)
259 Обновляет num_samples операцией += с start
260 Цикл — for (i=0; i<lpc->num_frames; i++)
262   Записывает в lpcres->frames[i] значение sts[i].frame
263   Записывает в lpcres->sizes[i] значение sts[i].size
265 Вызывает lpcres_resize_samples(lpcres,num_samples)
266 Записывает в lpcres->lpc_min значение lpc_min
267 Записывает в lpcres->lpc_range значение lpc_range
268 Записывает в lpcres->sample_rate значение sig->sample_rate
269 Цикл — for (r=start,i=0; i<lpc->num_frames; i++)
271   Если (cst_streq(residual_codec,"g721"))
273     Записывает в residual_unpacked значение cst_g721_decode(&frame_size, (sts[i].size+CST_G721_LEADIN+1)/2, sts[i].residual)
275     Цикл — for (j=0; j<sts[i].size; j++,r++)
276       Записывает в lpcres->residual[r] значение residual_unpacked[j+CST_G721_LEADIN]
277     Вызывает cst_free(residual_unpacked)
279   Иначе
279     Если (cst_streq(residual_codec,"g721vuv"))
281       Если (sts[i].residual[0] == 0)
283         Записывает в p значение sts[i].residual[4]
283         Записывает в p значение p << 8
284         Обновляет p операцией += с sts[i].residual[3]
284         Записывает в p значение p << 8
285         Обновляет p операцией += с sts[i].residual[2]
285         Записывает в p значение p << 8
286         Обновляет p операцией += с sts[i].residual[1]
287         Записывает в m значение ((float)p)
288         Цикл — for (j=0; j<sts[i].size; j++,r++)
290           Записывает в q значение m*2*rand_zero_to_one()*plus_or_minus_one()
291           Записывает в lpcres->residual[r] значение cst_short_to_ulaw((short)q)
294       Иначе
296         Записывает в residual_unpacked значение cst_g721_decode(&frame_size, (sts[i].size+CST_G721_LEADIN+1)/2, sts[i].residual)
298         Цикл — for (j=0; j<sts[i].size; j++,r++)
299           Записывает в lpcres->residual[r] значение residual_unpacked[j+CST_G721_LEADIN]
300         Вызывает cst_free(residual_unpacked)
303     Иначе
303       Если (cst_streq(residual_codec,"vuv"))
305         Если (sts[i].residual[0] == 0)
307           Записывает в p значение sts[i].residual[4]
307           Записывает в p значение p << 8
308           Обновляет p операцией += с sts[i].residual[3]
308           Записывает в p значение p << 8
309           Обновляет p операцией += с sts[i].residual[2]
309           Записывает в p значение p << 8
310           Обновляет p операцией += с sts[i].residual[1]
311           Записывает в m значение ((float)p)
312           Цикл — for (j=0; j<sts[i].size; j++,r++)
314             Записывает в q значение m*2*rand_zero_to_one()*plus_or_minus_one()
315             Записывает в lpcres->residual[r] значение cst_short_to_ulaw((short)q)
318         Иначе
320           Цикл — for (j=0; j<sts[i].size; j++,r++)
321             Записывает в lpcres->residual[r] значение sts[i].residual[j]
324       Иначе
326         Цикл — for (j=0; j<sts[i].size; j++,r++)
327           Записывает в lpcres->residual[r] значение sts[i].residual[j]
331 Ветка препроцессора — #if 1
333   Записывает в ofd значение fopen("lpc_resid.lpc","w")
334   Цикл — for (s=0,i=0; i<lpcres->num_frames; i++)
336     Вызывает fprintf(ofd,"%d %d %d\n",i,0,lpcres->sizes[i])
337     Цикл — for (j=0; j < lpcres->num_channels; j++)
338       Вызывает fprintf(ofd,"%d ",lpcres->frames[i][j])
339     Вызывает fprintf(ofd,"\n")
340     Вызывает fprintf(ofd,"%d ",32000)
340     Операция — s++
341     Цикл — for (j=1; j < lpcres->sizes[i]; j++,s++)
342       Вызывает fprintf(ofd,"%d ",cst_ulaw_to_short(lpcres->residual[s]))
343     Вызывает fprintf(ofd,"\n")
345   Вызывает fclose(ofd)
346   Записывает в ofd значение fopen("lpc_resid.res","w")
347   Цикл — for (i=0; i < r; i++)
348     Вызывает fprintf(ofd,"%d\n",cst_ulaw_to_short(lpcres->residual[i]))
349   Вызывает fclose(ofd)
352 Возвращает lpc_resynth_fixedpoint(lpcres)
```

<a id="sym-332239"></a>

## compare_waves

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/find_sts_main.c, строка 355 · function

```
void compare_waves(cst_wave * a,cst_wave * b)
```

AST · строки 355–374

```
357 Объявляет — int i;
358 Объявляет — double r;
360 Если (a->num_samples != b->num_samples)
362   Если (a->num_samples > b->num_samples)
364     Вызывает compare_waves(b,a)
365     Завершает вызов без значения
369 Цикл — for (r=0.0,i=0; i<a->num_samples; i++)
370   Обновляет r операцией += с ((float)a->samples[i]-(float)b->samples[i]) * ((float)a->samples[i]-(float)b->samples[i])
372 Обновляет r операцией /= с a->num_samples
373 Вызывает printf("a/b diff %f\n",sqrt(r))
```

<a id="sym-332240"></a>

## save_sts

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/find_sts_main.c, строка 376 · function

```
void save_sts(cst_sts * sts,cst_track * lpc,cst_wave * sig,const char * fn)
```

AST · строки 376–428

```
378 Объявляет — FILE *fd;
379 Объявляет — int i,j;
381 Если ((fd=fopen(fn,"w"))== NULL)
383   Вызывает fprintf(stderr,"can't open for writing file: %s\n", fn)
384   Вызывает exit(-1)
387 Вызывает fprintf(fd,"( %d %d %d %f %f)\n", lpc->num_frames, lpc->num_channels-1, sig->sample_rate, lpc_min, lpc_range)
390 Цикл — for (i=0; i<lpc->num_frames; i++)
392   Вызывает fprintf(fd,"( %f (",lpc->times[i])
393   Цикл — for (j=1; j < lpc->num_channels; j++)
394     Вызывает fprintf(fd," %d",sts[i].frame[j-1])
395   Вызывает fprintf(fd," ) %d ( ", sts[i].size)
396   Если (cst_streq(residual_codec,"ulaw"))
398     Цикл — for (j=0; j < sts[i].size; j++)
399       Вызывает fprintf(fd," %d",sts[i].residual[j])
401   Иначе
401     Если (cst_streq(residual_codec,"g721"))
403       Цикл — for (j=0; j < (sts[i].size+CST_G721_LEADIN+1)/2; j++)
404         Вызывает fprintf(fd," %d",sts[i].residual[j])
406     Иначе
406       Если (cst_streq(residual_codec,"g721vuv"))
408         Если (sts[i].residual[0] == 0)
409           Цикл — for (j=0; j < 5; j++)
410             Вызывает fprintf(fd," %d",sts[i].residual[j])
411         Иначе
412           Цикл — for (j=0; j < (sts[i].size+CST_G721_LEADIN+1)/2; j++)
413             Вызывает fprintf(fd," %d",sts[i].residual[j])
415       Иначе
415         Если (cst_streq(residual_codec,"vuv"))
417           Если (sts[i].residual[0] == 0)
418             Цикл — for (j=0; j < 5; j++)
419               Вызывает fprintf(fd," %d",sts[i].residual[j])
420           Иначе
421             Цикл — for (j=0; j < sts[i].size; j++)
422               Вызывает fprintf(fd," %d",sts[i].residual[j])
424   Вызывает fprintf(fd," ))\n")
427 Вызывает fclose(fd)
```

<a id="sym-332241"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/find_sts_main.c, строка 430 · function

```
int main(int argc,char ** argv)
```

AST · строки 430–484

```
432 Объявляет — cst_track *lpc;
433 Объявляет — cst_wave *sig, *sig2;
434 Объявляет — cst_sts *sts;
435 Объявляет — cst_features *args;
437 Записывает в args значение new_features()
438 Вызывает cst_args(argv,argc, "usage: find_sts OPTIONS\n" "Find sts from lpc and waveform\n" "-codec <string>    ulaw (default), g721, g721vuv, vuv\n" "-vuv <string>      v/uv track (for some codecs)\n" "-lpcmin <float>    minimum LPC value\n" "-lpcrange <float>  range of LPC values\n" "-lpc <string>      LPC track file\n" "-wave <string>     WAVE file\n" "-o <string>        STS output file\n", args)
450 Записывает в lpc_min значение get_param_float(args,"-lpcmin",-10.0)
451 Записывает в lpc_range значение get_param_float(args,"-lpcrange",20.0)
452 Записывает в residual_codec значение get_param_string(args,"-codec","ulaw")
454 Если (feat_present(args,"-vuv"))
457   Записывает в vuv значение new_track()
458   Вызывает cst_track_load_est(vuv,get_param_string(args,"-vuv","file.vuv"))
461 Записывает в lpc значение new_track()
462 Вызывает cst_track_load_est(lpc,get_param_string(args,"-lpc","file.lpc"))
463 Записывает в sig значение new_wave()
464 Если (cst_wave_load_riff(sig,get_param_string(args,"-wave","file.wav")) == CST_WRONG_FORMAT)
467   Вызывает fprintf(stderr, "cannot load waveform, format unrecognized, from \"%s\"\n", get_param_string(args,"-wave","file.wav"))
470   Вызывает exit(-1)
473 Записывает в sts значение find_sts(sig,lpc)
476 Записывает в sig2 значение reconstruct_wave(sig,sts,lpc)
478 Вызывает compare_waves(sig,sig2)
479 Вызывает cst_wave_save_riff(sig2,"sig2.wav")
481 Вызывает save_sts(sts,lpc,sig,get_param_string(args,"-o","file.sts"))
483 Возвращает 0
```

<a id="sym-332242"></a>

## flite_strcmp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/flite_sort_main.c, строка 46 · function

```
int flite_strcmp(const void * a,const void * b)
```

AST · строки 46–54

```
48 Объявляет — const cst_val **v1;
49 Объявляет — const cst_val **v2;
51 Записывает в v1 значение (const cst_val **)a
52 Записывает в v2 значение (const cst_val **)b
53 Возвращает strcmp(val_string(val_car(*v1)),val_string(val_car(*v2)))
```

<a id="sym-332243"></a>

## main

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/tools/flite_sort_main.c, строка 56 · function

```
int main(int argc,char ** argv)
```

AST с фрагментами · строки 56–102

```
58 Объявляет — cst_tokenstream *ts;
59 Объявляет — cst_val *f,*g;
60 Объявляет — const cst_val *ff;
61 Объявляет — const char *token;
62 Объявляет — int s,i;
63 Объявляет — const cst_val **ll;
65 Записывает в ts значение ts_open("-",NULL,"()","","")
67 Записывает в f значение NULL
68 Записывает в s значение 0
69 Цикл с условием — while (!ts_eof(ts))
71   Записывает в g значение NULL
72   Цикл — for(token = ts_get(ts); !cst_streq(token,")"); token = ts_get(ts))
76     Записывает в g значение cons_val(string_val(token),g)
77     Если (ts_eof(ts))
78       Выходит из ближайшего цикла или switch — break;
80   Если (!ts_eof(ts))
82     Записывает в g значение cons_val(string_val(")"),g)
83     Записывает в f значение cons_val(val_reverse(g),f)
84     Операция — s++
88 Записывает в ll значение cst_alloc(const cst_val *,s)
89 Цикл — for (i=0,ff=f; ff; ff=val_cdr(ff),i+=1)
90   Записывает в ll[i] значение val_car(ff)
92 Вызывает qsort(ll,s,sizeof(cst_val *),flite_strcmp)
94 Цикл — for (i=0; i < s; i++)
96   Цикл — for (ff=ll[i]; ff; ff=val_cdr(ff))
97     Вызывает printf("%s ",val_string(val_car(ff)))
98   Вызывает printf("\n")
101 Возвращает 0
```

<a id="sym-332244"></a>

## flowm_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 71 · prototype

```
void flowm_init()
```

[Разбор связанной реализации](symbols-0333.md#sym-332284)

Комментарий исходника

```
The interface to the Flite TTS system
```

<a id="sym-332245"></a>

## flowm_terminate

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 72 · prototype

```
void flowm_terminate()
```

[Разбор связанной реализации](symbols-0333.md#sym-332285)

<a id="sym-332246"></a>

## flowm_say_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 73 · prototype

```
int flowm_say_text(TCHAR * text)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 298](symbols-0333.md#sym-332307)

<a id="sym-332247"></a>

## flowm_say_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 74 · prototype

```
int flowm_say_file(TCHAR * filename)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 388](symbols-0333.md#sym-332309)

<a id="sym-332248"></a>

## flowm_save_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 75 · prototype

```
int flowm_save_wave(TCHAR * filename)
```

[Разбор связанной реализации](symbols-0333.md#sym-332286)

<a id="sym-332249"></a>

## flowm_find_file_percentage

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 77 · prototype

```
float flowm_find_file_percentage()
```

[Разбор связанной реализации](symbols-0333.md#sym-332282)

<a id="sym-332250"></a>

## flowm_voice_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 78 · prototype

```
TCHAR * flowm_voice_name(int i)
```

[Разбор связанной реализации](symbols-0333.md#sym-332283)

<a id="sym-332251"></a>

## InitApp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 80 · prototype

```
int InitApp(HINSTANCE h)
```

[Разбор связанной реализации](symbols-0333.md#sym-332314)

<a id="sym-332252"></a>

## InitInstance

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 81 · prototype

```
HWND InitInstance(HINSTANCE h,LPWSTR p,int i)
```

[Разбор связанной реализации](symbols-0333.md#sym-332315)

<a id="sym-332253"></a>

## SystemIdleTimerReset

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 91 · prototype

```
void WINAPI SystemIdleTimerReset(void)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 329](symbols-0333.md#sym-332290)

<a id="sym-332254"></a>

## MainWndProc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 93 · prototype

```
LRESULT CALLBACK MainWndProc(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332294)

<a id="sym-332255"></a>

## DoCreateMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 95 · prototype

```
LRESULT DoCreateMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332295)

<a id="sym-332256"></a>

## DoNotifyMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 96 · prototype

```
LRESULT DoNotifyMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332298)

<a id="sym-332257"></a>

## DoPaintMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 97 · prototype

```
LRESULT DoPaintMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

Реализация для этой записи пока не установлена.

<a id="sym-332258"></a>

## DoSizeMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 98 · prototype

```
LRESULT DoSizeMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332296)

<a id="sym-332259"></a>

## DoCommandMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 99 · prototype

```
LRESULT DoCommandMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332297)

<a id="sym-332260"></a>

## DoSettingChangeMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 100 · prototype

```
LRESULT DoSettingChangeMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332299)

<a id="sym-332261"></a>

## DoHibernateMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 101 · prototype

```
LRESULT DoHibernateMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332300)

<a id="sym-332262"></a>

## DoActivateMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 102 · prototype

```
LRESULT DoActivateMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332301)

<a id="sym-332263"></a>

## DoDestroyMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 103 · prototype

```
LRESULT DoDestroyMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332302)

<a id="sym-332264"></a>

## DoMainCommandExit

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 105 · prototype

```
LPARAM DoMainCommandExit(HWND hwnd,WORD idItem,HWND hwndCtl,WORD wNotifyCode)
```

[Разбор связанной реализации](symbols-0333.md#sym-332303)

<a id="sym-332265"></a>

## DoMainCommandAbout

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 106 · prototype

```
LPARAM DoMainCommandAbout(HWND hwnd,WORD idItem,HWND hwndCtl,WORD wNotifyCode)
```

[Разбор связанной реализации](symbols-0333.md#sym-332304)

<a id="sym-332266"></a>

## DoMainCommandPlay

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 108 · prototype

```
LPARAM DoMainCommandPlay(HWND hwnd,WORD idItem,HWND hwndCtl,WORD wNotifyCode)
```

[Разбор связанной реализации](symbols-0333.md#sym-332306)

<a id="sym-332267"></a>

## DoMainCommandFile

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 109 · prototype

```
LPARAM DoMainCommandFile(HWND hwnd,WORD idItem,HWND hwndCtl,WORD wNotifyCode)
```

[Разбор связанной реализации](symbols-0333.md#sym-332308)

<a id="sym-332268"></a>

## AboutDlgProc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 110 · prototype

```
BOOL CALLBACK AboutDlgProc(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332305)

<a id="sym-332269"></a>

## PlayDlgProc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 111 · prototype

```
BOOL CALLBACK PlayDlgProc(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332307)

<a id="sym-332270"></a>

## FileDlgProc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm.h, строка 112 · prototype

```
BOOL CALLBACK FileDlgProc(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

[Разбор связанной реализации](symbols-0333.md#sym-332312)

<a id="sym-332271"></a>

## register_cmu_us_kal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 55 · prototype

```
cst_voice * register_cmu_us_kal(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-332272"></a>

## unregister_cmu_us_kal

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 56 · prototype

```
void unregister_cmu_us_kal(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-332273"></a>

## register_cmu_us_awb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 57 · prototype

```
cst_voice * register_cmu_us_awb(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-332274"></a>

## unregister_cmu_us_awb

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 58 · prototype

```
void unregister_cmu_us_awb(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-332275"></a>

## register_cmu_us_rms

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 59 · prototype

```
cst_voice * register_cmu_us_rms(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-332276"></a>

## unregister_cmu_us_rms

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 60 · prototype

```
void unregister_cmu_us_rms(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-332277"></a>

## register_cmu_us_slt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 61 · prototype

```
cst_voice * register_cmu_us_slt(const char * voxdir)
```

Реализация для этой записи пока не установлена.

<a id="sym-332278"></a>

## unregister_cmu_us_slt

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 62 · prototype

```
void unregister_cmu_us_slt(cst_voice * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-332279"></a>

## flowm_print_relation_callback

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 92 · prototype

```
cst_utterance * flowm_print_relation_callback(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0333.md#sym-332289)

<a id="sym-332280"></a>

## flowm_utt_callback

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 93 · prototype

```
cst_utterance * flowm_utt_callback(cst_utterance * u)
```

[Разбор связанной реализации](symbols-0333.md#sym-332290)

<a id="sym-332281"></a>

## flowm_audio_stream_chunk

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 94 · prototype

```
int flowm_audio_stream_chunk(const cst_wave * w,int start,int size,int last,cst_audio_streaming_info * asi)
```

[Разбор связанной реализации](symbols-0333.md#sym-332291)

<a id="sym-332282"></a>

## flowm_find_file_percentage

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 97 · function

```
float flowm_find_file_percentage()
```

AST · строки 97–103

```
99 Если (flowm_file_size <= 0)
100   Возвращает 0.0
101 Иначе
102   Возвращает (flowm_file_pos*100.0)/flowm_file_size
```

<a id="sym-332283"></a>

## flowm_voice_name

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 105 · function

```
TCHAR * flowm_voice_name(int i)
```

AST · строки 105–110

```
109 Возвращает VoxDefs[i].name
```

<a id="sym-332284"></a>

## flowm_init

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 112 · function

```
void flowm_init()
```

AST · строки 112–149

```
114 Ветка препроцессора — #ifdef DOTTS
115   Объявляет — int i;
116   Объявляет — cst_audio_streaming_info *asi;
118   Вызывает flite_init()
120   Цикл — for (i=0; VoxDefs[i].name; i++)
122     Записывает в VoxDefs[i].v значение (VoxDefs[i].rv)(NULL)
127     Записывает в asi значение new_audio_streaming_info()
128     Записывает в asi->asc значение flowm_audio_stream_chunk
129     Записывает в asi->min_buffsize значение VoxDefs[i].min_buffsize
130     Вызывает feat_set(VoxDefs[i].v->features, "streaming_info", audio_streaming_info_val(asi))
137     Вызывает feat_set(VoxDefs[i].v->features, "utt_user_callback", uttfunc_val(flowm_utt_callback))
142     Вызывает feat_set(VoxDefs[i].v->features, "post_synth_hook_func", uttfunc_val(flowm_print_relation_callback))
148 Завершает вызов без значения
```

<a id="sym-332285"></a>

## flowm_terminate

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 151 · function

```
void flowm_terminate()
```

AST · строки 151–168

```
153 Ветка препроцессора — #ifdef DOTTS
154   Объявляет — int i;
156   Цикл — for (i=0; VoxDefs[i].name; i++)
158     Вызывает (VoxDefs[i].urv)(VoxDefs[i].v)
161 Если (previous_wave)
163   Вызывает delete_wave(previous_wave)
164   Записывает в previous_wave значение NULL
167 Завершает вызов без значения
```

<a id="sym-332286"></a>

## flowm_save_wave

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 170 · function

```
int flowm_save_wave(TCHAR * filename)
```

AST · строки 170–184

```
173 Объявляет — char *sfilename;
174 Объявляет — int rc;
176 Если (!previous_wave)
177   Возвращает -1
179 Записывает в sfilename значение cst_wstr2cstr(filename)
180 Записывает в rc значение cst_wave_save_riff(previous_wave,sfilename)
181 Вызывает cst_free(sfilename)
183 Возвращает rc
```

<a id="sym-332287"></a>

## flowm_say_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 187 · function

```
int flowm_say_text(TCHAR * text)
```

AST · строки 187–219

```
189 Объявляет — char *s;
190 Объявляет — int ns;
191 Объявляет — cst_voice *v;
193 Если (previous_wave)
195   Вызывает delete_wave(previous_wave)
196   Записывает в previous_wave значение NULL
199 Записывает в s значение cst_wstr2cstr(text)
200 Записывает в v значение VoxDefs[flowm_selected_voice].v
202 Вызывает feat_remove(v->features,"print_info_relation")
203 Если (flowm_selected_relation == 1)
204   Вызывает feat_set_string(v->features, "print_info_relation", "Word")
205 Если (flowm_selected_relation == 2)
206   Вызывает feat_set_string(v->features, "print_info_relation", "Segment")
209 Записывает в previous_wave значение flite_text_to_wave(s,v)
211 Записывает в ns значение cst_wave_num_samples(previous_wave)
213 Вызывает cst_free(s)
214 Вызывает audio_flush(fl_ad)
215 Вызывает audio_close(fl_ad)
216 Записывает в fl_ad значение NULL
218 Возвращает ns
```

<a id="sym-332288"></a>

## flowm_say_text

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 221 · function

```
int flowm_say_text(TCHAR * text)
```

AST · строки 221–225

```
223 Вызывает MessageBoxW(0,text,L"SayText",0)
224 Возвращает 0
```

<a id="sym-332289"></a>

## flowm_print_relation_callback

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 228 · function

```
cst_utterance * flowm_print_relation_callback(cst_utterance * u)
```

AST · строки 228–263

```
231 Объявляет — char rst[FL_MAX_MSG_CHARS];
232 Объявляет — const char *name;
233 Объявляет — const char *relname;
234 Объявляет — cst_item *item;
235 Объявляет — char *space;
237 Записывает в space значение ""
238 Записывает в relname значение get_param_string(u->features,"print_info_relation", NULL)
239 Вызывает cst_sprintf(rst,"%s: ",relname)
241 Если (!relname)
243   Вызывает mbstowcs(fl_tts_msg,"",FL_MAX_MSG_CHARS)
244   Возвращает u
247 Цикл — for (item=relation_head(utt_relation(u,relname)); item; item=item_next(item))
250   Записывает в name значение item_feat_string(item,"name")
252   Если (cst_strlen(name)+1+4 < FL_MAX_MSG_CHARS)
253     Вызывает cst_sprintf(rst,"%s%s%s",rst,space,name)
254   Иначе
254     Если (cst_strlen(rst)+4 < FL_MAX_MSG_CHARS)
255       Вызывает cst_sprintf(rst,"%s ...",rst)
256     Иначе
257       Выходит из ближайшего цикла или switch — break;
258   Записывает в space значение " "
260 Вызывает mbstowcs(fl_tts_msg,rst,FL_MAX_MSG_CHARS)
262 Возвращает u
```

<a id="sym-332290"></a>

## flowm_utt_callback

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 265 · function

```
cst_utterance * flowm_utt_callback(cst_utterance * u)
```

AST · строки 265–340

```
267 Объявляет — char rst[FL_MAX_MSG_CHARS];
268 Объявляет — const char *tok;
269 Объявляет — cst_item *item;
270 Объявляет — char *space;
271 Объявляет — int extend_length;
276 Если ((flowm_play_status == FLOWM_PLAY) || (flowm_play_status == FLOWM_SKIP))
279   Если (TTSWindow)
281     Записывает в rst[0] значение '\0'
282     Записывает в space значение ""
283     Цикл — for (item=relation_head(utt_relation(u,"Token")); item; item=item_next(item))
286       Записывает в tok значение item_feat_string(item,"name")
287       Если (cst_streq("",space))
289         Записывает в flowm_file_pos значение item_feat_int(item,"file_pos")
290       Записывает в extend_length значение cst_strlen(rst) + 1 + cst_strlen(item_feat_string(item,"prepunctuation"))+ cst_strlen(item_feat_string(item,"punc"))
293       Если (cst_strlen(tok)+extend_length+4 < FL_MAX_MSG_CHARS)
294         Вызывает cst_sprintf(rst,"%s%s%s%s%s",rst,space, item_feat_string(item,"prepunctuation"), tok, item_feat_string(item,"punc"))
298       Иначе
300         Если (cst_strlen(rst)+4 < FL_MAX_MSG_CHARS)
301           Вызывает cst_sprintf(rst,"%s ...",rst)
302         Выходит из ближайшего цикла или switch — break;
304       Записывает в space значение " "
307     Если (flowm_file_pos > flowm_prev_utt_pos[flowm_utt_pos_pos])
309       Если ((flowm_utt_pos_pos+1) >= FLOWM_NUM_UTT_POS)
312         Вызывает memmove(flowm_prev_utt_pos,&flowm_prev_utt_pos[1], sizeof(int)*(FLOWM_NUM_UTT_POS-10))
314         Записывает в flowm_utt_pos_pos значение (FLOWM_NUM_UTT_POS-10)
316       Операция — flowm_utt_pos_pos++
317       Записывает в flowm_prev_utt_pos[flowm_utt_pos_pos] значение flowm_file_pos
321     Вызывает mbstowcs(fl_tts_msg,rst,FL_MAX_MSG_CHARS)
322     Вызывает SetDlgItemText(TTSWindow, FL_SYNTHTEXT, fl_tts_msg)
325     Вызывает cst_sprintf(rst,"%2.3f",flowm_find_file_percentage())
326     Вызывает mbstowcs(fl_fp_msg,rst,FL_MAX_MSG_CHARS)
327     Вызывает SetDlgItemText(TTSWindow, FL_FILEPOS, fl_fp_msg)
329     Вызывает SystemIdleTimerReset()
330     Если (flowm_play_status == FLOWM_SKIP)
331       Записывает в flowm_play_status значение FLOWM_PLAY
333   Возвращает u
335 Иначе
337   Вызывает delete_utterance(u)
338   Возвращает 0
```

<a id="sym-332291"></a>

## flowm_audio_stream_chunk

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 342 · function

```
int flowm_audio_stream_chunk(const cst_wave * w,int start,int size,int last,cst_audio_streaming_info * asi)
```

AST · строки 342–366

```
346 Если (fl_ad == NULL)
348   Записывает в fl_ad значение audio_open(w->sample_rate,w->num_channels,CST_AUDIO_LINEAR16)
351 Если (flowm_play_status == FLOWM_PLAY)
353   Вызывает audio_write(fl_ad,&w->samples[start],size*sizeof(short))
354   Возвращает CST_AUDIO_STREAM_CONT
356 Иначе
356   Если (flowm_play_status == FLOWM_BENCH)
359     Обновляет flowm_duration операцией += с (size*1.0)/w->sample_rate
360     Возвращает CST_AUDIO_STREAM_CONT
362   Иначе
364     Возвращает CST_AUDIO_STREAM_STOP
```

<a id="sym-332292"></a>

## flowm_say_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 369 · function

```
int flowm_say_file(TCHAR * tfilename)
```

AST · строки 369–406

```
371 Объявляет — int rc = 0;
372 Объявляет — char *filename;
373 Объявляет — cst_voice *v;
375 Если (previous_wave)
377   Вызывает delete_wave(previous_wave)
378   Записывает в previous_wave значение NULL
381 Если (fl_ad)
383   Вызывает MessageBoxW(0,L"audio fd still open",L"SayFile",0)
384   Вызывает audio_close(fl_ad)
385   Записывает в fl_ad значение NULL
388 Записывает в v значение VoxDefs[flowm_selected_voice].v
391 Вызывает feat_set_int(v->features, "file_start_position", flowm_file_pos)
394 Вызывает feat_remove(v->features,"print_info_relation")
396 Записывает в filename значение cst_wstr2cstr(tfilename)
397 Записывает в rc значение flite_file_to_speech(filename, v, "stream")
398 Вызывает cst_free(filename)
400 Вызывает audio_flush(fl_ad)
401 Вызывает audio_close(fl_ad)
402 Записывает в fl_ad значение NULL
404 Возвращает rc
```

<a id="sym-332293"></a>

## flowm_say_file

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_flite.c, строка 408 · function

```
int flowm_say_file(TCHAR * text)
```

AST · строки 408–412

```
410 Вызывает MessageBoxW(0,text,L"SayFile",0)
411 Возвращает 0
```

<a id="sym-332294"></a>

## MainWndProc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 112 · function

```
LRESULT CALLBACK MainWndProc(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 112–122

```
114 Объявляет — int i;
116 Цикл — for (i=0; MainDispatchers[i].Code != 0; i++)
118   Если (msg == MainDispatchers[i].Code)
119     Возвращает (MainDispatchers[i].Fxn)(hwnd,msg,wParam,lParam)
121 Возвращает DefWindowProc(hwnd,msg,wParam,lParam)
```

<a id="sym-332295"></a>

## DoCreateMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 124 · function

```
LRESULT DoCreateMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 124–147

```
126 Объявляет — SHMENUBARINFO mbi;
128 Вызывает ZeroMemory(&mbi,sizeof(mbi))
129 Записывает в mbi.cbSize значение sizeof(SHMENUBARINFO)
130 Записывает в mbi.hwndParent значение hwnd
131 Записывает в mbi.nToolBarId значение FL_TOOLBAR1
132 Записывает в mbi.hInstRes значение hInst
134 Вызывает SHCreateMenuBar(&mbi)
135 Записывает в hmbar значение mbi.hwndMB
137 Если (!hmbar)
139   Вызывает MessageBox(hwnd, L"Couldn't create toolbar",AppName, MB_OK)
140   Вызывает DestroyWindow(hwnd)
141   Возвращает 0
144 Записывает в fl_filename[0] значение '\0'
146 Возвращает 0
```

<a id="sym-332296"></a>

## DoSizeMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 149 · function

```
LRESULT DoSizeMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 149–152

```
151 Возвращает 0
```

<a id="sym-332297"></a>

## DoCommandMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 154 · function

```
LRESULT DoCommandMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 154–171

```
156 Объявляет — WORD idItem, wNotifyCode;
157 Объявляет — HWND hwndCtl;
158 Объявляет — int i;
160 Записывает в idItem значение (WORD)LOWORD(wParam)
161 Записывает в wNotifyCode значение (WORD)HIWORD(wParam)
162 Записывает в hwndCtl значение (HWND)lParam
164 Цикл — for (i=0; MainCommandItems[i].Code; i++)
166   Если (idItem == MainCommandItems[i].Code)
167     Возвращает MainCommandItems[i].Fxn(hwnd,idItem,hwndCtl,wNotifyCode)
170 Возвращает 0
```

<a id="sym-332298"></a>

## DoNotifyMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 173 · function

```
LRESULT DoNotifyMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 173–176

```
175 Возвращает 0
```

<a id="sym-332299"></a>

## DoSettingChangeMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 178 · function

```
LRESULT DoSettingChangeMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 178–182

```
180 Вызывает SHHandleWMSettingChange(hwnd, wParam, lParam, &sai)
181 Возвращает 0
```

<a id="sym-332300"></a>

## DoHibernateMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 184 · function

```
LRESULT DoHibernateMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 184–187

```
186 Возвращает 0
```

<a id="sym-332301"></a>

## DoActivateMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 189 · function

```
LRESULT DoActivateMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 189–193

```
191 Вызывает SHHandleWMActivate(hwnd, wParam, lParam, &sai, 0)
192 Возвращает 0
```

<a id="sym-332302"></a>

## DoDestroyMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 195 · function

```
LRESULT DoDestroyMain(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 195–199

```
197 Вызывает PostQuitMessage(0)
198 Возвращает 0
```

<a id="sym-332303"></a>

## DoMainCommandExit

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 202 · function

```
LPARAM DoMainCommandExit(HWND hwnd,WORD idItem,HWND hwndCtl,WORD wNotifyCode)
```

AST · строки 202–206

```
204 Вызывает SendMessage(hwnd, WM_CLOSE, 0, 0)
205 Возвращает 0
```

<a id="sym-332304"></a>

## DoMainCommandAbout

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 208 · function

```
LPARAM DoMainCommandAbout(HWND hwnd,WORD idItem,HWND hwndCtl,WORD wNotifyCode)
```

AST · строки 208–213

```
211 Вызывает DialogBox(hInst, L"aboutbox", hwnd, AboutDlgProc)
212 Возвращает 0
```

<a id="sym-332305"></a>

## AboutDlgProc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 215 · function

```
BOOL CALLBACK AboutDlgProc(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 215–239

```
217 Объявляет — SHINITDLGINFO idi;
219 Выбор ветви — switch (msg)
221   Ветка WM_INITDIALOG
222     Записывает в idi.dwMask значение SHIDIM_FLAGS
223     Записывает в idi.dwFlags значение SHIDIF_DONEBUTTON | SHIDIF_SIZEDLGFULLSCREEN | SHIDIF_SIPDOWN
225     Записывает в idi.hDlg значение hwnd
226     Вызывает SHInitDialog (&idi)
227     Возвращает TRUE
228   Ветка WM_COMMAND
229     Выбор ветви — switch (LOWORD(wParam))
231       Ветка IDOK
232       Ветка IDCANCEL
233         Вызывает EndDialog(hwnd,0)
234         Возвращает TRUE
236     Выходит из ближайшего цикла или switch — break;
238 Возвращает FALSE
```

<a id="sym-332306"></a>

## DoMainCommandPlay

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 241 · function

```
LPARAM DoMainCommandPlay(HWND hwnd,WORD idItem,HWND hwndCtl,WORD wNotifyCode)
```

AST · строки 241–246

```
244 Вызывает DialogBox(hInst, L"playbox", hwnd, PlayDlgProc)
245 Возвращает 0
```

<a id="sym-332307"></a>

## PlayDlgProc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 248 · function

```
BOOL CALLBACK PlayDlgProc(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 248–374

```
250 Объявляет — OPENFILENAME sf;
251 Объявляет — const LPTSTR pszSaveFilter = L"Waveforms (*.wav)\0*.wav\0\0";
252 Объявляет — SHINITDLGINFO idi;
253 Объявляет — TCHAR text[FL_MAX_TEXTLEN];
254 Объявляет — TCHAR szFilePos[FL_MAX_TEXTLEN];
255 Объявляет — TCHAR *x;
256 Объявляет — int i, looptimes;
257 Объявляет — SYSTEMTIME StartTime, EndTime;
258 Объявляет — float elapsedtime;
260 Выбор ветви — switch (msg)
262   Ветка WM_INITDIALOG
263     Записывает в idi.dwMask значение SHIDIM_FLAGS
264     Записывает в idi.dwFlags значение SHIDIF_DONEBUTTON | SHIDIF_SIZEDLGFULLSCREEN
265     Записывает в idi.hDlg значение hwnd
266     Вызывает SHInitDialog (&idi)
268     Цикл — for (i=0; flowm_voice_name(i); i++)
270       Вызывает SendDlgItemMessage(hwnd, FL_VOXLIST, CB_ADDSTRING, 0, (LPARAM)flowm_voice_name(i))
274     Вызывает SendDlgItemMessage(hwnd, FL_VOXLIST, CB_SETCURSEL, 0, 0)
277     Вызывает SendDlgItemMessage(hwnd,FL_RELLIST,CB_ADDSTRING,0,(LPARAM)L"Token")
278     Вызывает SendDlgItemMessage(hwnd,FL_RELLIST,CB_ADDSTRING,0,(LPARAM)L"Word")
279     Вызывает SendDlgItemMessage(hwnd,FL_RELLIST,CB_ADDSTRING,0,(LPARAM)L"Segment")
280     Вызывает SendDlgItemMessage(hwnd,FL_RELLIST,CB_SETCURSEL,0,0)
282     Записывает в TTSWindow значение 0
284     Возвращает TRUE
285   Ветка WM_COMMAND
286     Выбор ветви — switch (LOWORD(wParam))
288       Ветка FL_PUSHPLAY
291         Вызывает GetDlgItemText(hwnd, FL_TEXT, text, FL_MAX_TEXTLEN)
293         Записывает в flowm_selected_voice значение ComboBox_GetCurSel(GetDlgItem(hwnd,FL_VOXLIST))
295         Записывает в flowm_selected_relation значение ComboBox_GetCurSel(GetDlgItem(hwnd,FL_RELLIST))
297         Записывает в flowm_play_status значение FLOWM_PLAY
298         Вызывает flowm_say_text(text)
299         Записывает в flowm_play_status значение FLOWM_STOP
301         Если (flowm_selected_relation > 0)
302           Вызывает SetDlgItemText(hwnd, FL_OUTPUT, fl_tts_msg)
304         Возвращает TRUE
305       Ветка FL_PUSHSAVE
307         Вызывает ZeroMemory(&sf,sizeof(sf))
308         Записывает в sf.lStructSize значение sizeof(sf)
309         Записывает в sf.lpstrFile значение fl_filename
310         Записывает в sf.nMaxFile значение 256
311         Записывает в sf.lpstrFilter значение pszSaveFilter
312         Записывает в sf.Flags значение 0
313         Записывает в sf.lpstrTitle значение L"Flowm Save"
315         Если (GetSaveFileName(&sf) != 0)
317           Если (flowm_save_wave(fl_filename) == -1)
318             Вызывает wsprintf(fl_tts_msg,L"Wave NOT saved in %s",fl_filename)
319           Иначе
320             Вызывает wsprintf(fl_tts_msg,L"Wave saved in %s",fl_filename)
321           Вызывает MessageBox(hwnd, fl_tts_msg, AppName, MB_OK)
323         Записывает в fl_filename[0] значение '\0'
325         Возвращает TRUE
326       Ветка FL_BENCH
328         Если (flowm_play_status == FLOWM_BENCH)
330           Записывает в flowm_play_status значение FLOWM_STOP
331           Возвращает TRUE
333         Записывает в flowm_play_status значение FLOWM_BENCH
335         Записывает в flowm_selected_voice значение ComboBox_GetCurSel(GetDlgItem(hwnd,FL_VOXLIST))
337         Записывает в flowm_selected_relation значение 0
339         Записывает в flowm_duration значение 0.0
340         Вызывает GetSystemTime(&StartTime)
341         Вызывает GetDlgItemText(hwnd, FL_TEXT, szFilePos, FL_MAX_TEXTLEN)
342         Записывает в looptimes значение wcstod(szFilePos,&x)
343         Если (looptimes < 5)
344           Записывает в looptimes значение 5
345         Вызывает wsprintf(fl_tts_msg,L"Bench marking: loop = %d ...",looptimes)
346         Вызывает SetDlgItemText(hwnd, FL_OUTPUT, fl_tts_msg)
347         Вызывает SetDlgItemText(hwnd, FL_TEXT,FL_BENCH_TEXT)
348         Цикл — for (i=0; i<looptimes; i++)
349           Вызывает flowm_say_text(FL_BENCH_TEXT)
350         Вызывает GetSystemTime(&EndTime)
352         Записывает в elapsedtime значение (EndTime.wHour*60.0*60.0+EndTime.wMinute*60.0+ EndTime.wSecond+EndTime.wMilliseconds/1000.0) - (StartTime.wHour*60.0*60.0+StartTime.wMinute*60.0+ StartTime.wSecond+ StartTime.wMilliseconds/1000.0)
357         Вызывает wsprintf(fl_tts_msg,L"%2.1f speech; %2.1f seconds; %2.2f rate;", flowm_duration, elapsedtime, flowm_duration/elapsedtime)
361         Вызывает SetDlgItemText(hwnd, FL_OUTPUT, fl_tts_msg)
363         Записывает в flowm_play_status значение FLOWM_STOP
364         Возвращает TRUE
365       Ветка IDOK
366       Ветка IDCANCEL
367         Записывает в flowm_play_status значение FLOWM_STOP
368         Вызывает EndDialog(hwnd,0)
369         Возвращает TRUE
371     Выходит из ближайшего цикла или switch — break;
373 Возвращает FALSE
```

<a id="sym-332308"></a>

## DoMainCommandFile

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 376 · function

```
LPARAM DoMainCommandFile(HWND hwnd,WORD idItem,HWND hwndCtl,WORD wNotifyCode)
```

AST · строки 376–381

```
379 Вызывает DialogBox(hInst, L"filebox", hwnd, FileDlgProc)
380 Возвращает 0
```

<a id="sym-332309"></a>

## tts_thread_function

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 383 · function

```
DWORD WINAPI tts_thread_function(PVOID pArg)
```

AST · строки 383–402

```
386 Цикл с условием — while (flowm_play_status != FLOWM_STOP)
388   Вызывает flowm_say_file(fl_filename)
389   Если (flowm_play_status == FLOWM_BACKSKIP)
390     Записывает в flowm_play_status значение FLOWM_PLAY
391   Иначе
391     Если (flowm_play_status != FLOWM_STOP)
395       Записывает в flowm_file_pos значение 0
396       Если (TTSWindow)
396         Вызывает SetDlgItemText(TTSWindow, FL_FILEPOS, L"0")
397       Записывает в flowm_play_status значение FLOWM_STOP
401 Возвращает 0x15
```

<a id="sym-332310"></a>

## flowm_find_filesize

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 404 · function

```
int flowm_find_filesize(TCHAR * filename)
```

AST · строки 404–421

```
406 Объявляет — HANDLE fp;
407 Объявляет — int fs = 0;
409 Записывает в fp значение CreateFile(filename, GENERIC_READ, FILE_SHARE_READ, NULL, OPEN_EXISTING, FILE_ATTRIBUTE_NORMAL, NULL)
414 Если (!fp)
415   Возвращает -1
417 Записывает в fs значение GetFileSize(fp,NULL)
418 Вызывает CloseHandle(fp)
420 Возвращает fs
```

<a id="sym-332311"></a>

## DisplayOff

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 423 · function

```
void DisplayOff()
```

AST · строки 423–440

```
425 Объявляет — HDC hdc;
426 Объявляет — VIDEO_POWER_MANAGEMENT vpm;
428 Записывает в hdc значение GetDC(NULL)
429 Записывает в vpm.PowerState значение VideoPowerOff
430 Записывает в vpm.Length значение sizeof(VIDEO_POWER_MANAGEMENT)
432 Вызывает ExtEscape(hdc, SETPOWERMANAGEMENT, sizeof(VIDEO_POWER_MANAGEMENT), (LPCSTR)&vpm, 0, NULL)
439 Завершает вызов без значения
```

<a id="sym-332312"></a>

## FileDlgProc

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 442 · function

```
BOOL CALLBACK FileDlgProc(HWND hwnd,UINT msg,WPARAM wParam,LPARAM lParam)
```

AST · строки 442–597

```
444 Объявляет — SHINITDLGINFO idi;
445 Объявляет — OPENFILENAME of;
446 Объявляет — const LPTSTR pszOpenFilter = L"Text Documents (*.txt)\0*.txt\0\0";
447 Объявляет — int nParameter = 5;
448 Объявляет — DWORD dwThreadID = 0;
449 Объявляет — TCHAR szFilePos[FL_MAX_TEXTLEN];
450 Объявляет — TCHAR *x;
451 Объявляет — int i;
452 Объявляет — float nfilepos;
453 Объявляет — HWND hwndvox;
455 Выбор ветви — switch (msg)
457   Ветка WM_INITDIALOG
458     Записывает в idi.dwMask значение SHIDIM_FLAGS
459     Записывает в idi.dwFlags значение SHIDIF_DONEBUTTON | SHIDIF_SIZEDLGFULLSCREEN
460     Записывает в idi.hDlg значение hwnd
461     Вызывает SHInitDialog (&idi)
463     Если (fl_filename[0] != '\0')
465       Вызывает SetDlgItemText(hwnd, FL_FILENAME, fl_filename)
466       Записывает в flowm_file_pos значение 0
467       Вызывает SetDlgItemText(hwnd, FL_FILEPOS, L"0")
470     Цикл — for (i=0; flowm_voice_name(i); i++)
472       Вызывает SendDlgItemMessage(hwnd, FL_VOXLIST, CB_ADDSTRING, 0, (LPARAM)flowm_voice_name(i))
476     Вызывает SendDlgItemMessage(hwnd, FL_VOXLIST, CB_SETCURSEL, 0, 0)
478     Возвращает TRUE
479   Ветка WM_COMMAND
480     Выбор ветви — switch (LOWORD(wParam))
482       Ветка FL_PUSHSELECT
484         Записывает в fl_filename[0] значение '\0'
485         Вызывает ZeroMemory(&of,sizeof(of))
486         Записывает в of.lStructSize значение sizeof(of)
487         Записывает в of.lpstrFile значение fl_filename
488         Записывает в of.nMaxFile значение 256
489         Записывает в of.lpstrFilter значение pszOpenFilter
490         Записывает в of.Flags значение 0
491         Записывает в of.lpstrTitle значение L"Flowm Open"
493         Если (GetOpenFileName(&of) != 0)
495           Записывает в flowm_play_status значение FLOWM_STOP
496           Вызывает SetDlgItemText(hwnd, FL_FILENAME, fl_filename)
498           Записывает в flowm_file_pos значение 0
499           Записывает в flowm_file_size значение flowm_find_filesize(fl_filename)
500           Записывает в flowm_utt_pos_pos значение 0
501           Записывает в flowm_prev_utt_pos[flowm_utt_pos_pos] значение 0
502           Вызывает SetDlgItemText(hwnd, FL_FILEPOS, L"0")
503           Вызывает SetDlgItemText(hwnd, FL_SYNTHTEXT, L"")
504           Если (flowm_file_size == -1)
506             Вызывает wsprintf(fl_fp_msg,L"File not found: %s",fl_filename)
507             Вызывает MessageBox(hwnd, fl_fp_msg,AppName, MB_OK)
508             Записывает в fl_filename[0] значение '\0'
511         Возвращает TRUE
512       Ветка FL_PUSHTTS
515         Если ((flowm_play_status != FLOWM_PLAY) && (fl_filename[0] != '\0'))
518           Записывает в flowm_play_status значение FLOWM_PLAY
519           Записывает в TTSWindow значение hwnd
521           Записывает в hwndvox значение GetDlgItem(hwnd,FL_VOXLIST)
522           Записывает в flowm_selected_voice значение ComboBox_GetCurSel(hwndvox)
525           Вызывает GetDlgItemText(hwnd, FL_FILEPOS, szFilePos, FL_MAX_TEXTLEN)
526           Записывает в nfilepos значение wcstod(szFilePos,&x)
530           Если (nfilepos > 100)
530             Записывает в nfilepos значение 100.0
531           Если (nfilepos < 0)
531             Записывает в nfilepos значение 0.0
532           Если (((nfilepos - flowm_find_file_percentage()) > 0.001) || ((nfilepos - flowm_find_file_percentage()) < -0.001))
534             Записывает в flowm_file_pos значение (int)((nfilepos*flowm_file_size)/100.0)
538           Записывает в tts_thread значение CreateThread(NULL, 0, tts_thread_function, (PVOID)nParameter, 0, &dwThreadID)
540           Вызывает CloseHandle(tts_thread)
542         Возвращает TRUE
543       Ветка FL_PUSHBACK
545         Если (flowm_utt_pos_pos > 0)
547           Операция — flowm_utt_pos_pos--
548           Записывает в flowm_file_pos значение flowm_prev_utt_pos[flowm_utt_pos_pos]
550         Иначе
550           Если (flowm_file_pos > 1)
553             Обновляет flowm_file_pos операцией -= с 100
554           Иначе
555             Записывает в flowm_file_pos значение 0
556         Вызывает wsprintf(fl_fp_msg,L"%2.3f",flowm_find_file_percentage())
557         Вызывает SetDlgItemText(TTSWindow, FL_FILEPOS, fl_fp_msg)
558         Записывает в flowm_play_status значение FLOWM_BACKSKIP
559         Возвращает TRUE
560       Ветка FL_PUSHFORWARD
562         Если ((flowm_play_status == FLOWM_PLAY) || (flowm_play_status == FLOWM_SKIP))
564           Записывает в flowm_play_status значение FLOWM_SKIP
565         Иначе
567           Обновляет flowm_file_pos операцией += с 100
568           Вызывает wsprintf(fl_fp_msg,L"%2.3f",flowm_find_file_percentage())
569           Вызывает SetDlgItemText(TTSWindow, FL_FILEPOS, fl_fp_msg)
571         Возвращает TRUE
572       Ветка FL_PUSHSTOP
573         Записывает в flowm_play_status значение FLOWM_STOP
575         Возвращает TRUE
576       Ветка FL_SCREENOFF
578         Вызывает DisplayOff()
579         Возвращает TRUE
580       Ветка IDOK
581         Если (flowm_play_status == FLOWM_STOP)
583           Записывает в TTSWindow значение 0
584           Вызывает EndDialog(hwnd,0)
586         Возвращает TRUE
587       Ветка FL_PUSHEND
588       Ветка IDCANCEL
589         Записывает в flowm_play_status значение FLOWM_STOP
590         Записывает в TTSWindow значение 0
591         Вызывает EndDialog(hwnd,0)
592         Возвращает TRUE
594     Выходит из ближайшего цикла или switch — break;
596 Возвращает FALSE
```

<a id="sym-332313"></a>

## WinMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 599 · function

```
int WinMain(HINSTANCE hInstance,HINSTANCE hPrevInstance,LPWSTR lpCmdLine,int nCmdShow)
```

AST · строки 599–625

```
604 Объявляет — MSG msg;
605 Объявляет — HWND hwndMain=0;
606 Объявляет — int rc;
608 Записывает в rc значение InitApp(hInstance)
609 Если (rc)
609   Возвращает rc
611 Записывает в hwndMain значение InitInstance(hInstance,lpCmdLine, nCmdShow)
612 Если (hwndMain == 0)
612   Возвращает 0x10
614 Вызывает flowm_init()
616 Цикл с условием — while (GetMessage(&msg,NULL,0,0))
618   Вызывает TranslateMessage(&msg)
619   Вызывает DispatchMessage(&msg)
622 Вызывает flowm_terminate()
624 Возвращает msg.wParam
```

<a id="sym-332314"></a>

## InitApp

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 627 · function

```
int InitApp(HINSTANCE hInstance)
```

AST · строки 627–655

```
629 Объявляет — WNDCLASS wc;
630 Объявляет — HWND hWnd;
633 Записывает в hWnd значение FindWindow(AppName,NULL)
634 Если (hWnd)
636   Вызывает SetForegroundWindow((HWND)(((DWORD)hWnd) | 0x01))
637   Возвращает -1
640 Записывает в wc.style значение CS_VREDRAW | CS_HREDRAW
641 Записывает в wc.lpfnWndProc значение MainWndProc
642 Записывает в wc.cbClsExtra значение 0
643 Записывает в wc.cbWndExtra значение 0
644 Записывает в wc.hInstance значение hInstance
645 Записывает в wc.hIcon значение NULL
646 Записывает в wc.hCursor значение LoadCursor(NULL, IDC_ARROW)
647 Записывает в wc.hbrBackground значение (HBRUSH)GetStockObject(WHITE_BRUSH)
648 Записывает в wc.lpszMenuName значение NULL
649 Записывает в wc.lpszClassName значение AppName
651 Если (RegisterClass(&wc) == 0)
652   Возвращает 1
653 Иначе
654   Возвращает 0
```

<a id="sym-332315"></a>

## InitInstance

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/wince/flowm_main.c, строка 657 · function

```
HWND InitInstance(HINSTANCE hInstance,LPWSTR lpCmdLine,int nCmdShow)
```

AST · строки 657–681

```
659 Объявляет — HWND hwnd;
661 Записывает в hInst значение hInstance
663 Записывает в hwnd значение CreateWindow(AppName, AppName, WS_VISIBLE, CW_USEDEFAULT, /* x position */ CW_USEDEFAULT, /* y position */ CW_USEDEFAULT, /* Initial width */ CW_USEDEFAULT, /* Initial height */ NULL, /* Parent */ NULL, /* Menu */ hInstance, NULL)
674 Если (!IsWindow(hwnd))
675   Возвращает 0
677 Вызывает ShowWindow(hwnd, nCmdShow)
678 Вызывает UpdateWindow(hwnd)
680 Возвращает hwnd
```

<a id="sym-332316"></a>

## DllMain

Plugins/Experimental/TextToSpeech/Source/ThirdParty/Flite/Flite-e0a3d25/windows/fliteDll.cpp, строка 11 · function

```
BOOL APIENTRY DllMain(HMODULE hModule,DWORD ul_reason_for_call,LPVOID lpReserved)
```

AST · строки 11–17

```
16 Возвращает TRUE
```

<a id="sym-332317"></a>

## UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetAssetDisplayName

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/AssetDefinition_ToolPresetAsset.h, строка 21 · function

```
FText UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetAssetDisplayName() const
```

Возвращает результат NSLOCTEXT с аргументами "AssetTypeActions", "AssetTypeActions_InteractiveToolsPresetCollectionAsset", "Tool Preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 21–21

```
21 Возвращает NSLOCTEXT("AssetTypeActions", "AssetTypeActions_InteractiveToolsPresetCollectionAsset", "Tool Preset")
```

<a id="sym-332318"></a>

## UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetAssetColor

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/AssetDefinition_ToolPresetAsset.h, строка 22 · function

```
FLinearColor UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetAssetColor() const
```

AST · строки 22–22

```
22 Возвращает FLinearColor(FColor(175, 0, 128))
```

<a id="sym-332319"></a>

## UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetAssetClass

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/AssetDefinition_ToolPresetAsset.h, строка 23 · function

```
TSoftClassPtr<UObject> UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetAssetClass() const
```

Возвращает результат UInteractiveToolsPresetCollectionAsset::StaticClass без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–23

```
23 Возвращает UInteractiveToolsPresetCollectionAsset::StaticClass()
```

<a id="sym-332320"></a>

## UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetAssetCategories

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/AssetDefinition_ToolPresetAsset.h, строка 24 · function

```
TConstArrayView<FAssetCategoryPath> UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetAssetCategories() const
```

AST · строки 24–31

```
26 Объявляет — static const TArray<FAssetCategoryPath> Categories = { FAssetCategoryPath(EAssetCategoryPaths::Misc, NSLOCTEXT("AssetDefinition", "AssetDefinition_InteractiveToolsPresetCollectionAssetSubMenu", "Other"), ECategoryMenuType::Section) };
30 Возвращает Categories
```

<a id="sym-332321"></a>

## UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetObjectDisplayNameText

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/AssetDefinition_ToolPresetAsset.h, строка 32 · function

```
FText UAssetDefinition_InteractiveToolsPresetCollectionAsset::GetObjectDisplayNameText(UObject * Object) const
```

AST · строки 32–32

```
32 Возвращает FText::FromString(TEXT("UInteractiveToolsPresetCollectionAsset"))
```

<a id="sym-332322"></a>

## FInteractiveToolPresetDefinition::SetStoredPropertyData

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAsset.cpp, строка 8 · function

```
void FInteractiveToolPresetDefinition::SetStoredPropertyData(TArray<UObject * > & Properties)
```

AST с фрагментами · строки 8–40

```
10 Объявляет — FJsonObjectWrapper JsonWrapper;
12 Перебор — for (UObject* PropertySet : Properties)
14   Объявляет — TSharedPtr<FJsonObject> PropertyJsonObject = MakeShared<FJsonObject>();
16   Если (PropertyJsonObject)
18     Перебор — for (FProperty* Prop : TFieldRange<FProperty>(PropertySet->GetClass()))
20       Ветка препроцессора — #if WITH_EDITOR
21         Если (! (Prop->HasMetaData(TEXT("TransientToolProperty")) || Prop->GetPropertyFlags() & EPropertyFlags::CPF_SkipSerialization || Prop->GetPropertyFlags() & EPropertyFlags::CPF_Transient) )
23           Операция — 
26       Объявляет — TSharedPtr<FJsonValue> JsonProp = FJsonObjectConverter::UPropertyToJsonValue(Prop, Prop->ContainerPtrToValuePtr<void>(PropertySet));
27       Объявляет — FString FieldName;
28       Вызывает Prop->GetName(FieldName)
29       Вызывает PropertyJsonObject->SetField(FieldName, JsonProp)
34   Объявляет — FString ClassName;
35   Вызывает PropertySet->GetClass()->GetName(ClassName)
36   Вызывает JsonWrapper.JsonObject->SetObjectField(ClassName, PropertyJsonObject)
39 Вызывает JsonWrapper.JsonObjectToString(StoredProperties)
```

<a id="sym-332323"></a>

## FInteractiveToolPresetDefinition::LoadStoredPropertyData

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAsset.cpp, строка 42 · function

```
void FInteractiveToolPresetDefinition::LoadStoredPropertyData(TArray<UObject * > & Properties)
```

AST с фрагментами · строки 42–78

```
44 Объявляет — FJsonObjectWrapper JsonWrapper;
45 Вызывает JsonWrapper.JsonObjectFromString(StoredProperties)
47 Перебор — for (UObject* PropertySet : Properties)
49   Объявляет — FString ClassName;
50   Вызывает PropertySet->GetClass()->GetName(ClassName)
51   Объявляет — TSharedPtr<FJsonObject> PropertyJsonObject = JsonWrapper.JsonObject->GetObjectField(ClassName);
53   Если (PropertyJsonObject)
55     Перебор — for (FProperty* Prop : TFieldRange<FProperty>(PropertySet->GetClass()))
57       Ветка препроцессора — #if WITH_EDITOR
58         Если (!(Prop->HasMetaData(TEXT("TransientToolProperty")) || Prop->GetPropertyFlags() & EPropertyFlags::CPF_SkipSerialization || Prop->GetPropertyFlags() & EPropertyFlags::CPF_Transient))
60           Операция — 
63       Объявляет — FString FieldName;
64       Вызывает Prop->GetName(FieldName)
65       Объявляет — const TSharedPtr<FJsonValue> JsonField = PropertyJsonObject->GetFieldUntyped(FieldName);
66       Если (JsonField.IsValid())
68         Если (FJsonObjectConverter::JsonValueToUProperty(JsonField, Prop, Prop->ContainerPtrToValuePtr<void>(PropertySet)))
70           Объявляет — FPropertyChangedEvent ChangeEvent(Prop, EPropertyChangeType::ValueSet);
71           Вызывает PropertySet->PostEditChangeProperty(ChangeEvent)
```

<a id="sym-332324"></a>

## FInteractiveToolPresetDefinition::IsValid

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAsset.cpp, строка 80 · function

```
bool FInteractiveToolPresetDefinition::IsValid() const
```

AST · строки 80–84

```
82 Объявляет — FJsonObjectWrapper JsonWrapper;
83 Возвращает JsonWrapper.JsonObjectFromString(StoredProperties)
```

<a id="sym-332325"></a>

## FToolPresetAssetModule::StartupModule

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetModule.cpp, строка 21 · prototype

```
void FToolPresetAssetModule::StartupModule()
```

[Разбор связанной реализации](symbols-0333.md#sym-332329)

<a id="sym-332326"></a>

## FToolPresetAssetModule::ShutdownModule

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetModule.cpp, строка 22 · prototype

```
void FToolPresetAssetModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0333.md#sym-332330)

<a id="sym-332327"></a>

## FToolPresetAssetModule::OnPostEngineInit

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetModule.cpp, строка 23 · prototype

```
void FToolPresetAssetModule::OnPostEngineInit()
```

[Разбор связанной реализации](symbols-0333.md#sym-332331)

<a id="sym-332328"></a>

## FToolPresetAssetModule::SupportsDynamicReloading

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetModule.cpp, строка 24 · function

```
bool FToolPresetAssetModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 24–27

```
26 Возвращает true
```

<a id="sym-332329"></a>

## FToolPresetAssetModule::StartupModule

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetModule.cpp, строка 36 · function

```
void FToolPresetAssetModule::StartupModule()
```

AST · строки 36–39

```
38 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FToolPresetAssetModule::OnPostEngineInit)
```

<a id="sym-332330"></a>

## FToolPresetAssetModule::ShutdownModule

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetModule.cpp, строка 43 · function

```
void FToolPresetAssetModule::ShutdownModule()
```

AST · строки 43–54

```
46 Объявляет — FPropertyEditorModule* PropertyEditorModule = FModuleManager::GetModulePtr<FPropertyEditorModule>("PropertyEditor");
47 Если (PropertyEditorModule)
49   Перебор — for (FName ClassName : ClassesToUnregisterOnShutdown)
51     Вызывает PropertyEditorModule->UnregisterCustomClassLayout(ClassName)
```

<a id="sym-332331"></a>

## FToolPresetAssetModule::OnPostEngineInit

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetModule.cpp, строка 56 · function

```
void FToolPresetAssetModule::OnPostEngineInit()
```

AST · строки 56–61

```
58 Вызывает ClassesToUnregisterOnShutdown.Reset()
60 Объявляет — FPropertyEditorModule& PropertyModule = FModuleManager::LoadModuleChecked<FPropertyEditorModule>("PropertyEditor");
```

<a id="sym-332332"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetModule.cpp, строка 64 · prototype

```
IMPLEMENT_MODULE(FToolPresetAssetModule,ToolPresetAsset)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-332333"></a>

## UToolPresetAssetSubsystem::Initialize

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetSubsystem.cpp, строка 12 · function

```
void UToolPresetAssetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

AST · строки 12–17

```
14 Вызывает Collection.InitializeDependency(UEditorConfigSubsystem::StaticClass())
16 Вызывает InitializeDefaultCollection()
```

<a id="sym-332334"></a>

## UToolPresetAssetSubsystem::Deinitialize

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetSubsystem.cpp, строка 19 · function

```
void UToolPresetAssetSubsystem::Deinitialize()
```

AST · строки 19–26

```
21 Если (DefaultCollection)
23   Вызывает DefaultCollection->SaveEditorConfig()
24   Записывает в DefaultCollection значение nullptr
```

<a id="sym-332335"></a>

## UToolPresetAssetSubsystem::GetDefaultCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetSubsystem.cpp, строка 28 · function

```
UInteractiveToolsPresetCollectionAsset * UToolPresetAssetSubsystem::GetDefaultCollection()
```

AST · строки 28–31

```
30 Возвращает DefaultCollection
```

<a id="sym-332336"></a>

## UToolPresetAssetSubsystem::SaveDefaultCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetSubsystem.cpp, строка 33 · function

```
bool UToolPresetAssetSubsystem::SaveDefaultCollection()
```

AST · строки 33–40

```
35 Если (DefaultCollection)
37   Возвращает DefaultCollection->SaveEditorConfig()
39 Возвращает false
```

<a id="sym-332337"></a>

## UToolPresetAssetSubsystem::InitializeDefaultCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Private/ToolPresetAssetSubsystem.cpp, строка 43 · function

```
void UToolPresetAssetSubsystem::InitializeDefaultCollection()
```

AST · строки 43–57

```
54 Записывает в DefaultCollection значение NewObject<UInteractiveToolsPresetCollectionAsset>()
55 Записывает в DefaultCollection->CollectionLabel значение LOCTEXT("DefaultCollectionLabel", "Personal Tool Presets (Default)")
56 Вызывает DefaultCollection->LoadEditorConfig()
```

<a id="sym-332338"></a>

## FInteractiveToolPresetDefinition::IsValid

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAsset.h, строка 32 · prototype

```
UE_API bool FInteractiveToolPresetDefinition::IsValid() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332324)

<a id="sym-332339"></a>

## FInteractiveToolPresetDefinition::SetStoredPropertyData

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAsset.h, строка 33 · prototype

```
UE_API void FInteractiveToolPresetDefinition::SetStoredPropertyData(TArray<UObject * > & Properties)
```

[Разбор связанной реализации](symbols-0333.md#sym-332322)

<a id="sym-332340"></a>

## FInteractiveToolPresetDefinition::LoadStoredPropertyData

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAsset.h, строка 34 · prototype

```
UE_API void FInteractiveToolPresetDefinition::LoadStoredPropertyData(TArray<UObject * > & Properties)
```

[Разбор связанной реализации](symbols-0333.md#sym-332323)

<a id="sym-332341"></a>

## UInteractiveToolsPresetCollectionAssetFactory::UInteractiveToolsPresetCollectionAssetFactory

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAsset.h, строка 85 · function

```
UInteractiveToolsPresetCollectionAssetFactory::UInteractiveToolsPresetCollectionAssetFactory()
```

AST · строки 85–91

```
87 Записывает в SupportedClass значение UInteractiveToolsPresetCollectionAsset::StaticClass()
89 Записывает в bCreateNew значение true
90 Записывает в bEditAfterNew значение true
```

<a id="sym-332342"></a>

## UInteractiveToolsPresetCollectionAssetFactory::GetToolTip

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAsset.h, строка 93 · function

```
FText UInteractiveToolsPresetCollectionAssetFactory::GetToolTip() const
```

Возвращает результат LOCTEXT с аргументами "Tooltip", "Tool Presets capture the state of tool settings for later reloading.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 93–96

```
95 Возвращает LOCTEXT("Tooltip", "Tool Presets capture the state of tool settings for later reloading.")
```

<a id="sym-332343"></a>

## UInteractiveToolsPresetCollectionAssetFactory::FactoryCreateNew

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAsset.h, строка 98 · function

```
UObject * UInteractiveToolsPresetCollectionAssetFactory::FactoryCreateNew(UClass * Class,UObject * InParent,FName Name,EObjectFlags Flags,UObject * Context,FFeedbackContext * Warn)
```

AST · строки 98–108

```
100 Объявляет — UInteractiveToolsPresetCollectionAsset* Preset = nullptr;
101 Если (ensure(SupportedClass == Class))
103   Вызывает ensure(0 != (RF_Public & Flags))
104   Записывает в Preset значение NewObject<UInteractiveToolsPresetCollectionAsset>(InParent, Class, Name, Flags)
105   Записывает в Preset->CollectionLabel значение FText::FromName(Name)
107 Возвращает Preset
```

<a id="sym-332344"></a>

## UInteractiveToolsPresetCollectionAssetFactory::GetDefaultNewAssetName

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAsset.h, строка 110 · function

```
FString UInteractiveToolsPresetCollectionAssetFactory::GetDefaultNewAssetName() const
```

Возвращает результат TEXT с аргументами "Tool Preset". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 110–113

```
112 Возвращает TEXT("Tool Preset")
```

<a id="sym-332345"></a>

## UInteractiveToolsPresetCollectionAssetFactory::ShouldShowInNewMenu

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAsset.h, строка 115 · function

```
bool UInteractiveToolsPresetCollectionAssetFactory::ShouldShowInNewMenu() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 115–115

```
115 Возвращает true
```

<a id="sym-332346"></a>

## UToolPresetAssetSubsystem::Initialize

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAssetSubsystem.h, строка 23 · prototype

```
UE_API void UToolPresetAssetSubsystem::Initialize(FSubsystemCollectionBase & Collection)
```

[Разбор связанной реализации](symbols-0333.md#sym-332333)

<a id="sym-332347"></a>

## UToolPresetAssetSubsystem::Deinitialize

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAssetSubsystem.h, строка 24 · prototype

```
UE_API void UToolPresetAssetSubsystem::Deinitialize()
```

[Разбор связанной реализации](symbols-0333.md#sym-332334)

<a id="sym-332348"></a>

## UToolPresetAssetSubsystem::GetDefaultCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAssetSubsystem.h, строка 26 · prototype

```
UE_API UInteractiveToolsPresetCollectionAsset * UToolPresetAssetSubsystem::GetDefaultCollection()
```

[Разбор связанной реализации](symbols-0333.md#sym-332335)

<a id="sym-332349"></a>

## UToolPresetAssetSubsystem::SaveDefaultCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAssetSubsystem.h, строка 27 · prototype

```
UE_API bool UToolPresetAssetSubsystem::SaveDefaultCollection()
```

[Разбор связанной реализации](symbols-0333.md#sym-332336)

<a id="sym-332350"></a>

## UToolPresetAssetSubsystem::InitializeDefaultCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetAsset/Public/ToolPresetAssetSubsystem.h, строка 31 · prototype

```
UE_API void UToolPresetAssetSubsystem::InitializeDefaultCollection()
```

[Разбор связанной реализации](symbols-0333.md#sym-332337)

<a id="sym-332351"></a>

## FToolPresetEditorModule::StartupModule

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorModule.cpp, строка 26 · function

```
void FToolPresetEditorModule::StartupModule()
```

AST · строки 26–35

```
28 Вызывает FGlobalTabmanager::Get()->RegisterNomadTabSpawner(PresetEditorTabName, FOnSpawnTab::CreateRaw(this, &FToolPresetEditorModule::HandleSpawnPresetEditorTab)) .SetDisplayName(NSLOCTEXT("FToolPresetModule", "ToolPresetTabTitle", "Tool Preset Manager")) .SetTooltipText(NSLOCTEXT("FToolPresetModule", "ToolPresetTooltipText", "Open the Tool Preset Manager tab.")) .SetIcon(FSlateIcon(FAppStyle::GetAppStyleSetName(), "ToolPreset.TabIcon")) .SetAutoGenerateMenuEntry(false)
34 Вызывает FCoreDelegates::GetOnPostEngineInit().AddRaw(this, &FToolPresetEditorModule::OnPostEngineInit)
```

<a id="sym-332352"></a>

## FToolPresetEditorModule::ShutdownModule

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorModule.cpp, строка 37 · function

```
void FToolPresetEditorModule::ShutdownModule()
```

AST · строки 37–42

```
39 Вызывает FGlobalTabmanager::Get()->UnregisterNomadTabSpawner(PresetEditorTabName)
41 Вызывает FToolPresetEditorStyle::Shutdown()
```

<a id="sym-332353"></a>

## FToolPresetEditorModule::OnPostEngineInit

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorModule.cpp, строка 44 · function

```
void FToolPresetEditorModule::OnPostEngineInit()
```

Передаёт управление FToolPresetEditorStyle::Initialize без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 44–48

```
47 Вызывает FToolPresetEditorStyle::Initialize()
```

<a id="sym-332354"></a>

## FToolPresetEditorModule::SupportsDynamicReloading

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorModule.cpp, строка 50 · function

```
bool FToolPresetEditorModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 50–53

```
52 Возвращает true
```

<a id="sym-332355"></a>

## FToolPresetEditorModule::ExecuteOpenPresetEditor

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorModule.cpp, строка 55 · function

```
void FToolPresetEditorModule::ExecuteOpenPresetEditor()
```

AST · строки 55–58

```
57 Вызывает FGlobalTabmanager::Get()->TryInvokeTab(PresetEditorTabName)
```

<a id="sym-332356"></a>

## FToolPresetEditorModule::HandleSpawnPresetEditorTab

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorModule.cpp, строка 62 · function

```
TSharedRef<SDockTab> FToolPresetEditorModule::HandleSpawnPresetEditorTab(const FSpawnTabArgs & SpawnTabArgs)
```

AST · строки 62–70

```
64 Объявляет — const TSharedRef<SDockTab> DockTab = SNew(SDockTab) .TabRole(ETabRole::NomadTab) [ SNew(SToolPresetManager) ];
69 Возвращает DockTab
```

<a id="sym-332357"></a>

## IMPLEMENT_MODULE

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorModule.cpp, строка 75 · prototype

```
IMPLEMENT_MODULE(FToolPresetEditorModule,ToolPresetEditor)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-332358"></a>

## FToolPresetEditorStyle::InContent

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.cpp, строка 16 · function

```
FString FToolPresetEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

AST · строки 16–20

```
18 Объявляет — static FString ContentDir = IPluginManager::Get().FindPlugin(TEXT("ToolPresets"))->GetContentDir();
19 Возвращает (ContentDir / RelativePath) + Extension
```

<a id="sym-332359"></a>

## FToolPresetEditorStyle::Get

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.cpp, строка 23 · function

```
TSharedPtr<class ISlateStyle> FToolPresetEditorStyle::Get()
```

AST · строки 23–23

```
23 Возвращает StyleSet
```

<a id="sym-332360"></a>

## FToolPresetEditorStyle::GetStyleSetName

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.cpp, строка 25 · function

```
FName FToolPresetEditorStyle::GetStyleSetName()
```

AST · строки 25–29

```
27 Объявляет — static FName PresetEditorStyleName(TEXT("ToolPresetEditorStyle"));
28 Возвращает PresetEditorStyleName
```

<a id="sym-332361"></a>

## FToolPresetEditorStyle::GetBrush

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.cpp, строка 31 · function

```
const FSlateBrush * FToolPresetEditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier)
```

AST · строки 31–34

```
33 Возвращает Get()->GetBrush(PropertyName, Specifier)
```

<a id="sym-332362"></a>

## FToolPresetEditorStyle::Initialize

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.cpp, строка 39 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void FToolPresetEditorStyle::Initialize()
```

AST · строки 39–71

```
42 Объявляет — const FVector2D Icon8x8(8.0f, 8.0f);
43 Объявляет — const FVector2D Icon16x16(16.0f, 16.0f);
44 Объявляет — const FVector2D Icon20x20(20.0f, 20.0f);
45 Объявляет — const FVector2D Icon28x28(28.0f, 28.0f);
46 Объявляет — const FVector2D Icon40x40(40.0f, 40.0f);
47 Объявляет — const FVector2D Icon120(120.0f, 120.0f);
50 Если (StyleSet.IsValid())
52   Завершает вызов без значения
55 Записывает в StyleSet значение MakeShareable(new FSlateStyleSet(GetStyleSetName()))
58 Вызывает StyleSet->SetParentStyleName("EditorStyle")
60 Вызывает StyleSet->SetContentRoot(FPaths::EnginePluginsDir() / TEXT("Experimental/ToolPresets/Content"))
61 Вызывает StyleSet->SetCoreContentRoot(FPaths::EngineContentDir() / TEXT("Slate"))
65 Вызывает StyleSet->Set("ManagerIcons.Tools", new IMAGE_PLUGIN_BRUSH("Icons/Primitive_40x", Icon40x40))
70 Вызывает FSlateStyleRegistry::RegisterSlateStyle(*StyleSet.Get())
```

<a id="sym-332363"></a>

## FToolPresetEditorStyle::Shutdown

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.cpp, строка 78 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION void FToolPresetEditorStyle::Shutdown()
```

AST · строки 78–86

```
80 Если (StyleSet.IsValid())
82   Вызывает FSlateStyleRegistry::UnRegisterSlateStyle(*StyleSet.Get())
83   Вызывает ensure(StyleSet.IsUnique())
84   Вызывает StyleSet.Reset()
```

<a id="sym-332364"></a>

## FToolPresetEditorStyle::Initialize

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.h, строка 12 · prototype

```
void FToolPresetEditorStyle::Initialize()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 47](symbols-0333.md#sym-332353)

<a id="sym-332365"></a>

## FToolPresetEditorStyle::Shutdown

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.h, строка 14 · prototype

```
void FToolPresetEditorStyle::Shutdown()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 41](symbols-0333.md#sym-332352)

<a id="sym-332366"></a>

## FToolPresetEditorStyle::Get

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.h, строка 16 · prototype

```
TSharedPtr<class ISlateStyle> FToolPresetEditorStyle::Get()
```

[Разбор связанной реализации](symbols-0333.md#sym-332359)

<a id="sym-332367"></a>

## FToolPresetEditorStyle::GetStyleSetName

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.h, строка 18 · prototype

```
FName FToolPresetEditorStyle::GetStyleSetName()
```

[Разбор связанной реализации](symbols-0333.md#sym-332360)

<a id="sym-332368"></a>

## FToolPresetEditorStyle::GetBrush

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.h, строка 21 · prototype

```
const FSlateBrush * FToolPresetEditorStyle::GetBrush(FName PropertyName,const ANSICHAR * Specifier=nullptr)
```

[Разбор связанной реализации](symbols-0333.md#sym-332361)

Комментарий исходника

```
use to access icons defined by the style set by name, eg GetBrush("BrushFalloffIcons.Smooth")
```

<a id="sym-332369"></a>

## FToolPresetEditorStyle::InContent

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetEditorStyle.h, строка 24 · prototype

```
FString FToolPresetEditorStyle::InContent(const FString & RelativePath,const ANSICHAR * Extension)
```

[Разбор связанной реализации](symbols-0333.md#sym-332358)

<a id="sym-332370"></a>

## UToolPresetUserSettings::Initialize

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetSettings.cpp, строка 11 · function

```
void UToolPresetUserSettings::Initialize()
```

AST · строки 11–18

```
13 Если (Instance == nullptr)
15   Записывает в Instance значение NewObject<UToolPresetUserSettings>()
16   Вызывает Instance->AddToRoot()
```

<a id="sym-332371"></a>

## UToolPresetUserSettings::Get

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/ToolPresetSettings.cpp, строка 20 · function

```
UToolPresetUserSettings * UToolPresetUserSettings::Get()
```

AST · строки 20–23

```
22 Возвращает Instance
```

<a id="sym-332372"></a>

## UE::ToolPresetEditor::Private::GetObjectsOfClass

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 52 · function

```
void UE::ToolPresetEditor::Private::GetObjectsOfClass(TArray<FSoftObjectPath> & OutArray)
```

AST · строки 52–74

```
54 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry");
55 Объявляет — TArray<FAssetData> AssetData;
57 Объявляет — FARFilter Filter;
58 Вызывает Filter.ClassPaths.Add(AssetType::StaticClass()->GetClassPathName())
59 Вызывает Filter.PackagePaths.Add(FName("/ToolPresets"))
60 Записывает в Filter.bRecursiveClasses значение false
61 Записывает в Filter.bRecursivePaths значение true
62 Записывает в Filter.bIncludeOnlyOnDiskAssets значение false
64 Вызывает AssetRegistryModule.Get().GetAssets(Filter, AssetData)
66 Цикл — for (int i = 0; i < AssetData.Num(); i++)
68   Объявляет — AssetType* Object = Cast<AssetType>(AssetData[i].GetAsset());
69   Если (Object)
71     Вызывает OutArray.Add(Object->GetPathName())
```

<a id="sym-332373"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 87 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::SLATE_BEGIN_ARGS(SCollectionTableRow)
```

AST · строки 87–87

```
87 Пустое тело функции.
```

<a id="sym-332374"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::SLATE_ARGUMENT

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 88 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::SLATE_ARGUMENT(TSharedPtr<SToolPresetManager::FToolPresetViewEntry>,ViewEntry)
```

Границы Ctags · строки 88–106

```
96 Объявляет — FTableRowArgs Args = FTableRowArgs() .Style(&FAppStyle::Get().GetWidgetStyle<FTableRowStyle>("TableView.Row")) .ExpanderStyleSet(& FCoreStyle::Get());
100 Записывает в ViewEntry значение InArgs._ViewEntry
101 Записывает в OnCollectionEnabledCheckboxChanged значение InArgs._OnCollectionEnabledCheckboxChanged
102 Записывает в OnCollectionRenameStarted значение InArgs._OnCollectionRenameStarted
103 Записывает в OnCollectionRenameEnded значение InArgs._OnCollectionRenameEnded
105 Вызывает STableRow<ItemType>::Construct(Args, InOwnerTableView)
```

<a id="sym-332375"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 109 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 109–235

```
111 Записывает в STableRow<ItemType>::Content значение InContent
113 Объявляет — TSharedPtr<class ITableRow> ThisTableRow = this->SharedThis(this);
115 Если (InOwnerTableMode == ETableViewMode::Tree)
119   Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SAssignNew(EnabledWidget, SCheckBox) .Visibility_Lambda([this]() { return ViewEntry->EntryType == EEntryType::Collection ? EVisibility::Visible : EVisibility::Collapsed; }) .IsChecked_Lambda([this]() { return ViewEntry->bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked; }) .OnCheckStateChanged_Lambda([this](ECheckBoxState State) { if (OnCollectionEnabledCheckboxChanged.IsBound()) { OnCollectionEnabledCheckboxChanged.Execute(ViewEntry, State); } }) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SAssignNew(STableRow< ItemType>::ExpanderArrowWidget, SExpanderArrow, ThisTableRow) .StyleSet(STableRow< ItemType>::ExpanderStyleSet) .ShouldDrawWires(false) ] + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f) [ SNew(SImage) .Visibility_Lambda([this]() { return ViewEntry->EntryType == EEntryType::Tool ? EVisibility::Visible : EVisibility::Collapsed; }) .Image(&ViewEntry->EntryIcon) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() [ SNew(STextBlock) .Text(ViewEntry->EntryLabel) .Visibility_Lambda([this]() { return ViewEntry->bIsRenaming ? EVisibility::Collapsed : EVisibility::Visible; }) .Font_Lambda([this]() { return FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText").Font; }) ] + SHorizontalBox::Slot() [ SAssignNew(CollectionRenameBox, SEditableTextBox) .Text(ViewEntry->EntryLabel) .Visibility_Lambda([this]() { if (!bIsEntryBeingRenamed && ViewEntry->bIsRenaming) { OnCollectionRenameStarted.ExecuteIfBound(ViewEntry, CollectionRenameBox); } bIsEntryBeingRenamed = ViewEntry->bIsRenaming; return ViewEntry->bIsRenaming ? EVisibility::Visible : EVisibility::Collapsed; }) .OnTextCommitted_Lambda([this](const FText & NewText, ETextCommit::Type CommitStatus) { OnCollectionRenameEnded.ExecuteIfBound(ViewEntry, NewText); }) .Font_Lambda([this]() { return FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText").Font; }) ] ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .Padding(5.0f) [ SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda([this]() { return FText::AsNumber(ViewEntry->Count); })) ] ]
```

<a id="sym-332376"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0102

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 130 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0102()
```

Лямбда AST · строки 130–132

```
129 Захват лямбды — [this]
131 Возвращает ViewEntry->EntryType == EEntryType::Collection ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-332377"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0202

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 134 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0202()
```

Лямбда AST · строки 134–136

```
133 Захват лямбды — [this]
135 Возвращает ViewEntry->bEnabled ? ECheckBoxState::Checked : ECheckBoxState::Unchecked
```

<a id="sym-332378"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0302

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 138 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0302(ECheckBoxState State)
```

Лямбда AST · строки 138–143

```
137 Захват лямбды — [this]
139 Если (OnCollectionEnabledCheckboxChanged.IsBound())
141   Вызывает OnCollectionEnabledCheckboxChanged.Execute(ViewEntry, State)
```

<a id="sym-332379"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0402

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 163 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0402()
```

Лямбда AST · строки 163–165

```
162 Захват лямбды — [this]
164 Возвращает ViewEntry->EntryType == EEntryType::Tool ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-332380"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0502

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 180 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0502()
```

Лямбда AST · строки 180–182

```
179 Захват лямбды — [this]
181 Возвращает ViewEntry->bIsRenaming ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-332381"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0602

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 184 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0602()
```

Лямбда AST · строки 184–186

```
183 Захват лямбды — [this]
185 Возвращает FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText").Font
```

<a id="sym-332382"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0702

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 195 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0702()
```

Лямбда AST · строки 195–202

```
194 Захват лямбды — [this]
196 Если (!bIsEntryBeingRenamed && ViewEntry->bIsRenaming)
198   Вызывает OnCollectionRenameStarted.ExecuteIfBound(ViewEntry, CollectionRenameBox)
200 Записывает в bIsEntryBeingRenamed значение ViewEntry->bIsRenaming
201 Возвращает ViewEntry->bIsRenaming ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-332383"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0802

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 204 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0802(const FText & NewText, ETextCommit::Type CommitStatus)
```

Лямбда AST · строки 204–206

```
203 Захват лямбды — [this]
205 Вызывает OnCollectionRenameEnded.ExecuteIfBound(ViewEntry, NewText)
```

<a id="sym-332384"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0902

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 208 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0902()
```

Лямбда AST · строки 208–210

```
207 Захват лямбды — [this]
209 Возвращает FCoreStyle::Get().GetWidgetStyle<FTextBlockStyle>("NormalText").Font
```

<a id="sym-332385"></a>

## UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0a02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 229 · function

```
UE::ToolPresetEditor::Private::SCollectionTableRow::ConstructChildren::__anon55cdc38d0a02()
```

Лямбда AST · строки 229–231

```
228 Захват лямбды — [this]
230 Возвращает FText::AsNumber(ViewEntry->Count)
```

<a id="sym-332386"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::SLATE_BEGIN_ARGS

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 258 · function

```
UE::ToolPresetEditor::Private::SToolPresetTableRow::SLATE_BEGIN_ARGS(SToolPresetTableRow)
```

AST · строки 258–258

```
258 Пустое тело функции.
```

<a id="sym-332387"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::SLATE_ARGUMENT

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 259 · function

```
UE::ToolPresetEditor::Private::SToolPresetTableRow::SLATE_ARGUMENT(TSharedPtr<SToolPresetManager::FToolPresetViewEntry>,ViewEntry)
```

Границы Ctags с фрагментами · строки 259–272

```
265 Объявляет — typename FSuperRowType::FArguments Args = typename FSuperRowType::FArguments() .ExpanderStyleSet(&FCoreStyle::Get());
268 Записывает в OnPresetDeleted значение InArgs._OnPresetDeleted
269 Записывает в ViewEntry значение InArgs._ViewEntry
271 Вызывает SMultiColumnTableRow<ItemType>::Construct(Args, InOwnerTableView)
```

<a id="sym-332388"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::ConstructChildren

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 275 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void UE::ToolPresetEditor::Private::SToolPresetTableRow::ConstructChildren(ETableViewMode::Type InOwnerTableMode,const TAttribute<FMargin> & InPadding,const TSharedRef<SWidget> & InContent)
```

AST · строки 275–338

```
277 Записывает в STableRow<ItemType>::Content значение InContent
279 Объявляет — TSharedPtr<class ITableRow> ThisTableRow = this->SharedThis(this);
281 Если (ViewEntry->EntryType == EEntryType::Tool)
283   Операция — this->ChildSlot [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .Padding(5.0f) [ SNew(SImage) .Visibility_Lambda([this]() { return ViewEntry->EntryType == EEntryType::Tool ? EVisibility::Visible : EVisibility::Collapsed; }) .Image(&ViewEntry->EntryIcon) ] + SHorizontalBox::Slot() .FillWidth(1) .Padding(5.0f) [ SNew(STextBlock) .Text(ViewEntry->EntryLabel) ] + SHorizontalBox::Slot() .AutoWidth() [ SNew(SSpacer) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(EHorizontalAlignment::HAlign_Right) .Padding(5.0f) [ SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda([this]() { return FText::AsNumber(ViewEntry->Count); })) ] ]
327 Иначе
329   Вызывает ensure(ViewEntry->EntryType == EEntryType::Preset)
331   Операция — this->ChildSlot .Padding(InPadding) [ InContent ]
```

<a id="sym-332389"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::ConstructChildren::__anon55cdc38d0b02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 293 · function

```
UE::ToolPresetEditor::Private::SToolPresetTableRow::ConstructChildren::__anon55cdc38d0b02()
```

Лямбда AST · строки 293–295

```
292 Захват лямбды — [this]
294 Возвращает ViewEntry->EntryType == EEntryType::Tool ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-332390"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::ConstructChildren::__anon55cdc38d0c02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 321 · function

```
UE::ToolPresetEditor::Private::SToolPresetTableRow::ConstructChildren::__anon55cdc38d0c02()
```

Лямбда AST · строки 321–323

```
320 Захват лямбды — [this]
322 Возвращает FText::AsNumber(ViewEntry->Count)
```

<a id="sym-332391"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 340 · function

```
TSharedRef<SWidget> UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn(const FName & InColumnName)
```

AST · строки 340–397

```
342 Если (InColumnName == "Label")
344   Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda([this]() { return FText::FromString(ViewEntry->PresetLabel); })) ]
356 Иначе
356   Если (InColumnName == "Tooltip")
358     Возвращает SNew(SHorizontalBox) + SHorizontalBox::Slot() .VAlign(VAlign_Center) .Padding(FMargin(4.0f, 0.0f)) [ SNew(STextBlock) .Text(TAttribute<FText>::CreateLambda([this]() { return FText::FromString(ViewEntry->PresetTooltip); })) ]
370   Иначе
370     Если (InColumnName == "Tool")
372       Возвращает SNew(SBox) .VAlign(VAlign_Center) .Padding(FMargin(5.0f, 5.0f)) [ SNew(SImage) .Image(&ViewEntry->EntryIcon) .DesiredSizeOverride(FVector2D(16, 16)) ]
381     Иначе
381       Если (InColumnName == "Delete")
383         Возвращает SNew(SNegativeActionButton) .Icon(FAppStyle::GetBrush("Icons.Delete")) .OnClicked_Lambda([this]() { OnPresetDeleted.ExecuteIfBound(ViewEntry); return FReply::Handled(); }) .Visibility_Lambda([this]() { return this->IsHovered() ? EVisibility::Visible : EVisibility::Hidden; })
395 Возвращает SNullWidget::NullWidget
```

<a id="sym-332392"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn::__anon55cdc38d0d02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 351 · function

```
UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn::__anon55cdc38d0d02()
```

Лямбда AST · строки 351–353

```
350 Захват лямбды — [this]
352 Возвращает FText::FromString(ViewEntry->PresetLabel)
```

<a id="sym-332393"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn::__anon55cdc38d0e02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 365 · function

```
UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn::__anon55cdc38d0e02()
```

Лямбда AST · строки 365–367

```
364 Захват лямбды — [this]
366 Возвращает FText::FromString(ViewEntry->PresetTooltip)
```

<a id="sym-332394"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn::__anon55cdc38d0f02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 386 · function

```
UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn::__anon55cdc38d0f02()
```

Лямбда AST · строки 386–388

```
385 Захват лямбды — [this]
387 Вызывает OnPresetDeleted.ExecuteIfBound(ViewEntry)
387 Возвращает FReply::Handled()
```

<a id="sym-332395"></a>

## UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn::__anon55cdc38d1002

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 390 · function

```
UE::ToolPresetEditor::Private::SToolPresetTableRow::GenerateWidgetForColumn::__anon55cdc38d1002()
```

Лямбда AST · строки 390–392

```
389 Захват лямбды — [this]
391 Возвращает this->IsHovered() ? EVisibility::Visible : EVisibility::Hidden
```

<a id="sym-332396"></a>

## SToolPresetManager::Construct

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 413 · function

```
BEGIN_SLATE_FUNCTION_BUILD_OPTIMIZATION void SToolPresetManager::Construct(const FArguments & InArgs)
```

AST · строки 413–885

```
415 Вызывает UToolPresetUserSettings::Initialize()
416 Вызывает BindCommands()
418 Записывает в UserSettings значение UToolPresetUserSettings::Get()
419 Если (UserSettings.IsValid())
421   Вызывает UserSettings->LoadEditorConfig()
424 Операция — ChildSlot [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0) //.AutoHeight() [ SAssignNew(Splitter, SSplitter) .Orientation(EOrientation::Orient_Horizontal) + SSplitter::Slot() .Value(0.4f) .Resizable(false) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(&FAppStyle::Get().GetWidgetStyle<FTableColumnHeaderStyle>("TableView.Header.Column").NormalBrush) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SAssignNew(UserCollectionsExpander, SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder" ) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod( EButtonClickMethod::MouseDown ) .OnClicked_Lambda([this]() { bAreUserCollectionsExpanded = !bAreUserCollectionsExpanded; return FReply::Handled(); }) .ContentPadding(0.f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew(SImage) .Image( this, &SToolPresetManager::GetUserCollectionsExpanderImage ) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) ] ] + SHorizontalBox::Slot() .FillWidth(1.0) .Padding(5.0f, 5.0f, 5.0f, 5.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("UserPresetLabels", "User Preset Collections")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 13, "Bold")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(16.0f, 8.0f, 8.0f, 8.0f) [ SAssignNew(AddUserPresetButton, SPositiveActionButton) .ToolTipText(LOCTEXT("AddUserPresetCollection", "Add User Preset Collection")) .Icon(FAppStyle::GetBrush("Icons.Plus")) .OnClicked_Lambda([this]() { AddNewUserPresetCollection(); return FReply::Handled(); }) ] ] ] + SVerticalBox::Slot() .AutoHeight() [ SAssignNew(EditorPresetCollectionTreeView, STreeView<TSharedPtr<FToolPresetViewEntry> >) .TreeItemsSource(&EditorCollectionsDataList) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SToolPresetManager::HandleTreeGenerateRow) .OnGetChildren(this, &SToolPresetManager::HandleTreeGetChildren) .OnSelectionChanged(this, &SToolPresetManager::HandleEditorTreeSelectionChanged) .Visibility_Lambda([this]() { return bAreUserCollectionsExpanded ? EVisibility::Visible : EVisibility::Collapsed; }) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column("Collection") .FixedWidth(150.0f) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("ToolPresetManagerCollectionTitleHeader", "Collection")) ] ) ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(UserPresetCollectionTreeView, STreeView<TSharedPtr<FToolPresetViewEntry> >) .TreeItemsSource(&UserCollectionsDataList) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SToolPresetManager::HandleTreeGenerateRow) .OnGetChildren(this, &SToolPresetManager::HandleTreeGetChildren) .OnSelectionChanged(this, &SToolPresetManager::HandleUserTreeSelectionChanged) .OnContextMenuOpening(this, &SToolPresetManager::OnGetCollectionContextMenuContent) .Visibility_Lambda([this]() { return bAreUserCollectionsExpanded ? EVisibility::Visible : EVisibility::Collapsed; }) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column("Collection") .FixedWidth(150.0f) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("ToolPresetManagerCollectionTitleHeader", "Collection")) ] ) ] + SVerticalBox::Slot() .AutoHeight() [ SNew(SBorder) .BorderImage(&FAppStyle::Get().GetWidgetStyle<FTableColumnHeaderStyle>("TableView.Header.Column").NormalBrush) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Fill) [ SAssignNew(ProjectCollectionsExpander, SButton) .ButtonStyle(FCoreStyle::Get(), "NoBorder" ) .VAlign(VAlign_Center) .HAlign(HAlign_Center) .ClickMethod( EButtonClickMethod::MouseDown ) .OnClicked_Lambda([this]() { bAreProjectCollectionsExpanded = !bAreProjectCollectionsExpanded; return FReply::Handled(); }) .ContentPadding(0.f) .ForegroundColor( FSlateColor::UseForeground() ) .IsFocusable( false ) [ SNew(SImage) .Image( this, &SToolPresetManager::GetProjectCollectionsExpanderImage ) .ColorAndOpacity( FSlateColor::UseSubduedForeground() ) ] ] + SHorizontalBox::Slot() .FillWidth(1.0) .Padding(5.0f, 5.0f, 5.0f, 5.0f) .HAlign(HAlign_Left) .VAlign(VAlign_Center) [ SNew(STextBlock) .Text(LOCTEXT("ProjectPresetLabels", "Project Preset Collections")) .Font(FSlateFontInfo(FCoreStyle::GetDefaultFont(), 13, "Bold")) ] + SHorizontalBox::Slot() .AutoWidth() .HAlign(HAlign_Right) .VAlign(VAlign_Center) .Padding(16.0f, 8.0f, 8.0f, 8.0f) [ SNew(SSimpleButton) .ToolTipText(LOCTEXT("OpenProjectSettingsPresets", "Open Project Settings for Presets")) .Icon(FAppStyle::GetBrush("Icons.Settings")) .OnClicked_Lambda([this]() { if (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings")) { SettingsModule->ShowViewer("Project", "Plugins", "Interactive Tool Presets"); } return FReply::Handled(); }) ] ] ] + SVerticalBox::Slot() .FillHeight(1.0f) [ SNew(SVerticalBox) .Visibility_Lambda([this]() { return bAreProjectCollectionsExpanded ? EVisibility::Visible : EVisibility::Collapsed; }) + SVerticalBox::Slot() .FillHeight(1.0f) [ SAssignNew(ProjectPresetCollectionTreeView, STreeView<TSharedPtr<FToolPresetViewEntry> >) .Visibility(this, &SToolPresetManager::ProjectPresetCollectionsVisibility) .TreeItemsSource(&ProjectCollectionsDataList) .SelectionMode(ESelectionMode::Single) .OnGenerateRow(this, &SToolPresetManager::HandleTreeGenerateRow) .OnGetChildren(this, &SToolPresetManager::HandleTreeGetChildren) .OnSelectionChanged(this, &SToolPresetManager::HandleTreeSelectionChanged) .OnContextMenuOpening(this, &SToolPresetManager::OnGetCollectionContextMenuContent) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Collapsed) + SHeaderRow::Column("Collection") .FixedWidth(150.0f) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("ToolPresetManagerCollectionTitleHeader", "Collection")) ] ) ] + SVerticalBox::Slot() .AutoHeight() .HAlign(HAlign_Center) .Padding(5.0f) [ SNew(STextBlock) .WrapTextAt(150.0f) .Visibility_Lambda([this]() { return ProjectPresetCollectionsVisibility() == EVisibility::Visible ? EVisibility::Collapsed : EVisibility::Visible; }) .Text(LOCTEXT("ProjectPresetsNotLoadedLabel", "Manage Project Preset Collections in Project Settings")) .Justification(ETextJustify::Center) .Font(FAppStyle::GetFontStyle("NormalFontItalic")) ] ] ] + SSplitter::Slot() [ SNew(SVerticalBox) + SVerticalBox::Slot() .FillHeight(1.0) [ SNew(SOverlay) + SOverlay::Slot() .ZOrder(1) [ SAssignNew(PresetListView, SListView<TSharedPtr<FToolPresetViewEntry>>) .ListItemsSource(&PresetDataList) .SelectionMode(ESelectionMode::SingleToggle) .OnGenerateRow(this, &SToolPresetManager::HandleListGenerateRow) .OnSelectionChanged(this, &SToolPresetManager::HandleListSelectionChanged) .OnContextMenuOpening(this, &SToolPresetManager::OnGetPresetContextMenuContent) .HeaderRow ( SNew(SHeaderRow) .Visibility(EVisibility::Visible) + SHeaderRow::Column("Tool") .FixedWidth(30.0f) .HeaderContentPadding(FMargin(5.0f, 5.0f)) .HAlignHeader(EHorizontalAlignment::HAlign_Center) .VAlignHeader(EVerticalAlignment::VAlign_Center) .HAlignCell(EHorizontalAlignment::HAlign_Center) .HeaderContent() [ SNew(SImage) .Image(FToolPresetEditorStyle::Get()->GetBrush("ManagerIcons.Tools")) .DesiredSizeOverride(FVector2D(20, 20)) ] + SHeaderRow::Column("Label") .FillWidth(80.0f) .HeaderContentPadding(FMargin(5.0f, 5.0f)) .HAlignHeader(EHorizontalAlignment::HAlign_Left) .VAlignHeader(EVerticalAlignment::VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("ToolPresetManagerPresetLabelHeader", "Label")) ] + SHeaderRow::Column("Tooltip") .FillWidth(80.0f) .HAlignHeader(EHorizontalAlignment::HAlign_Left) .VAlignHeader(EVerticalAlignment::VAlign_Center) .HeaderContent() [ SNew(STextBlock) .Text(LOCTEXT("ToolPresetManagerPresetTooltipHeader", "Tooltip")) ] ) ] + SOverlay::Slot() .HAlign(HAlign_Center) .VAlign(VAlign_Center) .ZOrder(2) [ SNew(STextBlock) .WrapTextAt(150.0f) .Visibility_Lambda([this]() { return bHasPresetsInCollection ? EVisibility::Collapsed : EVisibility::Visible; }) .Text(LOCTEXT("NoPresetsAvailableLabel", "Add New Presets from any Modeling Tool")) .Justification(ETextJustify::Center) .Font(FAppStyle::GetFontStyle("NormalFontItalic")) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SVerticalBox) + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5.0f) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("ToolPresetLabelEditLabel", "Label")) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5.0f) [ SNew(SEditableTextBox) .IsEnabled(this, &SToolPresetManager::EditAreaEnabled) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text_Lambda([this]() { if (ActivePresetToEdit) { return FText::FromString(ActivePresetToEdit->PresetLabel); } return FText::GetEmpty(); }) .OnTextChanged_Lambda([this](const FText& NewText) { if (ActivePresetToEdit) { // Cap the number of characters sent out of the text box, so we don't overflow menus and tooltips
											ActivePresetToEdit->PresetLabel = NewText.ToString().Left(255);
										}
									})
									.OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type CommitStatus)
									{
										if (ActivePresetToEdit)
										{
											// Cap the number of characters sent out of the text box, so we don't overflow menus and tooltips SetPresetLabel(ActivePresetToEdit, FText::FromString(NewText.ToString().Left(255))); } }) ] ] + SVerticalBox::Slot() .AutoHeight() .Padding(5.0f) [ SNew(SHorizontalBox) + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5.0f) .HAlign(EHorizontalAlignment::HAlign_Left) [ SNew(STextBlock) .Text(LOCTEXT("ToolPresetTooltipEditLabel", "Tooltip")) ] + SHorizontalBox::Slot() .FillWidth(1.f) .Padding(5.0f) [ SNew(SBox) .MinDesiredHeight(44.f) .MaxDesiredHeight(44.0f) [ SNew(SMultiLineEditableTextBox) .IsEnabled(this, &SToolPresetManager::EditAreaEnabled) .AllowMultiLine(false) .AutoWrapText(true) .WrappingPolicy(ETextWrappingPolicy::DefaultWrapping) .OverflowPolicy(ETextOverflowPolicy::Ellipsis) .Text_Lambda([this]() { if (ActivePresetToEdit) { return FText::FromString(ActivePresetToEdit->PresetTooltip); } return FText::GetEmpty(); }) .OnTextChanged_Lambda([this](const FText& NewText) { if (ActivePresetToEdit) { // Cap the number of characters sent out of the text box, so we don't overflow menus and tooltips
												ActivePresetToEdit->PresetTooltip = NewText.ToString().Left(2048);
											}
										})
										.OnTextCommitted_Lambda([this](const FText& NewText, ETextCommit::Type CommitStatus)
										{
											if (ActivePresetToEdit)
											{
												// Cap the number of characters sent out of the text box, so we don't overflow menus and tooltips SetPresetTooltip(ActivePresetToEdit, FText::FromString(NewText.ToString().Left(2048))); } }) ] ] ] ] ] ] ]
875 Вызывает RegeneratePresetTrees()
876 Если (UserCollectionsDataList.Num() == 0)
878   Записывает в bAreUserCollectionsExpanded значение false
880 Если (ProjectCollectionsDataList.Num() == 0)
882   Записывает в bAreProjectCollectionsExpanded значение false
```

<a id="sym-332397"></a>

## SToolPresetManager::Construct::__anon55cdc38d1102

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 460 · function

```
SToolPresetManager::Construct::__anon55cdc38d1102()
```

Лямбда AST · строки 460–462

```
459 Захват лямбды — [this]
461 Записывает в bAreUserCollectionsExpanded значение !bAreUserCollectionsExpanded
461 Возвращает FReply::Handled()
```

<a id="sym-332398"></a>

## SToolPresetManager::Construct::__anon55cdc38d1202

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 495 · function

```
SToolPresetManager::Construct::__anon55cdc38d1202()
```

Лямбда AST · строки 495–497

```
494 Захват лямбды — [this]
496 Вызывает AddNewUserPresetCollection()
496 Возвращает FReply::Handled()
```

<a id="sym-332399"></a>

## SToolPresetManager::Construct::__anon55cdc38d1302

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 513 · function

```
SToolPresetManager::Construct::__anon55cdc38d1302()
```

Лямбда AST · строки 513–515

```
512 Захват лямбды — [this]
514 Возвращает bAreUserCollectionsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-332400"></a>

## SToolPresetManager::Construct::__anon55cdc38d1402

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 545 · function

```
SToolPresetManager::Construct::__anon55cdc38d1402()
```

Лямбда AST · строки 545–547

```
544 Захват лямбды — [this]
546 Возвращает bAreUserCollectionsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-332401"></a>

## SToolPresetManager::Construct::__anon55cdc38d1502

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 583 · function

```
SToolPresetManager::Construct::__anon55cdc38d1502()
```

Лямбда AST · строки 583–585

```
582 Захват лямбды — [this]
584 Записывает в bAreProjectCollectionsExpanded значение !bAreProjectCollectionsExpanded
584 Возвращает FReply::Handled()
```

<a id="sym-332402"></a>

## SToolPresetManager::Construct::__anon55cdc38d1602

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 617 · function

```
SToolPresetManager::Construct::__anon55cdc38d1602()
```

Лямбда AST · строки 617–623

```
616 Захват лямбды — [this]
618 Если (ISettingsModule* SettingsModule = FModuleManager::GetModulePtr<ISettingsModule>("Settings"))
620   Вызывает SettingsModule->ShowViewer("Project", "Plugins", "Interactive Tool Presets")
622 Возвращает FReply::Handled()
```

<a id="sym-332403"></a>

## SToolPresetManager::Construct::__anon55cdc38d1702

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 634 · function

```
SToolPresetManager::Construct::__anon55cdc38d1702()
```

Лямбда AST · строки 634–636

```
633 Захват лямбды — [this]
635 Возвращает bAreProjectCollectionsExpanded ? EVisibility::Visible : EVisibility::Collapsed
```

<a id="sym-332404"></a>

## SToolPresetManager::Construct::__anon55cdc38d1802

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 675 · function

```
SToolPresetManager::Construct::__anon55cdc38d1802()
```

Лямбда AST · строки 675–677

```
674 Захват лямбды — [this]
676 Возвращает ProjectPresetCollectionsVisibility() == EVisibility::Visible ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-332405"></a>

## SToolPresetManager::Construct::__anon55cdc38d1902

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 756 · function

```
SToolPresetManager::Construct::__anon55cdc38d1902()
```

Лямбда AST · строки 756–758

```
755 Захват лямбды — [this]
757 Возвращает bHasPresetsInCollection ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-332406"></a>

## SToolPresetManager::Construct::__anon55cdc38d1a02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 791 · function

```
SToolPresetManager::Construct::__anon55cdc38d1a02()
```

Лямбда AST · строки 791–797

```
790 Захват лямбды — [this]
792 Если (ActivePresetToEdit)
794   Возвращает FText::FromString(ActivePresetToEdit->PresetLabel)
796 Возвращает FText::GetEmpty()
```

<a id="sym-332407"></a>

## SToolPresetManager::Construct::__anon55cdc38d1b02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 799 · function

```
SToolPresetManager::Construct::__anon55cdc38d1b02(const FText& NewText)
```

Лямбда AST · строки 799–805

```
798 Захват лямбды — [this]
800 Если (ActivePresetToEdit)
803   Записывает в ActivePresetToEdit->PresetLabel значение NewText.ToString().Left(255)
```

<a id="sym-332408"></a>

## SToolPresetManager::Construct::__anon55cdc38d1c02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 807 · function

```
SToolPresetManager::Construct::__anon55cdc38d1c02(const FText& NewText, ETextCommit::Type CommitStatus)
```

Лямбда AST · строки 807–813

```
806 Захват лямбды — [this]
808 Если (ActivePresetToEdit)
811   Вызывает SetPresetLabel(ActivePresetToEdit, FText::FromString(NewText.ToString().Left(255)))
```

<a id="sym-332409"></a>

## SToolPresetManager::Construct::__anon55cdc38d1d02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 844 · function

```
SToolPresetManager::Construct::__anon55cdc38d1d02()
```

Лямбда AST · строки 844–850

```
843 Захват лямбды — [this]
845 Если (ActivePresetToEdit)
847   Возвращает FText::FromString(ActivePresetToEdit->PresetTooltip)
849 Возвращает FText::GetEmpty()
```

<a id="sym-332410"></a>

## SToolPresetManager::Construct::__anon55cdc38d1e02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 852 · function

```
SToolPresetManager::Construct::__anon55cdc38d1e02(const FText& NewText)
```

Лямбда AST · строки 852–858

```
851 Захват лямбды — [this]
853 Если (ActivePresetToEdit)
856   Записывает в ActivePresetToEdit->PresetTooltip значение NewText.ToString().Left(2048)
```

<a id="sym-332411"></a>

## SToolPresetManager::Construct::__anon55cdc38d1f02

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 860 · function

```
SToolPresetManager::Construct::__anon55cdc38d1f02(const FText& NewText, ETextCommit::Type CommitStatus)
```

Лямбда AST · строки 860–866

```
859 Захват лямбды — [this]
861 Если (ActivePresetToEdit)
864   Вызывает SetPresetTooltip(ActivePresetToEdit, FText::FromString(NewText.ToString().Left(2048)))
```

<a id="sym-332412"></a>

## SToolPresetManager::~SToolPresetManager

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 888 · function

```
END_SLATE_FUNCTION_BUILD_OPTIMIZATION SToolPresetManager::~SToolPresetManager()
```

AST · строки 888–890

```
889 Пустое тело функции.
```

<a id="sym-332413"></a>

## SToolPresetManager::Tick

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 892 · function

```
void SToolPresetManager::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

Передаёт управление RegeneratePresetTrees без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 892–895

```
894 Вызывает RegeneratePresetTrees()
```

<a id="sym-332414"></a>

## SToolPresetManager::RegeneratePresetTrees

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 897 · function

```
void SToolPresetManager::RegeneratePresetTrees()
```

AST · строки 897–1033

```
899 Если (!ensure(UserSettings.IsValid()))
901   Завершает вызов без значения
904 Объявляет — const UToolPresetProjectSettings* ProjectSettings = GetDefault<UToolPresetProjectSettings>();
905 Объявляет — TArray<FSoftObjectPath> AvailablePresetCollections = ProjectSettings->LoadedPresetCollections.Array();
906 Объявляет — TArray<FSoftObjectPath> AvailableUserPresetCollections;
907 Вызывает UE::ToolPresetEditor::Private::GetObjectsOfClass<UInteractiveToolsPresetCollectionAsset>(AvailableUserPresetCollections)
909 Записывает в TotalPresetCount значение 0
911 Объявляет — auto GenerateSubTree = [this](UInteractiveToolsPresetCollectionAsset* PresetCollection, TSharedPtr<FToolPresetViewEntry> RootEntry) { TMap<FString, FInteractiveToolPresetStore >::TIterator ToolNameIter = PresetCollection->PerToolPresets.CreateIterator(); for (; (bool)ToolNameIter; ++ToolNameIter) { int32 ToolCount = 0; for (int32 PresetIndex = 0; PresetIndex < ToolNameIter.Value().NamedPresets.Num(); ++PresetIndex) { ToolCount += ToolNameIter.Value().NamedPresets[PresetIndex].IsValid() ? 1 : 0; } if (ToolCount) { RootEntry->Children.Add(MakeShared<FToolPresetViewEntry>( ToolNameIter.Value().ToolLabel, ToolNameIter.Value().ToolIcon, RootEntry->CollectionPath, ToolNameIter.Key(), ToolCount)); RootEntry->Children.Last()->Parent = RootEntry; RootEntry->Count += ToolCount; TotalPresetCount += ToolCount; } } };
937 Объявляет — auto GenerateTreeEntries = [this, &GenerateSubTree](TObjectPtr<UInteractiveToolsPresetCollectionAsset> DefaultCollection, TArray<FSoftObjectPath>* AssetList, TArray< TSharedPtr< FToolPresetViewEntry > >& TreeList, TSharedPtr<STreeView<TSharedPtr<FToolPresetViewEntry> > >& TreeView) { bool bTreeNeedsRefresh = false; TArray< TSharedPtr< FToolPresetViewEntry > > TempTreeDataList; if (DefaultCollection) { TSharedPtr<FToolPresetViewEntry> CollectionEntry = MakeShared<FToolPresetViewEntry>( UserSettings->bDefaultCollectionEnabled, FSoftObjectPath(), DefaultCollection->CollectionLabel, 0); CollectionEntry->bIsDefaultCollection = true; GenerateSubTree(DefaultCollection, CollectionEntry); TempTreeDataList.Add(CollectionEntry); } if (AssetList) { AssetList->RemoveAll([](const FSoftObjectPath& Path) { return !Path.IsAsset(); }); for (const FSoftObjectPath& Path : *AssetList) { UInteractiveToolsPresetCollectionAsset* PresetCollection = nullptr; if (Path.IsAsset()) { PresetCollection = Cast<UInteractiveToolsPresetCollectionAsset>(Path.TryLoad()); } if (PresetCollection) { TSharedPtr<FToolPresetViewEntry> CollectionEntry = MakeShared<FToolPresetViewEntry>( UserSettings->EnabledPresetCollections.Contains(Path), Path, PresetCollection->CollectionLabel, 0); GenerateSubTree(PresetCollection, CollectionEntry); TempTreeDataList.Add(CollectionEntry); } } } if (TempTreeDataList.Num() != TreeList.Num()) { bTreeNeedsRefresh = true; } else { for (int32 CollectionIndex = 0; CollectionIndex < TreeList.Num(); ++CollectionIndex) { if (!(TreeList[CollectionIndex]->HasSameMetadata(*TempTreeDataList[CollectionIndex]))) { bTreeNeedsRefresh = true; } } } if (bTreeNeedsRefresh) { TreeList = TempTreeDataList; TreeView->RequestTreeRefresh(); bHasActiveCollection = false; } for (TSharedPtr<FToolPresetViewEntry>& Entry : TreeList) { Entry->bEnabled = UserSettings->EnabledPresetCollections.Contains(Entry->CollectionPath); if (Entry->bIsDefaultCollection) { Entry->bEnabled = UserSettings->bDefaultCollectionEnabled; } else { Entry->bEnabled = UserSettings->EnabledPresetCollections.Contains(Entry->CollectionPath); } } };
1022 Объявляет — UToolPresetAssetSubsystem* PresetAssetSubsystem = GEditor->GetEditorSubsystem<UToolPresetAssetSubsystem>();
1023 Объявляет — TObjectPtr<UInteractiveToolsPresetCollectionAsset> DefaultCollection = nullptr;
1024 Если (ensure(PresetAssetSubsystem))
1026   Записывает в DefaultCollection значение PresetAssetSubsystem->GetDefaultCollection()
1029 Вызывает GenerateTreeEntries(nullptr, &AvailablePresetCollections, ProjectCollectionsDataList, ProjectPresetCollectionTreeView)
1030 Вызывает GenerateTreeEntries(nullptr, &AvailableUserPresetCollections, UserCollectionsDataList, UserPresetCollectionTreeView)
1031 Вызывает GenerateTreeEntries(DefaultCollection, nullptr, EditorCollectionsDataList, EditorPresetCollectionTreeView)
```

<a id="sym-332415"></a>

## SToolPresetManager::RegeneratePresetTrees::__anon55cdc38d2002

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 912 · function

```
SToolPresetManager::RegeneratePresetTrees::__anon55cdc38d2002(UInteractiveToolsPresetCollectionAsset* PresetCollection, TSharedPtr<FToolPresetViewEntry> RootEntry)
```

Лямбда AST · строки 912–935

```
911 Захват лямбды — [this]
913 Объявляет — TMap<FString, FInteractiveToolPresetStore >::TIterator ToolNameIter = PresetCollection->PerToolPresets.CreateIterator();
914 Цикл — for (; (bool)ToolNameIter; ++ToolNameIter)
916   Объявляет — int32 ToolCount = 0;
917   Цикл — for (int32 PresetIndex = 0; PresetIndex < ToolNameIter.Value().NamedPresets.Num(); ++PresetIndex)
919     Обновляет ToolCount операцией += с ToolNameIter.Value().NamedPresets[PresetIndex].IsValid() ? 1 : 0
921   Если (ToolCount)
923     Вызывает RootEntry->Children.Add(MakeShared<FToolPresetViewEntry>( ToolNameIter.Value().ToolLabel, ToolNameIter.Value().ToolIcon, RootEntry->CollectionPath, ToolNameIter.Key(), ToolCount))
929     Записывает в RootEntry->Children.Last()->Parent значение RootEntry
930     Обновляет RootEntry->Count операцией += с ToolCount
931     Обновляет TotalPresetCount операцией += с ToolCount
```

<a id="sym-332416"></a>

## SToolPresetManager::RegeneratePresetTrees::__anon55cdc38d2102

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 941 · function

```
SToolPresetManager::RegeneratePresetTrees::__anon55cdc38d2102(TObjectPtr<UInteractiveToolsPresetCollectionAsset> DefaultCollection, TArray<FSoftObjectPath>* AssetList, TArray< TSharedPtr< FToolPresetViewEntry > >& TreeList, TSharedPtr<STreeView<TSharedPtr<FToolPresetViewEntry> > >& TreeView)
```

Лямбда AST · строки 941–1019

```
937 Захват лямбды — [this, &GenerateSubTree]
942 Объявляет — bool bTreeNeedsRefresh = false;
943 Объявляет — TArray< TSharedPtr< FToolPresetViewEntry > > TempTreeDataList;
945 Если (DefaultCollection)
947   Объявляет — TSharedPtr<FToolPresetViewEntry> CollectionEntry = MakeShared<FToolPresetViewEntry>( UserSettings->bDefaultCollectionEnabled, FSoftObjectPath(), DefaultCollection->CollectionLabel, 0);
952   Записывает в CollectionEntry->bIsDefaultCollection значение true
953   Вызывает GenerateSubTree(DefaultCollection, CollectionEntry)
954   Вызывает TempTreeDataList.Add(CollectionEntry)
957 Если (AssetList)
959   Вызывает AssetList->RemoveAll([](const FSoftObjectPath& Path) { return !Path.IsAsset(); })
964   Перебор — for (const FSoftObjectPath& Path : *AssetList)
966     Объявляет — UInteractiveToolsPresetCollectionAsset* PresetCollection = nullptr;
968     Если (Path.IsAsset())
970       Записывает в PresetCollection значение Cast<UInteractiveToolsPresetCollectionAsset>(Path.TryLoad())
972     Если (PresetCollection)
974       Объявляет — TSharedPtr<FToolPresetViewEntry> CollectionEntry = MakeShared<FToolPresetViewEntry>( UserSettings->EnabledPresetCollections.Contains(Path), Path, PresetCollection->CollectionLabel, 0);
979       Вызывает GenerateSubTree(PresetCollection, CollectionEntry)
980       Вызывает TempTreeDataList.Add(CollectionEntry)
985 Если (TempTreeDataList.Num() != TreeList.Num())
987   Записывает в bTreeNeedsRefresh значение true
989 Иначе
991   Цикл — for (int32 CollectionIndex = 0; CollectionIndex < TreeList.Num(); ++CollectionIndex)
993     Если (!(TreeList[CollectionIndex]->HasSameMetadata(*TempTreeDataList[CollectionIndex])))
995       Записывает в bTreeNeedsRefresh значение true
1000 Если (bTreeNeedsRefresh)
1002   Записывает в TreeList значение TempTreeDataList
1003   Вызывает TreeView->RequestTreeRefresh()
1004   Записывает в bHasActiveCollection значение false
1007 Перебор — for (TSharedPtr<FToolPresetViewEntry>& Entry : TreeList)
1009   Записывает в Entry->bEnabled значение UserSettings->EnabledPresetCollections.Contains(Entry->CollectionPath)
1010   Если (Entry->bIsDefaultCollection)
1012     Записывает в Entry->bEnabled значение UserSettings->bDefaultCollectionEnabled
1014   Иначе
1016     Записывает в Entry->bEnabled значение UserSettings->EnabledPresetCollections.Contains(Entry->CollectionPath)
```

<a id="sym-332417"></a>

## SToolPresetManager::RegeneratePresetTrees::__anon55cdc38d2102::__anon55cdc38d2202

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 960 · function

```
SToolPresetManager::RegeneratePresetTrees::__anon55cdc38d2102::__anon55cdc38d2202(const FSoftObjectPath& Path)
```

Лямбда AST · строки 960–962

```
959 Захват лямбды — []
961 Возвращает !Path.IsAsset()
```

<a id="sym-332418"></a>

## SToolPresetManager::GetTotalPresetCount

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1039 · function

```
int32 SToolPresetManager::GetTotalPresetCount() const
```

AST · строки 1039–1042

```
1041 Возвращает TotalPresetCount
```

<a id="sym-332419"></a>

## SToolPresetManager::HandleTreeGenerateRow

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1044 · function

```
TSharedRef<ITableRow> SToolPresetManager::HandleTreeGenerateRow(TSharedPtr<FToolPresetViewEntry> TreeEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1044–1051

```
1046 Возвращает SNew(UE::ToolPresetEditor::Private::SCollectionTableRow< TSharedPtr<FToolPresetViewEntry> >, OwnerTable) .ViewEntry(TreeEntry) .OnCollectionEnabledCheckboxChanged(this, &SToolPresetManager::SetCollectionEnabled) .OnCollectionRenameStarted(this, &SToolPresetManager::CollectionRenameStarted) .OnCollectionRenameEnded(this, &SToolPresetManager::CollectionRenameEnded)
```

<a id="sym-332420"></a>

## SToolPresetManager::HandleTreeGetChildren

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1053 · function

```
void SToolPresetManager::HandleTreeGetChildren(TSharedPtr<FToolPresetViewEntry> TreeEntry,TArray<TSharedPtr<FToolPresetViewEntry>> & ChildrenOut)
```

Выполняет присваивание ChildrenOut из TreeEntry->Children. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1053–1056

```
1055 Записывает в ChildrenOut значение TreeEntry->Children
```

<a id="sym-332421"></a>

## SToolPresetManager::GeneratePresetList

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1058 · function

```
void SToolPresetManager::GeneratePresetList(TSharedPtr<FToolPresetViewEntry> TreeEntry)
```

AST · строки 1058–1140

```
1060 Вызывает PresetDataList.Empty()
1061 Вызывает PresetListView->RequestListRefresh()
1062 Записывает в bHasActiveCollection значение false
1063 Записывает в ActivePresetToEdit значение nullptr
1064 Записывает в bHasPresetsInCollection значение false
1066 Если (!TreeEntry)
1068   Завершает вызов без значения
1071 Если (TreeEntry->EntryType == FToolPresetViewEntry::EEntryType::Collection || TreeEntry->EntryType == FToolPresetViewEntry::EEntryType::Tool)
1074   Объявляет — UInteractiveToolsPresetCollectionAsset* PresetCollection = GetCollectionFromEntry(TreeEntry);
1076   Если (PresetCollection)
1078     Если (TreeEntry->EntryType == FToolPresetViewEntry::EEntryType::Collection)
1080       Записывает в bHasActiveCollection значение true
1081       Записывает в bIsActiveCollectionEnabled значение TreeEntry->bEnabled
1082       Записывает в ActiveCollectionLabel значение TreeEntry->EntryLabel
1084       Объявляет — TMap<FString, FInteractiveToolPresetStore >::TIterator ToolNameIter = PresetCollection->PerToolPresets.CreateIterator();
1085       Цикл — for (; (bool)ToolNameIter; ++ToolNameIter)
1087         Объявляет — int32 ToolCount = ToolNameIter.Value().NamedPresets.Num();
1088         Цикл — for (int32 PresetIndex = 0; PresetIndex < ToolNameIter.Value().NamedPresets.Num(); ++PresetIndex)
1090           Если (ToolNameIter.Value().NamedPresets[PresetIndex].IsValid())
1092             Записывает в bHasPresetsInCollection значение true
1093             Вызывает PresetDataList.Add(MakeShared<FToolPresetViewEntry>( ToolNameIter.Key(), PresetIndex, ToolNameIter.Value().NamedPresets[PresetIndex].Label, ToolNameIter.Value().NamedPresets[PresetIndex].Tooltip, FText::FromString(ToolNameIter.Value().NamedPresets[PresetIndex].Label) ))
1100             Записывает в PresetDataList.Last()->Parent значение TreeEntry
1101             Записывает в PresetDataList.Last()->CollectionPath значение TreeEntry->CollectionPath
1102             Записывает в PresetDataList.Last()->EntryIcon значение ToolNameIter.Value().ToolIcon
1107     Иначе
1109       Записывает в bHasActiveCollection значение true
1110       Записывает в bIsActiveCollectionEnabled значение TreeEntry->Parent->bEnabled
1111       Записывает в ActiveCollectionLabel значение TreeEntry->Parent->EntryLabel
1113       Объявляет — const FInteractiveToolPresetStore* ToolData = PresetCollection->PerToolPresets.Find(TreeEntry->ToolName);
1114       Если (!ToolData)
1116         Завершает вызов без значения
1118       Объявляет — int32 ToolCount = ToolData->NamedPresets.Num();
1119       Цикл — for (int32 PresetIndex = 0; PresetIndex < ToolData->NamedPresets.Num(); ++PresetIndex)
1121         Если (ToolData->NamedPresets[PresetIndex].IsValid())
1123           Записывает в bHasPresetsInCollection значение true
1124           Вызывает PresetDataList.Add(MakeShared<FToolPresetViewEntry>( TreeEntry->ToolName, PresetIndex, ToolData->NamedPresets[PresetIndex].Label, ToolData->NamedPresets[PresetIndex].Tooltip, FText::FromString(ToolData->NamedPresets[PresetIndex].Label) ))
1131           Записывает в PresetDataList.Last()->Parent значение TreeEntry
1132           Записывает в PresetDataList.Last()->CollectionPath значение TreeEntry->CollectionPath
1133           Записывает в PresetDataList.Last()->EntryIcon значение TreeEntry->EntryIcon
```

<a id="sym-332422"></a>

## SToolPresetManager::HandleEditorTreeSelectionChanged

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1142 · function

```
void SToolPresetManager::HandleEditorTreeSelectionChanged(TSharedPtr<FToolPresetViewEntry> TreeEntry,ESelectInfo::Type SelectInfo)
```

AST · строки 1142–1157

```
1144 Перебор — for (TSharedPtr<FToolPresetViewEntry> Entry : UserPresetCollectionTreeView->GetRootItems())
1146   Записывает в Entry->bIsRenaming значение false
1149 Если (SelectInfo != ESelectInfo::Direct)
1151   Вызывает UserPresetCollectionTreeView->ClearSelection()
1152   Вызывает ProjectPresetCollectionTreeView->ClearSelection()
1153   Вызывает GeneratePresetList(TreeEntry)
1155   Записывает в LastFocusedList значение EditorPresetCollectionTreeView
```

<a id="sym-332423"></a>

## SToolPresetManager::HandleTreeSelectionChanged

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1159 · function

```
void SToolPresetManager::HandleTreeSelectionChanged(TSharedPtr<FToolPresetViewEntry> TreeEntry,ESelectInfo::Type SelectInfo)
```

AST · строки 1159–1175

```
1161 Перебор — for (TSharedPtr<FToolPresetViewEntry> Entry : UserPresetCollectionTreeView->GetRootItems())
1163   Записывает в Entry->bIsRenaming значение false
1166 Если (SelectInfo != ESelectInfo::Direct)
1168   Вызывает UserPresetCollectionTreeView->ClearSelection()
1169   Вызывает EditorPresetCollectionTreeView->ClearSelection()
1170   Вызывает GeneratePresetList(TreeEntry)
1172   Записывает в LastFocusedList значение ProjectPresetCollectionTreeView
```

<a id="sym-332424"></a>

## SToolPresetManager::HandleUserTreeSelectionChanged

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1177 · function

```
void SToolPresetManager::HandleUserTreeSelectionChanged(TSharedPtr<FToolPresetViewEntry> TreeEntry,ESelectInfo::Type SelectInfo)
```

AST · строки 1177–1193

```
1179 Перебор — for (TSharedPtr<FToolPresetViewEntry> Entry : UserPresetCollectionTreeView->GetRootItems())
1181   Записывает в Entry->bIsRenaming значение false
1184 Если (SelectInfo != ESelectInfo::Direct)
1186   Вызывает ProjectPresetCollectionTreeView->ClearSelection()
1187   Вызывает EditorPresetCollectionTreeView->ClearSelection()
1188   Вызывает GeneratePresetList(TreeEntry)
1190   Записывает в LastFocusedList значение UserPresetCollectionTreeView
```

<a id="sym-332425"></a>

## SToolPresetManager::HandleListGenerateRow

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1195 · function

```
TSharedRef<ITableRow> SToolPresetManager::HandleListGenerateRow(TSharedPtr<FToolPresetViewEntry> TreeEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

AST · строки 1195–1200

```
1197 Возвращает SNew(UE::ToolPresetEditor::Private::SToolPresetTableRow< TSharedPtr<FToolPresetViewEntry> >, OwnerTable) .ViewEntry(TreeEntry) .OnPresetDeleted(this, &SToolPresetManager::DeletePresetFromCollection)
```

<a id="sym-332426"></a>

## SToolPresetManager::HandleListSelectionChanged

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1202 · function

```
void SToolPresetManager::HandleListSelectionChanged(TSharedPtr<FToolPresetViewEntry> TreeEntry,ESelectInfo::Type SelectInfo)
```

AST · строки 1202–1223

```
1204 Если (SelectInfo != ESelectInfo::Direct)
1206   Записывает в LastFocusedList значение PresetListView
1210 Если (TreeEntry)
1212   Записывает в ActivePresetToEdit значение TreeEntry
1214 Иначе
1216   Если (ActivePresetToEdit)
1218     Вызывает SetPresetLabel(ActivePresetToEdit, FText::FromString(ActivePresetToEdit->PresetLabel))
1219     Вызывает SetPresetTooltip(ActivePresetToEdit, FText::FromString(ActivePresetToEdit->PresetTooltip))
1221   Вызывает ActivePresetToEdit.Reset()
```

<a id="sym-332427"></a>

## SToolPresetManager::EditAreaEnabled

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1225 · function

```
bool SToolPresetManager::EditAreaEnabled() const
```

Возвращает результат ActivePresetToEdit.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1225–1228

```
1227 Возвращает ActivePresetToEdit.IsValid()
```

<a id="sym-332428"></a>

## SToolPresetManager::ProjectPresetCollectionsVisibility

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1230 · function

```
EVisibility SToolPresetManager::ProjectPresetCollectionsVisibility() const
```

AST · строки 1230–1233

```
1232 Возвращает ProjectCollectionsDataList.IsEmpty() ? EVisibility::Collapsed : EVisibility::Visible
```

<a id="sym-332429"></a>

## SToolPresetManager::SetCollectionEnabled

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1235 · function

```
void SToolPresetManager::SetCollectionEnabled(TSharedPtr<FToolPresetViewEntry> TreeEntry,ECheckBoxState State)
```

AST · строки 1235–1259

```
1237 Если (!ensure(UserSettings.IsValid()))
1239   Завершает вызов без значения
1241 Если (TreeEntry->bIsDefaultCollection)
1243   Записывает в UserSettings->bDefaultCollectionEnabled значение (State == ECheckBoxState::Checked)
1244   Вызывает UserSettings->SaveEditorConfig()
1246 Иначе
1248   Если (State == ECheckBoxState::Checked && !UserSettings->EnabledPresetCollections.Contains(TreeEntry->CollectionPath))
1250     Вызывает UserSettings->EnabledPresetCollections.Add(TreeEntry->CollectionPath)
1251     Вызывает UserSettings->SaveEditorConfig()
1253   Иначе
1253     Если (State != ECheckBoxState::Checked && UserSettings->EnabledPresetCollections.Contains(TreeEntry->CollectionPath))
1255       Вызывает UserSettings->EnabledPresetCollections.Remove(TreeEntry->CollectionPath)
1256       Вызывает UserSettings->SaveEditorConfig()
```

<a id="sym-332430"></a>

## SToolPresetManager::CollectionRenameStarted

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1261 · function

```
void SToolPresetManager::CollectionRenameStarted(TSharedPtr<FToolPresetViewEntry> TreeEntry,TSharedPtr<SEditableTextBox> RenameWidget)
```

AST · строки 1261–1265

```
1262 Пустое тело функции.
```

<a id="sym-332431"></a>

## SToolPresetManager::CollectionRenameEnded

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1267 · function

```
void SToolPresetManager::CollectionRenameEnded(TSharedPtr<FToolPresetViewEntry> TreeEntry,const FText & NewText)
```

AST · строки 1267–1305

```
1269 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1271 Записывает в TreeEntry->bIsRenaming значение false
1273 Объявляет — FAssetData CollectionAsset;
1274 Если (AssetRegistryModule.Get().TryGetAssetByObjectPath(TreeEntry->CollectionPath, CollectionAsset) == UE::AssetRegistry::EExists::Exists)
1276   Объявляет — UInteractiveToolsPresetCollectionAsset* CollectionObject = Cast<UInteractiveToolsPresetCollectionAsset>(CollectionAsset.GetAsset());
1277   Если (!CollectionObject)
1279     Завершает вызов без значения
1282   Объявляет — TArray< FAssetRenameData> RenameData;
1284   Объявляет — FString NewPackageName, NewAssetName;
1285   Объявляет — FString SanitizedName = UPackageTools::SanitizePackageName(NewText.ToString());
1286   Вызывает IAssetTools::Get().CreateUniqueAssetName(SanitizedName, "", NewPackageName, NewAssetName)
1288   Вызывает RenameData.SetNum(1)
1289   Записывает в RenameData[0].Asset значение CollectionObject
1290   Записывает в RenameData[0].NewName значение NewAssetName
1291   Записывает в RenameData[0].NewPackagePath значение CollectionAsset.PackagePath.ToString()
1292   Если (IAssetTools::Get().RenameAssets(RenameData))
1294     Если (UserSettings->EnabledPresetCollections.Contains(TreeEntry->CollectionPath))
1296       Вызывает UserSettings->EnabledPresetCollections.Remove(TreeEntry->CollectionPath)
1297       Вызывает UserSettings->EnabledPresetCollections.Add(CollectionObject->GetPathName())
1298       Вызывает UserSettings->SaveEditorConfig()
1301     Записывает в CollectionObject->CollectionLabel значение NewText
1302     Вызывает CollectionObject->MarkPackageDirty()
```

<a id="sym-332432"></a>

## SToolPresetManager::DeletePresetFromCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1308 · function

```
void SToolPresetManager::DeletePresetFromCollection(TSharedPtr<FToolPresetViewEntry> Entry)
```

AST · строки 1308–1320

```
1310 Объявляет — UInteractiveToolsPresetCollectionAsset* PresetCollection = GetCollectionFromEntry(Entry);
1311 Если (PresetCollection)
1313   Вызывает PresetCollection->PerToolPresets[Entry->ToolName].NamedPresets.RemoveAt(Entry->PresetIndex)
1314   Вызывает PresetCollection->MarkPackageDirty()
1316   Вызывает GeneratePresetList(Entry->Parent)
1319 Вызывает SaveIfDefaultCollection(Entry)
```

<a id="sym-332433"></a>

## SToolPresetManager::SetPresetLabel

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1322 · function

```
void SToolPresetManager::SetPresetLabel(TSharedPtr<FToolPresetViewEntry> Entry,FText InLabel)
```

AST · строки 1322–1332

```
1324 Объявляет — UInteractiveToolsPresetCollectionAsset* PresetCollection = GetCollectionFromEntry(Entry);
1325 Если (PresetCollection)
1327   Записывает в PresetCollection->PerToolPresets[Entry->ToolName].NamedPresets[Entry->PresetIndex].Label значение InLabel.ToString()
1328   Вызывает PresetCollection->MarkPackageDirty()
1331 Вызывает SaveIfDefaultCollection(Entry)
```

<a id="sym-332434"></a>

## SToolPresetManager::SetPresetTooltip

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1334 · function

```
void SToolPresetManager::SetPresetTooltip(TSharedPtr<FToolPresetViewEntry> Entry,FText InTooltip)
```

AST · строки 1334–1344

```
1336 Объявляет — UInteractiveToolsPresetCollectionAsset* PresetCollection = GetCollectionFromEntry(Entry);
1337 Если (PresetCollection)
1339   Записывает в PresetCollection->PerToolPresets[Entry->ToolName].NamedPresets[Entry->PresetIndex].Tooltip значение InTooltip.ToString()
1340   Вызывает PresetCollection->MarkPackageDirty()
1343 Вызывает SaveIfDefaultCollection(Entry)
```

<a id="sym-332435"></a>

## SToolPresetManager::DeleteSelectedUserPresetCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1346 · function

```
void SToolPresetManager::DeleteSelectedUserPresetCollection()
```

AST · строки 1346–1371

```
1348 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1349 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1351 Объявляет — TArray<TSharedPtr<FToolPresetViewEntry>> SelectedUserCollections = UserPresetCollectionTreeView->GetSelectedItems();
1353 Если (SelectedUserCollections.Num() == 1)
1355   Объявляет — TSharedPtr<FToolPresetViewEntry> Entry = SelectedUserCollections[0];
1356   Если (Entry->bIsDefaultCollection)
1358     Завершает вызов без значения
1361   Объявляет — FAssetData CollectionAsset;
1362   Если (AssetRegistryModule.Get().TryGetAssetByObjectPath(Entry->CollectionPath, CollectionAsset) == UE::AssetRegistry::EExists::Exists)
1364     Объявляет — TArray<FAssetData> AssetData;
1365     Вызывает AssetData.Add(CollectionAsset)
1366     Вызывает ObjectTools::DeleteAssets(AssetData, true)
1369   Вызывает GeneratePresetList(nullptr)
```

<a id="sym-332436"></a>

## SToolPresetManager::AddNewUserPresetCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1373 · function

```
void SToolPresetManager::AddNewUserPresetCollection()
```

AST · строки 1373–1401

```
1376 Объявляет — FAssetToolsModule& AssetToolsModule = FModuleManager::Get().LoadModuleChecked<FAssetToolsModule>("AssetTools");
1377 Объявляет — FContentBrowserModule& ContentBrowserModule = FModuleManager::LoadModuleChecked<FContentBrowserModule>("ContentBrowser");
1378 Объявляет — FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>(TEXT("AssetRegistry"));
1379 Объявляет — IAssetRegistry& AssetRegistry = AssetRegistryModule.Get();
1382 Объявляет — FString Name, PackageName;
1383 Вызывает AssetToolsModule.Get().CreateUniqueAssetName(TEXT("/ToolPresets/Presets/"), TEXT("UserPresetCollection"), PackageName, Name)
1384 Объявляет — const FString PackagePath = FPackageName::GetLongPackagePath(PackageName);
1387 Объявляет — UPackage* package = CreatePackage(*PackageName);
1388 Объявляет — UInteractiveToolsPresetCollectionAssetFactory* MyFactory = NewObject<UInteractiveToolsPresetCollectionAssetFactory>(UInteractiveToolsPresetCollectionAssetFactory::StaticClass());
1389 Объявляет — UObject* NewObject = AssetToolsModule.Get().CreateAsset(Name, PackagePath, UInteractiveToolsPresetCollectionAsset::StaticClass(), MyFactory);
1390 Объявляет — UInteractiveToolsPresetCollectionAsset* NewCollection = ExactCast<UInteractiveToolsPresetCollectionAsset>(NewObject);
1391 Записывает в NewCollection->CollectionLabel значение FText::FromString(Name)
1392 Объявляет — FSavePackageArgs SavePackageArgs;
1393 Записывает в SavePackageArgs.TopLevelFlags значение RF_Public | RF_Standalone
1394 Вызывает UPackage::Save(package, NewObject, *FPackageName::LongPackageNameToFilename(PackageName, FPackageName::GetAssetPackageExtension()), SavePackageArgs)
1397 Вызывает AssetRegistry.AssetCreated(NewObject)
1400 Записывает в bAreUserCollectionsExpanded значение true
```

<a id="sym-332437"></a>

## SToolPresetManager::GetProjectCollectionsExpanderImage

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1403 · function

```
const FSlateBrush * SToolPresetManager::GetProjectCollectionsExpanderImage() const
```

Возвращает результат GetExpanderImage с аргументами ProjectCollectionsExpander, false. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1403–1406

```
1405 Возвращает GetExpanderImage(ProjectCollectionsExpander, false)
```

<a id="sym-332438"></a>

## SToolPresetManager::GetUserCollectionsExpanderImage

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1408 · function

```
const FSlateBrush * SToolPresetManager::GetUserCollectionsExpanderImage() const
```

Возвращает результат GetExpanderImage с аргументами UserCollectionsExpander, true. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1408–1411

```
1410 Возвращает GetExpanderImage(UserCollectionsExpander, true)
```

<a id="sym-332439"></a>

## SToolPresetManager::GetExpanderImage

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1413 · function

```
const FSlateBrush * SToolPresetManager::GetExpanderImage(TSharedPtr<SWidget> ExpanderWidget,bool bIsUserCollections) const
```

AST · строки 1413–1446

```
1415 Объявляет — const bool bIsItemExpanded = bIsUserCollections ? bAreUserCollectionsExpanded : bAreProjectCollectionsExpanded;
1417 Объявляет — FName ResourceName;
1418 Если (bIsItemExpanded)
1420   Если (ExpanderWidget->IsHovered())
1422     Объявляет — static FName ExpandedHoveredName = "TreeArrow_Expanded_Hovered";
1423     Записывает в ResourceName значение ExpandedHoveredName
1425   Иначе
1427     Объявляет — static FName ExpandedName = "TreeArrow_Expanded";
1428     Записывает в ResourceName значение ExpandedName
1431 Иначе
1433   Если (ExpanderWidget->IsHovered())
1435     Объявляет — static FName CollapsedHoveredName = "TreeArrow_Collapsed_Hovered";
1436     Записывает в ResourceName значение CollapsedHoveredName
1438   Иначе
1440     Объявляет — static FName CollapsedName = "TreeArrow_Collapsed";
1441     Записывает в ResourceName значение CollapsedName
1445 Возвращает FCoreStyle::Get().GetBrush(ResourceName)
```

<a id="sym-332440"></a>

## SToolPresetManager::GetCollectionFromEntry

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1448 · function

```
UInteractiveToolsPresetCollectionAsset * SToolPresetManager::GetCollectionFromEntry(TSharedPtr<FToolPresetViewEntry> Entry)
```

AST · строки 1448–1466

```
1450 Объявляет — UInteractiveToolsPresetCollectionAsset* PresetCollection = nullptr;
1451 Объявляет — UToolPresetAssetSubsystem* PresetAssetSubsystem = GEditor->GetEditorSubsystem<UToolPresetAssetSubsystem>();
1453 Если (Entry->Root().bIsDefaultCollection && ensure(PresetAssetSubsystem))
1455   Записывает в PresetCollection значение PresetAssetSubsystem->GetDefaultCollection()
1457 Иначе
1459   Если (Entry->CollectionPath.IsAsset())
1461     Записывает в PresetCollection значение Cast<UInteractiveToolsPresetCollectionAsset>(Entry->CollectionPath.TryLoad())
1465 Возвращает PresetCollection
```

<a id="sym-332441"></a>

## SToolPresetManager::SaveIfDefaultCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1468 · function

```
void SToolPresetManager::SaveIfDefaultCollection(TSharedPtr<FToolPresetViewEntry> Entry)
```

AST · строки 1468–1476

```
1470 Объявляет — UToolPresetAssetSubsystem* PresetAssetSubsystem = GEditor->GetEditorSubsystem<UToolPresetAssetSubsystem>();
1472 Если (Entry->Root().bIsDefaultCollection && ensure(PresetAssetSubsystem))
1474   Вызывает ensure(PresetAssetSubsystem->SaveDefaultCollection())
```

<a id="sym-332442"></a>

## SToolPresetManager::OnGetPresetContextMenuContent

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1478 · function

```
TSharedPtr<SWidget> SToolPresetManager::OnGetPresetContextMenuContent() const
```

AST · строки 1478–1490

```
1480 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1481 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
1483 Вызывает MenuBuilder.BeginSection("ToolPresetManagerPresetAction", LOCTEXT("ToolPresetAction", "Tool Preset Actions"))
1485 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, LOCTEXT("DeleteToolPresetLabel", "Delete Tool Preset"), LOCTEXT("DeleteToolPresetToolTip", "Delete the selected tool preset"))
1487 Вызывает MenuBuilder.EndSection()
1489 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-332443"></a>

## SToolPresetManager::OnGetCollectionContextMenuContent

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1492 · function

```
TSharedPtr<SWidget> SToolPresetManager::OnGetCollectionContextMenuContent() const
```

AST · строки 1492–1505

```
1494 Объявляет — const bool bShouldCloseWindowAfterMenuSelection = true;
1495 Объявляет — FMenuBuilder MenuBuilder(bShouldCloseWindowAfterMenuSelection, UICommandList);
1497 Вызывает MenuBuilder.BeginSection("ToolPresetManagerCollectionAction", LOCTEXT("CollectionAction", "Tool Preset Collection Actions"))
1499 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Delete, NAME_None, LOCTEXT("DeleteCollectionLabel", "Delete Collection"), LOCTEXT("DeleteCollectionToolTip", "Delete the selected collection"))
1500 Вызывает MenuBuilder.AddMenuEntry(FGenericCommands::Get().Rename, NAME_None, LOCTEXT("RenameCollectionLabel", "Rename Collection"), LOCTEXT("RenameCollectionToolTip", "Rename the selected collection"))
1502 Вызывает MenuBuilder.EndSection()
1504 Возвращает MenuBuilder.MakeWidget()
```

<a id="sym-332444"></a>

## SToolPresetManager::BindCommands

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1507 · function

```
void SToolPresetManager::BindCommands()
```

AST · строки 1507–1527

```
1510 Вызывает check(!UICommandList.IsValid())
1512 Записывает в UICommandList значение MakeShareable(new FUICommandList)
1514 Объявляет — FUICommandList& CommandList = *UICommandList;
1518 Вызывает CommandList.MapAction( FGenericCommands::Get().Delete, FExecuteAction::CreateSP(this, &SToolPresetManager::OnDeleteClicked), FCanExecuteAction::CreateSP(this, &SToolPresetManager::CanDelete))
1523 Вызывает CommandList.MapAction( FGenericCommands::Get().Rename, FExecuteAction::CreateSP(this, &SToolPresetManager::OnRenameClicked), FCanExecuteAction::CreateSP(this, &SToolPresetManager::CanRename))
```

<a id="sym-332445"></a>

## SToolPresetManager::OnDeleteClicked

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1530 · function

```
void SToolPresetManager::OnDeleteClicked()
```

AST · строки 1530–1544

```
1532 Если (UserPresetCollectionTreeView == LastFocusedList)
1534   Вызывает DeleteSelectedUserPresetCollection()
1537 Если (PresetListView == LastFocusedList)
1539   Перебор — for (TSharedPtr<FToolPresetViewEntry> Entry : PresetListView->GetSelectedItems())
1541     Вызывает DeletePresetFromCollection(Entry)
```

<a id="sym-332446"></a>

## SToolPresetManager::CanDelete

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1546 · function

```
bool SToolPresetManager::CanDelete()
```

AST · строки 1546–1557

```
1548 Объявляет — bool bIsListValid = LastFocusedList.IsValid() && (LastFocusedList == UserPresetCollectionTreeView || LastFocusedList == PresetListView);
1549 Объявляет — bool bIsSelectionValid = false;
1550 Если (bIsListValid)
1552   Записывает в bIsSelectionValid значение LastFocusedList.Pin()->GetNumItemsSelected() == 1 && (LastFocusedList.Pin()->GetSelectedItems()[0]->EntryType == FToolPresetViewEntry::EEntryType::Collection || LastFocusedList.Pin()->GetSelectedItems()[0]->EntryType == FToolPresetViewEntry::EEntryType::Preset)
1556 Возвращает bIsSelectionValid
```

<a id="sym-332447"></a>

## SToolPresetManager::OnRenameClicked

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1559 · function

```
void SToolPresetManager::OnRenameClicked()
```

AST · строки 1559–1570

```
1561 Перебор — for (TSharedPtr<FToolPresetViewEntry> Entry : UserPresetCollectionTreeView->GetRootItems())
1563   Записывает в Entry->bIsRenaming значение false
1566 Перебор — for (TSharedPtr<FToolPresetViewEntry> Entry : UserPresetCollectionTreeView->GetSelectedItems())
1568   Записывает в Entry->bIsRenaming значение true
```

<a id="sym-332448"></a>

## SToolPresetManager::CanRename

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.cpp, строка 1572 · function

```
bool SToolPresetManager::CanRename()
```

AST · строки 1572–1582

```
1574 Объявляет — bool bIsListValid = LastFocusedList.IsValid() && LastFocusedList == UserPresetCollectionTreeView;
1575 Объявляет — bool bIsSelectionValid = false;
1576 Если (bIsListValid)
1578   Записывает в bIsSelectionValid значение LastFocusedList.Pin()->GetNumItemsSelected() == 1 && LastFocusedList.Pin()->GetSelectedItems()[0]->EntryType == FToolPresetViewEntry::EEntryType::Collection
1581 Возвращает bIsSelectionValid
```

<a id="sym-332449"></a>

## SToolPresetManager::FToolPresetCollectionInfo::FToolPresetCollectionInfo

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 35 · function

```
SToolPresetManager::FToolPresetCollectionInfo::FToolPresetCollectionInfo(FSoftObjectPath InPresetCollectionPath,bool bInEnabled)
```

AST · строки 35–37

```
36 Инициализирует — : PresetCollectionPath(InPresetCollectionPath), bCollectionEnabled(bInEnabled)
37 Пустое тело функции.
```

<a id="sym-332450"></a>

## SToolPresetManager::FToolPresetViewEntry::FToolPresetViewEntry

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 71 · function

```
SToolPresetManager::FToolPresetViewEntry::FToolPresetViewEntry(bool bEnabledIn,FSoftObjectPath CollectionPathIn,FText EntryLabelIn,int32 CountIn)
```

AST · строки 71–77

```
72 Инициализирует — : EntryType(EEntryType::Collection), bEnabled(bEnabledIn), CollectionPath(CollectionPathIn), EntryLabel(EntryLabelIn), Count(CountIn)
77 Пустое тело функции.
```

<a id="sym-332451"></a>

## SToolPresetManager::FToolPresetViewEntry::FToolPresetViewEntry

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 80 · function

```
SToolPresetManager::FToolPresetViewEntry::FToolPresetViewEntry(FText EntryLabelIn,FSlateBrush EntryIconIn,FSoftObjectPath CollectionPathIn,FString ToolNameIn,int32 CountIn)
```

AST · строки 80–87

```
81 Инициализирует — : EntryType(EEntryType::Tool), CollectionPath(CollectionPathIn), EntryLabel(EntryLabelIn), EntryIcon(EntryIconIn), Count(CountIn), ToolName(ToolNameIn)
87 Пустое тело функции.
```

<a id="sym-332452"></a>

## SToolPresetManager::FToolPresetViewEntry::FToolPresetViewEntry

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 90 · function

```
SToolPresetManager::FToolPresetViewEntry::FToolPresetViewEntry(FString ToolNameIn,int32 PresetIndexIn,FString PresetLabelIn,FString PresetTooltipIn,FText EntryLabelIn)
```

AST · строки 90–97

```
91 Инициализирует — : EntryType(EEntryType::Preset), EntryLabel(EntryLabelIn), ToolName(ToolNameIn), PresetIndex(PresetIndexIn), PresetLabel(PresetLabelIn), PresetTooltip(PresetTooltipIn)
97 Пустое тело функции.
```

<a id="sym-332453"></a>

## SToolPresetManager::FToolPresetViewEntry::HasSameMetadata

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 99 · function

```
bool SToolPresetManager::FToolPresetViewEntry::HasSameMetadata(FToolPresetViewEntry & Other)
```

AST · строки 99–117

```
101 Объявляет — bool bIsEqual = EntryType == Other.EntryType && CollectionPath == Other.CollectionPath && bIsDefaultCollection == Other.bIsDefaultCollection && Count == Other.Count && ToolName.Equals(Other.ToolName) && PresetIndex == Other.PresetIndex && PresetLabel.Equals(Other.PresetLabel) && PresetTooltip.Equals(Other.PresetTooltip) && Children.Num() == Other.Children.Num();
112 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
114   Записывает в bIsEqual значение bIsEqual && (*Children[ChildIndex]).HasSameMetadata(*Other.Children[ChildIndex])
116 Возвращает bIsEqual
```

<a id="sym-332454"></a>

## SToolPresetManager::FToolPresetViewEntry::operator ==

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 119 · function

```
bool SToolPresetManager::FToolPresetViewEntry::operator ==(FToolPresetViewEntry & Other)
```

AST · строки 119–139

```
121 Объявляет — bool bIsEqual = bEnabled == Other.bEnabled && EntryType == Other.EntryType && CollectionPath == Other.CollectionPath && bIsDefaultCollection == Other.bIsDefaultCollection && Count == Other.Count && EntryLabel.EqualTo(Other.EntryLabel) && ToolName.Equals(Other.ToolName) && PresetIndex == Other.PresetIndex && PresetLabel.Equals(Other.PresetLabel) && PresetTooltip.Equals(Other.PresetTooltip) && Children.Num() == Other.Children.Num();
133 Цикл — for (int32 ChildIndex = 0; ChildIndex < Children.Num(); ++ChildIndex)
135   Записывает в bIsEqual значение bIsEqual && (*Children[ChildIndex]) == (*Other.Children[ChildIndex])
138 Возвращает bIsEqual
```

<a id="sym-332455"></a>

## SToolPresetManager::FToolPresetViewEntry::Root

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 141 · function

```
FToolPresetViewEntry & SToolPresetManager::FToolPresetViewEntry::Root()
```

Границы Ctags · строки 141–149

```
143 Объявляет — FToolPresetViewEntry* ActiveNode = this;
144 Цикл с условием — while (ActiveNode->Parent)
146   Записывает в ActiveNode значение ActiveNode->Parent.Get()
148 Возвращает *ActiveNode
```

<a id="sym-332456"></a>

## SToolPresetManager::SLATE_BEGIN_ARGS

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 152 · function

```
SToolPresetManager::SLATE_BEGIN_ARGS(SToolPresetManager)
```

AST · строки 152–152

```
152 Пустое тело функции.
```

<a id="sym-332457"></a>

## SToolPresetManager::~SToolPresetManager

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 155 · prototype

```
SLATE_END_ARGS () SToolPresetManager::~SToolPresetManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-332458"></a>

## SToolPresetManager::Construct

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 162 · prototype

```
void SToolPresetManager::Construct(const FArguments & InArgs)
```

Комментарий исходника

```
Construct this widget

@param InArgs The declaration data for this widget.
```

<a id="sym-332459"></a>

## SToolPresetManager::Tick

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 165 · prototype

```
void SToolPresetManager::Tick(const FGeometry & AllottedGeometry,const double InCurrentTime,const float InDeltaTime)
```

[Разбор связанной реализации](symbols-0333.md#sym-332413)

Комментарий исходника

```
~ Begin SWidget Interface
```

<a id="sym-332460"></a>

## SToolPresetManager::BindCommands

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 169 · prototype

```
void SToolPresetManager::BindCommands()
```

[Разбор связанной реализации](symbols-0333.md#sym-332444)

<a id="sym-332461"></a>

## SToolPresetManager::RegeneratePresetTrees

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 171 · prototype

```
void SToolPresetManager::RegeneratePresetTrees()
```

[Разбор связанной реализации](symbols-0333.md#sym-332414)

<a id="sym-332462"></a>

## SToolPresetManager::GetTotalPresetCount

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 173 · prototype

```
int32 SToolPresetManager::GetTotalPresetCount() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332418)

<a id="sym-332463"></a>

## SToolPresetManager::HandleTreeGenerateRow

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 175 · prototype

```
TSharedRef<ITableRow> SToolPresetManager::HandleTreeGenerateRow(TSharedPtr<FToolPresetViewEntry> TreeEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0333.md#sym-332419)

<a id="sym-332464"></a>

## SToolPresetManager::HandleTreeGetChildren

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 176 · prototype

```
void SToolPresetManager::HandleTreeGetChildren(TSharedPtr<FToolPresetViewEntry> TreeEntry,TArray<TSharedPtr<FToolPresetViewEntry>> & ChildrenOut)
```

[Разбор связанной реализации](symbols-0333.md#sym-332420)

<a id="sym-332465"></a>

## SToolPresetManager::HandleTreeSelectionChanged

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 177 · prototype

```
void SToolPresetManager::HandleTreeSelectionChanged(TSharedPtr<FToolPresetViewEntry> TreeEntry,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0333.md#sym-332423)

<a id="sym-332466"></a>

## SToolPresetManager::HandleUserTreeSelectionChanged

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 178 · prototype

```
void SToolPresetManager::HandleUserTreeSelectionChanged(TSharedPtr<FToolPresetViewEntry> TreeEntry,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0333.md#sym-332424)

<a id="sym-332467"></a>

## SToolPresetManager::HandleEditorTreeSelectionChanged

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 179 · prototype

```
void SToolPresetManager::HandleEditorTreeSelectionChanged(TSharedPtr<FToolPresetViewEntry> TreeEntry,ESelectInfo::Type)
```

[Разбор связанной реализации](symbols-0333.md#sym-332422)

<a id="sym-332468"></a>

## SToolPresetManager::ProjectPresetCollectionsVisibility

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 180 · prototype

```
EVisibility SToolPresetManager::ProjectPresetCollectionsVisibility() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332428)

<a id="sym-332469"></a>

## SToolPresetManager::OnGetPresetContextMenuContent

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 182 · prototype

```
TSharedPtr<SWidget> SToolPresetManager::OnGetPresetContextMenuContent() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332442)

<a id="sym-332470"></a>

## SToolPresetManager::OnGetCollectionContextMenuContent

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 183 · prototype

```
TSharedPtr<SWidget> SToolPresetManager::OnGetCollectionContextMenuContent() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332443)

<a id="sym-332471"></a>

## SToolPresetManager::GeneratePresetList

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 185 · prototype

```
void SToolPresetManager::GeneratePresetList(TSharedPtr<FToolPresetViewEntry> TreeEntry)
```

[Разбор связанной реализации](symbols-0333.md#sym-332421)

<a id="sym-332472"></a>

## SToolPresetManager::HandleListGenerateRow

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 186 · prototype

```
TSharedRef<ITableRow> SToolPresetManager::HandleListGenerateRow(TSharedPtr<FToolPresetViewEntry> TreeEntry,const TSharedRef<STableViewBase> & OwnerTable)
```

[Разбор связанной реализации](symbols-0333.md#sym-332425)

<a id="sym-332473"></a>

## SToolPresetManager::HandleListSelectionChanged

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 187 · prototype

```
void SToolPresetManager::HandleListSelectionChanged(TSharedPtr<FToolPresetViewEntry> TreeEntry,ESelectInfo::Type SelectInfo)
```

[Разбор связанной реализации](symbols-0333.md#sym-332426)

<a id="sym-332474"></a>

## SToolPresetManager::EditAreaEnabled

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 189 · prototype

```
bool SToolPresetManager::EditAreaEnabled() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332427)

<a id="sym-332475"></a>

## SToolPresetManager::SetCollectionEnabled

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 190 · prototype

```
void SToolPresetManager::SetCollectionEnabled(TSharedPtr<FToolPresetViewEntry> TreeEntry,ECheckBoxState State)
```

[Разбор связанной реализации](symbols-0333.md#sym-332429)

<a id="sym-332476"></a>

## SToolPresetManager::DeletePresetFromCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 191 · prototype

```
void SToolPresetManager::DeletePresetFromCollection(TSharedPtr<FToolPresetViewEntry> Entry)
```

[Разбор связанной реализации](symbols-0333.md#sym-332432)

<a id="sym-332477"></a>

## SToolPresetManager::CollectionRenameStarted

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 193 · prototype

```
void SToolPresetManager::CollectionRenameStarted(TSharedPtr<FToolPresetViewEntry> TreeEntry,TSharedPtr<SEditableTextBox> RenameWidget)
```

[Разбор связанной реализации](symbols-0333.md#sym-332430)

<a id="sym-332478"></a>

## SToolPresetManager::CollectionRenameEnded

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 194 · prototype

```
void SToolPresetManager::CollectionRenameEnded(TSharedPtr<FToolPresetViewEntry> TreeEntry,const FText & NewText)
```

[Разбор связанной реализации](symbols-0333.md#sym-332431)

<a id="sym-332479"></a>

## SToolPresetManager::DeleteSelectedUserPresetCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 196 · prototype

```
void SToolPresetManager::DeleteSelectedUserPresetCollection()
```

[Разбор связанной реализации](symbols-0333.md#sym-332435)

<a id="sym-332480"></a>

## SToolPresetManager::AddNewUserPresetCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 197 · prototype

```
void SToolPresetManager::AddNewUserPresetCollection()
```

[Разбор связанной реализации](symbols-0333.md#sym-332436)

<a id="sym-332481"></a>

## SToolPresetManager::SetPresetLabel

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 199 · prototype

```
void SToolPresetManager::SetPresetLabel(TSharedPtr<FToolPresetViewEntry>,FText InLabel)
```

[Разбор связанной реализации](symbols-0333.md#sym-332433)

<a id="sym-332482"></a>

## SToolPresetManager::SetPresetTooltip

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 200 · prototype

```
void SToolPresetManager::SetPresetTooltip(TSharedPtr<FToolPresetViewEntry>,FText InTooltip)
```

[Разбор связанной реализации](symbols-0333.md#sym-332434)

<a id="sym-332483"></a>

## SToolPresetManager::GetProjectCollectionsExpanderImage

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 202 · prototype

```
const FSlateBrush * SToolPresetManager::GetProjectCollectionsExpanderImage() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332437)

<a id="sym-332484"></a>

## SToolPresetManager::GetUserCollectionsExpanderImage

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 203 · prototype

```
const FSlateBrush * SToolPresetManager::GetUserCollectionsExpanderImage() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332438)

<a id="sym-332485"></a>

## SToolPresetManager::GetExpanderImage

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 204 · prototype

```
const FSlateBrush * SToolPresetManager::GetExpanderImage(TSharedPtr<SWidget> ExpanderWidget,bool bIsUserCollections) const
```

[Разбор связанной реализации](symbols-0333.md#sym-332439)

<a id="sym-332486"></a>

## SToolPresetManager::GetCollectionFromEntry

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 206 · prototype

```
UInteractiveToolsPresetCollectionAsset * SToolPresetManager::GetCollectionFromEntry(TSharedPtr<FToolPresetViewEntry> Entry)
```

[Разбор связанной реализации](symbols-0333.md#sym-332440)

<a id="sym-332487"></a>

## SToolPresetManager::SaveIfDefaultCollection

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 207 · prototype

```
void SToolPresetManager::SaveIfDefaultCollection(TSharedPtr<FToolPresetViewEntry> Entry)
```

[Разбор связанной реализации](symbols-0333.md#sym-332441)

<a id="sym-332488"></a>

## SToolPresetManager::OnDeleteClicked

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 209 · prototype

```
void SToolPresetManager::OnDeleteClicked()
```

[Разбор связанной реализации](symbols-0333.md#sym-332445)

<a id="sym-332489"></a>

## SToolPresetManager::CanDelete

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 210 · prototype

```
bool SToolPresetManager::CanDelete()
```

[Разбор связанной реализации](symbols-0333.md#sym-332446)

<a id="sym-332490"></a>

## SToolPresetManager::OnRenameClicked

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 212 · prototype

```
void SToolPresetManager::OnRenameClicked()
```

[Разбор связанной реализации](symbols-0333.md#sym-332447)

<a id="sym-332491"></a>

## SToolPresetManager::CanRename

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Private/Widgets/SToolPresetManager.h, строка 213 · prototype

```
bool SToolPresetManager::CanRename()
```

[Разбор связанной реализации](symbols-0333.md#sym-332448)

<a id="sym-332492"></a>

## IToolPresetEditorModule::Get

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Public/IToolPresetEditorModule.h, строка 14 · function

```
IToolPresetEditorModule & IToolPresetEditorModule::Get()
```

Границы Ctags · строки 14–17

```
16 Возвращает FModuleManager::LoadModuleChecked<IToolPresetEditorModule>("ToolPresetEditor")
```

<a id="sym-332493"></a>

## IToolPresetEditorModule::ExecuteOpenPresetEditor

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Public/IToolPresetEditorModule.h, строка 19 · prototype

```
void IToolPresetEditorModule::ExecuteOpenPresetEditor()
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-332494"></a>

## UToolPresetUserSettings::Initialize

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Public/ToolPresetSettings.h, строка 36 · prototype

```
UE_API void UToolPresetUserSettings::Initialize()
```

[Разбор связанной реализации](symbols-0333.md#sym-332370)

<a id="sym-332495"></a>

## UToolPresetUserSettings::Get

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Public/ToolPresetSettings.h, строка 37 · prototype

```
UE_API UToolPresetUserSettings * UToolPresetUserSettings::Get()
```

[Разбор связанной реализации](symbols-0333.md#sym-332371)

<a id="sym-332496"></a>

## UToolPresetProjectSettings::GetContainerName

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Public/ToolPresetSettings.h, строка 56 · function

```
FName UToolPresetProjectSettings::GetContainerName() const
```

Возвращает результат FName с аргументами "Project". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–56

```
56 Возвращает FName("Project")
```

<a id="sym-332497"></a>

## UToolPresetProjectSettings::GetCategoryName

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Public/ToolPresetSettings.h, строка 57 · function

```
FName UToolPresetProjectSettings::GetCategoryName() const
```

Возвращает результат FName с аргументами "Plugins". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–57

```
57 Возвращает FName("Plugins")
```

<a id="sym-332498"></a>

## UToolPresetProjectSettings::GetSectionName

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Public/ToolPresetSettings.h, строка 58 · function

```
FName UToolPresetProjectSettings::GetSectionName() const
```

Возвращает результат FName с аргументами "Interactive Tool Presets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–58

```
58 Возвращает FName("Interactive Tool Presets")
```

<a id="sym-332499"></a>

## UToolPresetProjectSettings::GetSectionText

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Public/ToolPresetSettings.h, строка 60 · function

```
FText UToolPresetProjectSettings::GetSectionText() const
```

Возвращает результат NSLOCTEXT с аргументами "ToolPresetSettings", "SectionText", "Interactive Tool Presets". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 60–60

```
60 Возвращает NSLOCTEXT("ToolPresetSettings", "SectionText", "Interactive Tool Presets")
```

<a id="sym-332500"></a>

## UToolPresetProjectSettings::GetSectionDescription

Plugins/Experimental/ToolPresets/Source/ToolPresetEditor/Public/ToolPresetSettings.h, строка 61 · function

```
FText UToolPresetProjectSettings::GetSectionDescription() const
```

Возвращает результат NSLOCTEXT с аргументами "ToolPresetSettings", "SectionDescription", "Manage preset settings at the project level.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 61–61

```
61 Возвращает NSLOCTEXT("ToolPresetSettings", "SectionDescription", "Manage preset settings at the project level.")
```

<a id="sym-332501"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 38 · function

```
END_DEFINE_SPEC(FAgentSkillSpec)
```

Границы Ctags · строки 38–304

```
42 Вызывает BeforeEach([this]() { MountPoint = "/Automation/"; FPackageName::RegisterMountPoint(*MountPoint, FPaths::AutomationTransientDir()); FAgentSkillDetails Details; Details.Instructions = DefaultInstructions; SkillPath = UAgentSkillToolset::CreateSkill( MountPoint, FString(TEXT("Test")), DefaultDescription, Details); UClass* AgentSkillClass = LoadObject<UClass>(nullptr, SkillPath); AgentSkill = Cast<UAgentSkill>(AgentSkillClass->GetDefaultObject()); PromptSkill = Cast<UAgentSkill>( UAgentSkillCustomPrompt::StaticClass()->GetDefaultObject()); PromptSkill->Description = FString(TEXT("CustomPrompt:")); })
60 Вызывает AfterEach([this]() { PromptSkill->Description.Empty(); PromptSkill = nullptr; AgentSkill = nullptr; SkillPath.Empty(); GEngine->ForceGarbageCollection(true); UEditorAssetLibrary::DeleteAsset(FString::Printf(TEXT("%sTest"), *MountPoint)); FPackageName::UnRegisterMountPoint(*MountPoint, FPaths::AutomationTransientDir()); MountPoint.Empty(); })
72 Вызывает It("Can create skills", [this]() { TestEqual( "Created", AgentSkill->Description, DefaultDescription); TestEqual( "Created", AgentSkill->Instructions, DefaultInstructions); })
80 Вызывает It("Won't create when given bad folder paths", [this]() { FAgentSkillDetails Details; TestEqual("BadPath", UAgentSkillToolset::CreateSkill( FString(), FString(), FString(), Details), FString()); })
87 Вызывает It("Won't create when given bad asset paths", [this]() { FAgentSkillDetails Details; TestEqual("BadPath", UAgentSkillToolset::CreateSkill( MountPoint, FString(), FString(), Details), FString()); })
94 Вызывает It("Won't create when given non-existant folders", [this]() { FAgentSkillDetails Details; TestEqual("BadPath", UAgentSkillToolset::CreateSkill( FString(TEXT("/Bad/Path")), FString(TEXT("Bad")), FString(), Details), FString()); })
101 Вызывает It("Can update skills", [this]() { FAgentSkillDetails Details; Details.Instructions = FString(TEXT("Foo bar")); UAgentSkillToolset::UpdateSkill(SkillPath, FString(TEXT("Bish bosh")), Details); TestEqual( "Created", AgentSkill->Description, FString(TEXT("Bish bosh"))); TestEqual( "Created", AgentSkill->Instructions, FString(TEXT("Foo bar"))); })
112 Вызывает It("Won't update when class does not exist", [this]() { FAgentSkillDetails Details; TestFalse("BadPath", UAgentSkillToolset::UpdateSkill( FString(TEXT("Does/Not/Exist_C")), FString(), Details)); })
119 Вызывает It("Won't update when class is not a skill", [this]() { FAgentSkillDetails Details; TestFalse("BadPath", UAgentSkillToolset::UpdateSkill( FString(TEXT("/Script/Engine.StaticMeshActor")), FString(), Details)); })
126 Вызывает It("Won't update native (C++) skills", [this]() { UClass* NativeSkillClass = UAgentSkillCustomPrompt::StaticClass(); TestTrue("Native skill class has CLASS_Native", NativeSkillClass->HasAnyClassFlags(CLASS_Native)); const FString OriginalDescription = PromptSkill->Description; const FString OriginalInstructions = PromptSkill->Instructions; FAgentSkillDetails Details; Details.Instructions = FString(TEXT("Mutated instructions")); TestFalse("Refused", UAgentSkillToolset::UpdateSkill( NativeSkillClass->GetPathName(), FString(TEXT("Mutated description")), Details)); TestEqual("Description unchanged", PromptSkill->Description, OriginalDescription); TestEqual("Instructions unchanged", PromptSkill->Instructions, OriginalInstructions); })
144 Вызывает It("Won't update transient skills", [this]() { UClass* TransientSkillClass = UAgentSkillTransient::StaticClass(); TestTrue("Transient skill class has RF_Transient", TransientSkillClass->HasAnyFlags(RF_Transient)); UAgentSkill* TransientSkill = Cast<UAgentSkill>(TransientSkillClass->GetDefaultObject()); const FString OriginalDescription = TransientSkill->Description; const FString OriginalInstructions = TransientSkill->Instructions; FAgentSkillDetails Details; Details.Instructions = FString(TEXT("Mutated instructions")); TestFalse("Refused", UAgentSkillToolset::UpdateSkill( TransientSkillClass->GetPathName(), FString(TEXT("Mutated description")), Details)); TestEqual("Description unchanged", TransientSkill->Description, OriginalDescription); TestEqual("Instructions unchanged", TransientSkill->Instructions, OriginalInstructions); })
164 Вызывает It("List skill summaries", [this]() { TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills(); // AgentSkill in a native class { FString* Description = Skills.Find(PromptSkill->GetClass()->GetPathName()); TestTrue("Summary", Description != nullptr); if (Description) { TestEqual("Summary", *Description, PromptSkill->Description); } } // AgentSkill in BP class. { FString* Description = Skills.Find(AgentSkill->GetClass()->GetPathName()); TestTrue("Summary", Description != nullptr); if (Description) { TestEqual("Summary", *Description, AgentSkill->Description); } } })
188 Вызывает It("Get skill details", [this]() { FString ClassName = AgentSkill->GetClass()->GetPathName(); TMap<FString, FAgentSkillDetails> Summaries = UAgentSkillToolset::GetSkills(TArray<FString>({ ClassName })); FAgentSkillDetails* Details = Summaries.Find(ClassName); TestTrue("Details", Details != nullptr); if (Details) { TestEqual("Details", Details->Instructions, AgentSkill->Instructions); } })
201 Вызывает It("Can't load non-existant skills", [this]() { TMap<FString, FAgentSkillDetails> Summaries = UAgentSkillToolset::GetSkills(TArray<FString>({ "DoesNotExist" })); TestEqual("Details", Summaries.Num(), 0); })
208 Вызывает It("Can customize prompt geneation", [this]() { TObjectPtr<UAgentSkill> AgentSkillCustom = NewObject<UAgentSkillCustomPrompt>(); AgentSkillCustom->Instructions = FString(TEXT("FooBar")); FAgentSkillDetails Details = AgentSkillCustom->GetDetails(); TestEqual("Details", Details.Instructions, FString(TEXT("FooBarBishBosh"))); })
216 Вызывает Describe("Filtering", [this]() { BeforeEach([this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); SavedAgentSkillBlockedNames = Settings->AgentSkillBlockedNames; SavedAgentSkillAllowedNames = Settings->AgentSkillAllowedNames; }); AfterEach([this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = SavedAgentSkillBlockedNames; Settings->AgentSkillAllowedNames = SavedAgentSkillAllowedNames; SavedAgentSkillBlockedNames.Empty(); SavedAgentSkillAllowedNames.Empty(); }); It("AgentSkillBlockedNames hides skills from ListSkills via simple substring", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = { TEXT("/Automation/") }; Settings->AgentSkillAllowedNames = {}; TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills(); TestFalse("Blocked", Skills.Contains(AgentSkill->GetClass()->GetPathName())); TestTrue("Other present", Skills.Contains(PromptSkill->GetClass()->GetPathName())); }); It("AgentSkillBlockedNames hides skills from GetSkills", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = { TEXT("Test") }; Settings->AgentSkillAllowedNames = {}; const FString ClassPath = AgentSkill->GetClass()->GetPathName(); TMap<FString, FAgentSkillDetails> Skills = UAgentSkillToolset::GetSkills(TArray<FString>({ ClassPath })); TestEqual("Blocked", Skills.Num(), 0); }); It("AgentSkillBlockedNames supports regex patterns", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = { TEXT("/Test_C$/") }; Settings->AgentSkillAllowedNames = {}; TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills(); TestFalse("Blocked", Skills.Contains(AgentSkill->GetClass()->GetPathName())); }); It("AgentSkillAllowedNames restricts ListSkills to matching skills", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = {}; Settings->AgentSkillAllowedNames = { TEXT("/Automation/") }; TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills(); TestTrue("Allowed", Skills.Contains(AgentSkill->GetClass()->GetPathName())); TestFalse("Other hidden", Skills.Contains(PromptSkill->GetClass()->GetPathName())); }); It("AgentSkillAllowedNames restricts GetSkills to matching skills", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = {}; Settings->AgentSkillAllowedNames = { TEXT("Nothing matches this") }; const FString ClassPath = AgentSkill->GetClass()->GetPathName(); TMap<FString, FAgentSkillDetails> Skills = UAgentSkillToolset::GetSkills(TArray<FString>({ ClassPath })); TestEqual("Hidden", Skills.Num(), 0); }); It("AgentSkillBlockedNames takes precedence over AgentSkillAllowedNames", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = { TEXT("Test") }; Settings->AgentSkillAllowedNames = { TEXT("Test") }; TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills(); TestFalse("Block wins", Skills.Contains(AgentSkill->GetClass()->GetPathName())); }); })
```

<a id="sym-332502"></a>

## END_DEFINE_SPEC::__anon3b836dd50102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 43 · function

```
END_DEFINE_SPEC::__anon3b836dd50102()
```

Лямбда AST · строки 43–58

```
42 Захват лямбды — [this]
44 Записывает в MountPoint значение "/Automation/"
45 Вызывает FPackageName::RegisterMountPoint(*MountPoint, FPaths::AutomationTransientDir())
47 Объявляет — FAgentSkillDetails Details;
48 Записывает в Details.Instructions значение DefaultInstructions
49 Записывает в SkillPath значение UAgentSkillToolset::CreateSkill( MountPoint, FString(TEXT("Test")), DefaultDescription, Details)
52 Объявляет — UClass* AgentSkillClass = LoadObject<UClass>(nullptr, SkillPath);
53 Записывает в AgentSkill значение Cast<UAgentSkill>(AgentSkillClass->GetDefaultObject())
55 Записывает в PromptSkill значение Cast<UAgentSkill>( UAgentSkillCustomPrompt::StaticClass()->GetDefaultObject())
57 Записывает в PromptSkill->Description значение FString(TEXT("CustomPrompt:"))
```

<a id="sym-332503"></a>

## END_DEFINE_SPEC::__anon3b836dd50202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 61 · function

```
END_DEFINE_SPEC::__anon3b836dd50202()
```

Лямбда AST · строки 61–70

```
60 Захват лямбды — [this]
62 Вызывает PromptSkill->Description.Empty()
63 Записывает в PromptSkill значение nullptr
64 Записывает в AgentSkill значение nullptr
65 Вызывает SkillPath.Empty()
66 Вызывает GEngine->ForceGarbageCollection(true)
67 Вызывает UEditorAssetLibrary::DeleteAsset(FString::Printf(TEXT("%sTest"), *MountPoint))
68 Вызывает FPackageName::UnRegisterMountPoint(*MountPoint, FPaths::AutomationTransientDir())
69 Вызывает MountPoint.Empty()
```

<a id="sym-332504"></a>

## END_DEFINE_SPEC::__anon3b836dd50302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 73 · function

```
END_DEFINE_SPEC::__anon3b836dd50302()
```

Лямбда AST · строки 73–78

```
72 Захват лямбды — [this]
74 Вызывает TestEqual( "Created", AgentSkill->Description, DefaultDescription)
76 Вызывает TestEqual( "Created", AgentSkill->Instructions, DefaultInstructions)
```

<a id="sym-332505"></a>

## END_DEFINE_SPEC::__anon3b836dd50402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 81 · function

```
END_DEFINE_SPEC::__anon3b836dd50402()
```

Лямбда AST · строки 81–85

```
80 Захват лямбды — [this]
82 Объявляет — FAgentSkillDetails Details;
83 Вызывает TestEqual("BadPath", UAgentSkillToolset::CreateSkill( FString(), FString(), FString(), Details), FString())
```

<a id="sym-332506"></a>

## END_DEFINE_SPEC::__anon3b836dd50502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 88 · function

```
END_DEFINE_SPEC::__anon3b836dd50502()
```

Лямбда AST · строки 88–92

```
87 Захват лямбды — [this]
89 Объявляет — FAgentSkillDetails Details;
90 Вызывает TestEqual("BadPath", UAgentSkillToolset::CreateSkill( MountPoint, FString(), FString(), Details), FString())
```

<a id="sym-332507"></a>

## END_DEFINE_SPEC::__anon3b836dd50602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 95 · function

```
END_DEFINE_SPEC::__anon3b836dd50602()
```

Лямбда AST · строки 95–99

```
94 Захват лямбды — [this]
96 Объявляет — FAgentSkillDetails Details;
97 Вызывает TestEqual("BadPath", UAgentSkillToolset::CreateSkill( FString(TEXT("/Bad/Path")), FString(TEXT("Bad")), FString(), Details), FString())
```

<a id="sym-332508"></a>

## END_DEFINE_SPEC::__anon3b836dd50702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 102 · function

```
END_DEFINE_SPEC::__anon3b836dd50702()
```

Лямбда AST · строки 102–110

```
101 Захват лямбды — [this]
103 Объявляет — FAgentSkillDetails Details;
104 Записывает в Details.Instructions значение FString(TEXT("Foo bar"))
105 Вызывает UAgentSkillToolset::UpdateSkill(SkillPath, FString(TEXT("Bish bosh")), Details)
106 Вызывает TestEqual( "Created", AgentSkill->Description, FString(TEXT("Bish bosh")))
108 Вызывает TestEqual( "Created", AgentSkill->Instructions, FString(TEXT("Foo bar")))
```

<a id="sym-332509"></a>

## END_DEFINE_SPEC::__anon3b836dd50802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 113 · function

```
END_DEFINE_SPEC::__anon3b836dd50802()
```

Лямбда AST · строки 113–117

```
112 Захват лямбды — [this]
114 Объявляет — FAgentSkillDetails Details;
115 Вызывает TestFalse("BadPath", UAgentSkillToolset::UpdateSkill( FString(TEXT("Does/Not/Exist_C")), FString(), Details))
```

<a id="sym-332510"></a>

## END_DEFINE_SPEC::__anon3b836dd50902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 120 · function

```
END_DEFINE_SPEC::__anon3b836dd50902()
```

Лямбда AST · строки 120–124

```
119 Захват лямбды — [this]
121 Объявляет — FAgentSkillDetails Details;
122 Вызывает TestFalse("BadPath", UAgentSkillToolset::UpdateSkill( FString(TEXT("/Script/Engine.StaticMeshActor")), FString(), Details))
```

<a id="sym-332511"></a>

## END_DEFINE_SPEC::__anon3b836dd50a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 127 · function

```
END_DEFINE_SPEC::__anon3b836dd50a02()
```

Лямбда AST · строки 127–142

```
126 Захват лямбды — [this]
128 Объявляет — UClass* NativeSkillClass = UAgentSkillCustomPrompt::StaticClass();
129 Вызывает TestTrue("Native skill class has CLASS_Native", NativeSkillClass->HasAnyClassFlags(CLASS_Native))
132 Объявляет — const FString OriginalDescription = PromptSkill->Description;
133 Объявляет — const FString OriginalInstructions = PromptSkill->Instructions;
135 Объявляет — FAgentSkillDetails Details;
136 Записывает в Details.Instructions значение FString(TEXT("Mutated instructions"))
137 Вызывает TestFalse("Refused", UAgentSkillToolset::UpdateSkill( NativeSkillClass->GetPathName(), FString(TEXT("Mutated description")), Details))
140 Вызывает TestEqual("Description unchanged", PromptSkill->Description, OriginalDescription)
141 Вызывает TestEqual("Instructions unchanged", PromptSkill->Instructions, OriginalInstructions)
```

<a id="sym-332512"></a>

## END_DEFINE_SPEC::__anon3b836dd50b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 145 · function

```
END_DEFINE_SPEC::__anon3b836dd50b02()
```

Лямбда AST · строки 145–162

```
144 Захват лямбды — [this]
146 Объявляет — UClass* TransientSkillClass = UAgentSkillTransient::StaticClass();
147 Вызывает TestTrue("Transient skill class has RF_Transient", TransientSkillClass->HasAnyFlags(RF_Transient))
150 Объявляет — UAgentSkill* TransientSkill = Cast<UAgentSkill>(TransientSkillClass->GetDefaultObject());
152 Объявляет — const FString OriginalDescription = TransientSkill->Description;
153 Объявляет — const FString OriginalInstructions = TransientSkill->Instructions;
155 Объявляет — FAgentSkillDetails Details;
156 Записывает в Details.Instructions значение FString(TEXT("Mutated instructions"))
157 Вызывает TestFalse("Refused", UAgentSkillToolset::UpdateSkill( TransientSkillClass->GetPathName(), FString(TEXT("Mutated description")), Details))
160 Вызывает TestEqual("Description unchanged", TransientSkill->Description, OriginalDescription)
161 Вызывает TestEqual("Instructions unchanged", TransientSkill->Instructions, OriginalInstructions)
```

<a id="sym-332513"></a>

## END_DEFINE_SPEC::__anon3b836dd50c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 165 · function

```
END_DEFINE_SPEC::__anon3b836dd50c02()
```

Лямбда AST · строки 165–186

```
164 Захват лямбды — [this]
166 Объявляет — TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills();
170 Объявляет — FString* Description = Skills.Find(PromptSkill->GetClass()->GetPathName());
171 Вызывает TestTrue("Summary", Description != nullptr)
172 Если (Description)
174   Вызывает TestEqual("Summary", *Description, PromptSkill->Description)
179 Объявляет — FString* Description = Skills.Find(AgentSkill->GetClass()->GetPathName());
180 Вызывает TestTrue("Summary", Description != nullptr)
181 Если (Description)
183   Вызывает TestEqual("Summary", *Description, AgentSkill->Description)
```

<a id="sym-332514"></a>

## END_DEFINE_SPEC::__anon3b836dd50d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 189 · function

```
END_DEFINE_SPEC::__anon3b836dd50d02()
```

Лямбда AST · строки 189–199

```
188 Захват лямбды — [this]
190 Объявляет — FString ClassName = AgentSkill->GetClass()->GetPathName();
191 Объявляет — TMap<FString, FAgentSkillDetails> Summaries = UAgentSkillToolset::GetSkills(TArray<FString>({ ClassName }));
193 Объявляет — FAgentSkillDetails* Details = Summaries.Find(ClassName);
194 Вызывает TestTrue("Details", Details != nullptr)
195 Если (Details)
197   Вызывает TestEqual("Details", Details->Instructions, AgentSkill->Instructions)
```

<a id="sym-332515"></a>

## END_DEFINE_SPEC::__anon3b836dd50e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 202 · function

```
END_DEFINE_SPEC::__anon3b836dd50e02()
```

Лямбда AST · строки 202–206

```
201 Захват лямбды — [this]
203 Объявляет — TMap<FString, FAgentSkillDetails> Summaries = UAgentSkillToolset::GetSkills(TArray<FString>({ "DoesNotExist" }));
205 Вызывает TestEqual("Details", Summaries.Num(), 0)
```

<a id="sym-332516"></a>

## END_DEFINE_SPEC::__anon3b836dd50f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 209 · function

```
END_DEFINE_SPEC::__anon3b836dd50f02()
```

Лямбда AST · строки 209–214

```
208 Захват лямбды — [this]
210 Объявляет — TObjectPtr<UAgentSkill> AgentSkillCustom = NewObject<UAgentSkillCustomPrompt>();
211 Записывает в AgentSkillCustom->Instructions значение FString(TEXT("FooBar"))
212 Объявляет — FAgentSkillDetails Details = AgentSkillCustom->GetDetails();
213 Вызывает TestEqual("Details", Details.Instructions, FString(TEXT("FooBarBishBosh")))
```

<a id="sym-332517"></a>

## END_DEFINE_SPEC::__anon3b836dd51002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 217 · function

```
END_DEFINE_SPEC::__anon3b836dd51002()
```

Лямбда AST · строки 217–303

```
216 Захват лямбды — [this]
218 Вызывает BeforeEach([this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); SavedAgentSkillBlockedNames = Settings->AgentSkillBlockedNames; SavedAgentSkillAllowedNames = Settings->AgentSkillAllowedNames; })
225 Вызывает AfterEach([this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = SavedAgentSkillBlockedNames; Settings->AgentSkillAllowedNames = SavedAgentSkillAllowedNames; SavedAgentSkillBlockedNames.Empty(); SavedAgentSkillAllowedNames.Empty(); })
234 Вызывает It("AgentSkillBlockedNames hides skills from ListSkills via simple substring", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = { TEXT("/Automation/") }; Settings->AgentSkillAllowedNames = {}; TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills(); TestFalse("Blocked", Skills.Contains(AgentSkill->GetClass()->GetPathName())); TestTrue("Other present", Skills.Contains(PromptSkill->GetClass()->GetPathName())); })
246 Вызывает It("AgentSkillBlockedNames hides skills from GetSkills", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = { TEXT("Test") }; Settings->AgentSkillAllowedNames = {}; const FString ClassPath = AgentSkill->GetClass()->GetPathName(); TMap<FString, FAgentSkillDetails> Skills = UAgentSkillToolset::GetSkills(TArray<FString>({ ClassPath })); TestEqual("Blocked", Skills.Num(), 0); })
258 Вызывает It("AgentSkillBlockedNames supports regex patterns", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = { TEXT("/Test_C$/") }; Settings->AgentSkillAllowedNames = {}; TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills(); TestFalse("Blocked", Skills.Contains(AgentSkill->GetClass()->GetPathName())); })
268 Вызывает It("AgentSkillAllowedNames restricts ListSkills to matching skills", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = {}; Settings->AgentSkillAllowedNames = { TEXT("/Automation/") }; TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills(); TestTrue("Allowed", Skills.Contains(AgentSkill->GetClass()->GetPathName())); TestFalse("Other hidden", Skills.Contains(PromptSkill->GetClass()->GetPathName())); })
281 Вызывает It("AgentSkillAllowedNames restricts GetSkills to matching skills", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = {}; Settings->AgentSkillAllowedNames = { TEXT("Nothing matches this") }; const FString ClassPath = AgentSkill->GetClass()->GetPathName(); TMap<FString, FAgentSkillDetails> Skills = UAgentSkillToolset::GetSkills(TArray<FString>({ ClassPath })); TestEqual("Hidden", Skills.Num(), 0); })
293 Вызывает It("AgentSkillBlockedNames takes precedence over AgentSkillAllowedNames", [this]() { UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>(); Settings->AgentSkillBlockedNames = { TEXT("Test") }; Settings->AgentSkillAllowedNames = { TEXT("Test") }; TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills(); TestFalse("Block wins", Skills.Contains(AgentSkill->GetClass()->GetPathName())); })
```

<a id="sym-332518"></a>

## END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 219 · function

```
END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51102()
```

Лямбда AST · строки 219–223

```
218 Захват лямбды — [this]
220 Объявляет — UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>();
221 Записывает в SavedAgentSkillBlockedNames значение Settings->AgentSkillBlockedNames
222 Записывает в SavedAgentSkillAllowedNames значение Settings->AgentSkillAllowedNames
```

<a id="sym-332519"></a>

## END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 226 · function

```
END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51202()
```

Лямбда AST · строки 226–232

```
225 Захват лямбды — [this]
227 Объявляет — UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>();
228 Записывает в Settings->AgentSkillBlockedNames значение SavedAgentSkillBlockedNames
229 Записывает в Settings->AgentSkillAllowedNames значение SavedAgentSkillAllowedNames
230 Вызывает SavedAgentSkillBlockedNames.Empty()
231 Вызывает SavedAgentSkillAllowedNames.Empty()
```

<a id="sym-332520"></a>

## END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 235 · function

```
END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51302()
```

Лямбда AST · строки 235–244

```
234 Захват лямбды — [this]
236 Объявляет — UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>();
237 Записывает в Settings->AgentSkillBlockedNames значение { TEXT("/Automation/") }
238 Записывает в Settings->AgentSkillAllowedNames значение {}
240 Объявляет — TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills();
241 Вызывает TestFalse("Blocked", Skills.Contains(AgentSkill->GetClass()->GetPathName()))
242 Вызывает TestTrue("Other present", Skills.Contains(PromptSkill->GetClass()->GetPathName()))
```

<a id="sym-332521"></a>

## END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 247 · function

```
END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51402()
```

Лямбда AST · строки 247–256

```
246 Захват лямбды — [this]
248 Объявляет — UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>();
249 Записывает в Settings->AgentSkillBlockedNames значение { TEXT("Test") }
250 Записывает в Settings->AgentSkillAllowedNames значение {}
252 Объявляет — const FString ClassPath = AgentSkill->GetClass()->GetPathName();
253 Объявляет — TMap<FString, FAgentSkillDetails> Skills = UAgentSkillToolset::GetSkills(TArray<FString>({ ClassPath }));
255 Вызывает TestEqual("Blocked", Skills.Num(), 0)
```

<a id="sym-332522"></a>

## END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 259 · function

```
END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51502()
```

Лямбда AST · строки 259–266

```
258 Захват лямбды — [this]
260 Объявляет — UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>();
261 Записывает в Settings->AgentSkillBlockedNames значение { TEXT("/Test_C$/") }
262 Записывает в Settings->AgentSkillAllowedNames значение {}
264 Объявляет — TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills();
265 Вызывает TestFalse("Blocked", Skills.Contains(AgentSkill->GetClass()->GetPathName()))
```

<a id="sym-332523"></a>

## END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 269 · function

```
END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51602()
```

Лямбда AST · строки 269–279

```
268 Захват лямбды — [this]
270 Объявляет — UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>();
271 Записывает в Settings->AgentSkillBlockedNames значение {}
272 Записывает в Settings->AgentSkillAllowedNames значение { TEXT("/Automation/") }
274 Объявляет — TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills();
275 Вызывает TestTrue("Allowed", Skills.Contains(AgentSkill->GetClass()->GetPathName()))
277 Вызывает TestFalse("Other hidden", Skills.Contains(PromptSkill->GetClass()->GetPathName()))
```

<a id="sym-332524"></a>

## END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 282 · function

```
END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51702()
```

Лямбда AST · строки 282–291

```
281 Захват лямбды — [this]
283 Объявляет — UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>();
284 Записывает в Settings->AgentSkillBlockedNames значение {}
285 Записывает в Settings->AgentSkillAllowedNames значение { TEXT("Nothing matches this") }
287 Объявляет — const FString ClassPath = AgentSkill->GetClass()->GetPathName();
288 Объявляет — TMap<FString, FAgentSkillDetails> Skills = UAgentSkillToolset::GetSkills(TArray<FString>({ ClassPath }));
290 Вызывает TestEqual("Hidden", Skills.Num(), 0)
```

<a id="sym-332525"></a>

## END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.cpp, строка 294 · function

```
END_DEFINE_SPEC::__anon3b836dd51002::__anon3b836dd51802()
```

Лямбда AST · строки 294–302

```
293 Захват лямбды — [this]
295 Объявляет — UToolsetRegistrySettings* Settings = GetMutableDefault<UToolsetRegistrySettings>();
296 Записывает в Settings->AgentSkillBlockedNames значение { TEXT("Test") }
297 Записывает в Settings->AgentSkillAllowedNames значение { TEXT("Test") }
299 Объявляет — TMap<FString, FString> Skills = UAgentSkillToolset::ListSkills();
300 Вызывает TestFalse("Block wins", Skills.Contains(AgentSkill->GetClass()->GetPathName()))
```

<a id="sym-332526"></a>

## UAgentSkillCustomPrompt::GeneratePrompt_Implementation

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/AgentSkillsTest.h, строка 17 · function

```
FString UAgentSkillCustomPrompt::GeneratePrompt_Implementation(const FString & InitialInstructions) const
```

AST · строки 17–20

```
19 Возвращает InitialInstructions + FString(TEXT("BishBosh"))
```

<a id="sym-332527"></a>

## TestColorSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 15 · prototype

```
BEGIN_DEFINE_SPEC (FToolsetColorConverterSpec,"AI.ToolsetRegistry.ColorConverterSpec",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void TestColorSchema(const TSharedPtr<FJsonObject> & Schema,bool HasMax)
```

Реализация для этой записи пока не установлена.

<a id="sym-332528"></a>

## TestColorData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 16 · prototype

```
void TestColorData(const TSharedPtr<FJsonObject> & Schema,const FColor & Expected)
```

Реализация для этой записи пока не установлена.

<a id="sym-332529"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 17 · function

```
END_DEFINE_SPEC(FToolsetColorConverterSpec)
```

Границы Ctags · строки 17–58

```
21 Если (!TestTrue("Schema", Schema.IsValid()))
21   Завершает вызов без значения
23 Объявляет — FString Type;
24 Вызывает TestTrue("Type", Schema->TryGetStringField(TEXT("type"), Type))
25 Вызывает TestEqual("Type", Type, FString(TEXT("object")))
27 Объявляет — FString Title;
28 Вызывает TestTrue("Title", Schema->TryGetStringField(TEXT("title"), Title))
29 Вызывает TestEqual("Title", Title, FString(TEXT("LinearColor")))
31 Вызывает TestFalse("Description", Schema->HasField(TEXT("description")))
33 Объявляет — const TSharedPtr<FJsonObject>* Properties = nullptr;
34 Если (!(TestTrue("Properties", Schema->TryGetObjectField(TEXT("properties"), Properties)) && Properties))
37   Завершает вызов без значения
39 Объявляет — TArray<FString> PropertyNames({ "r", "g", "b", "a" });
40 Перебор — for (const auto& Name : PropertyNames)
42   Объявляет — const TSharedPtr<FJsonObject>* Property = nullptr;
43   Если (!(TestTrue("Property", Properties->Get()->TryGetObjectField(Name, Property)) && Property))
46     Переходит к следующей итерации — continue;
48   Вызывает TestEqual("Property", Property->Get()->GetStringField( TEXT("type")), FString(TEXT("number")))
50   Вызывает TestEqual("Property", Property->Get()->GetNumberField( TEXT("minimum")), 0.0)
52   Если (HasMax)
54     Вызывает TestEqual("Property", Property->Get()->GetNumberField( TEXT("maximum")), 1.0)
```

<a id="sym-332530"></a>

## FToolsetColorConverterSpec::TestColorData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 60 · function

```
void FToolsetColorConverterSpec::TestColorData(const TSharedPtr<FJsonObject> & Schema,const FColor & Expected)
```

AST · строки 60–82

```
63 Если (!TestTrue("Schema", Schema.IsValid()))
63   Завершает вызов без значения
65 Объявляет — const FLinearColor LinearExpected = Expected.ReinterpretAsLinear();
67 Объявляет — float R;
68 Вызывает TestTrue("Color", Schema->TryGetNumberField(TEXT("r"), R))
69 Вызывает TestEqual("Color", R, LinearExpected.R, 2e-3f)
71 Объявляет — float G;
72 Вызывает TestTrue("Color", Schema->TryGetNumberField(TEXT("g"), G))
73 Вызывает TestEqual("Color", G, LinearExpected.G, 2e-3f)
75 Объявляет — float B;
76 Вызывает TestTrue("Color", Schema->TryGetNumberField(TEXT("b"), B))
77 Вызывает TestEqual("Color", B, LinearExpected.B, 2e-3f)
79 Объявляет — float A;
80 Вызывает TestTrue("Color", Schema->TryGetNumberField(TEXT("a"), A))
81 Вызывает TestEqual("Color", A, LinearExpected.A, 2e-3f)
```

<a id="sym-332531"></a>

## FToolsetColorConverterSpec::Define

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 84 · function

```
void FToolsetColorConverterSpec::Define()
```

AST · строки 84–176

```
86 Объявляет — using namespace UE::ToolsetRegistry::Internal;
87 Объявляет — using namespace UE::ToolsetRegistry::Internal::ToolsetJson;
89 Вызывает It("Converts FColor property to FLinearColor schema", [this]() { UStruct* Struct = FColorConverterTest::StaticStruct(); FProperty* Prop = Struct->FindPropertyByName("TestColor"); const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop); TestColorSchema(Schema, true); })
97 Вызывает It("Converts FColor property to and from JSON", [this]() { FColorConverterTest TestIn; TestIn.TestColor = FColor(10, 20, 30, 40); UStruct* Struct = FColorConverterTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName("TestColor"); TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestColor); TestColorData(OutJson->AsObject(), TestIn.TestColor); FColorConverterTest TestOut; TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestColor)); TestEqual("ColorCheck", TestIn.TestColor, TestOut.TestColor); })
113 Вызывает It("Converts FLinearColor property to FLinearColor schema", [this]() { UStruct* Struct = FColorConverterTest::StaticStruct(); FProperty* Prop = Struct->FindPropertyByName("TestLinearColor"); const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop); TestColorSchema(Schema, false); })
121 Вызывает It("Converts FLinearColor property to and from JSON", [this]() { FColorConverterTest TestIn; TestIn.TestLinearColor = FLinearColor(0.1f, 0.2f, 0.3f, 0.4f); UStruct* Struct = FColorConverterTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName("TestLinearColor"); TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestLinearColor); TestColorData(OutJson->AsObject(), TestIn.TestLinearColor.ToFColor(false)); FColorConverterTest TestOut; TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestLinearColor)); TestEqual("ColorCheck", TestIn.TestLinearColor, TestOut.TestLinearColor); })
137 Вызывает It("Can read color defaults", [this]() { UFunction* FunctionPtr = UColorConverterTestObject::StaticClass()->FindFunctionByName("TestDefault"); const TSharedPtr<FJsonObject> Schema = StructToJsonSchema(FunctionPtr); if (!TestTrue("Schema", Schema.IsValid())) return; const TSharedPtr<FJsonObject>* InputSchema = nullptr; if (!(TestTrue("Input", Schema->TryGetObjectField(TEXT("inputSchema"), InputSchema)) && InputSchema)) { return; } TestFalse("NoRequired", InputSchema->Get()->HasField(TEXT("required"))); const TSharedPtr<FJsonObject>* Properties = nullptr; if (!(TestTrue("Properties", InputSchema->Get()->TryGetObjectField(TEXT("properties"), Properties)) && Properties)) { return; } const TSharedPtr<FJsonObject>* TestColor = nullptr; if (!(TestTrue("testColor", Properties->Get()->TryGetObjectField(TEXT("testColor"), TestColor)) && TestColor)) { return; } TestColorData(TestColor->Get()->GetObjectField(TEXT("default")), FColor(10, 20, 30, 40)); const TSharedPtr<FJsonObject>* TestLinearColor = nullptr; if (!(TestTrue("testLinearColor", Properties->Get()->TryGetObjectField(TEXT("testLinearColor"), TestLinearColor)) && TestLinearColor)) { return; } TestColorData( TestLinearColor->Get()->GetObjectField(TEXT("default")), FLinearColor(0.1f, 0.2f, 0.3f, 0.4f).ToFColor(false)); })
```

<a id="sym-332532"></a>

## FToolsetColorConverterSpec::Define::__anonca0a3dcb0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 90 · function

```
FToolsetColorConverterSpec::Define::__anonca0a3dcb0102()
```

Лямбда AST · строки 90–95

```
89 Захват лямбды — [this]
91 Объявляет — UStruct* Struct = FColorConverterTest::StaticStruct();
92 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestColor");
93 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop);
94 Вызывает TestColorSchema(Schema, true)
```

<a id="sym-332533"></a>

## FToolsetColorConverterSpec::Define::__anonca0a3dcb0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 98 · function

```
FToolsetColorConverterSpec::Define::__anonca0a3dcb0202()
```

Лямбда AST · строки 98–111

```
97 Захват лямбды — [this]
99 Объявляет — FColorConverterTest TestIn;
100 Записывает в TestIn.TestColor значение FColor(10, 20, 30, 40)
102 Объявляет — UStruct* Struct = FColorConverterTest::StaticStruct();
103 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestColor");
105 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestColor);
106 Вызывает TestColorData(OutJson->AsObject(), TestIn.TestColor)
108 Объявляет — FColorConverterTest TestOut;
109 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestColor))
110 Вызывает TestEqual("ColorCheck", TestIn.TestColor, TestOut.TestColor)
```

<a id="sym-332534"></a>

## FToolsetColorConverterSpec::Define::__anonca0a3dcb0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 114 · function

```
FToolsetColorConverterSpec::Define::__anonca0a3dcb0302()
```

Лямбда AST · строки 114–119

```
113 Захват лямбды — [this]
115 Объявляет — UStruct* Struct = FColorConverterTest::StaticStruct();
116 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestLinearColor");
117 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop);
118 Вызывает TestColorSchema(Schema, false)
```

<a id="sym-332535"></a>

## FToolsetColorConverterSpec::Define::__anonca0a3dcb0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 122 · function

```
FToolsetColorConverterSpec::Define::__anonca0a3dcb0402()
```

Лямбда AST · строки 122–135

```
121 Захват лямбды — [this]
123 Объявляет — FColorConverterTest TestIn;
124 Записывает в TestIn.TestLinearColor значение FLinearColor(0.1f, 0.2f, 0.3f, 0.4f)
126 Объявляет — UStruct* Struct = FColorConverterTest::StaticStruct();
127 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestLinearColor");
129 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestLinearColor);
130 Вызывает TestColorData(OutJson->AsObject(), TestIn.TestLinearColor.ToFColor(false))
132 Объявляет — FColorConverterTest TestOut;
133 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestLinearColor))
134 Вызывает TestEqual("ColorCheck", TestIn.TestLinearColor, TestOut.TestLinearColor)
```

<a id="sym-332536"></a>

## FToolsetColorConverterSpec::Define::__anonca0a3dcb0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.cpp, строка 138 · function

```
FToolsetColorConverterSpec::Define::__anonca0a3dcb0502()
```

Лямбда AST · строки 138–175

```
137 Захват лямбды — [this]
139 Объявляет — UFunction* FunctionPtr = UColorConverterTestObject::StaticClass()->FindFunctionByName("TestDefault");
140 Объявляет — const TSharedPtr<FJsonObject> Schema = StructToJsonSchema(FunctionPtr);
141 Если (!TestTrue("Schema", Schema.IsValid()))
141   Завершает вызов без значения
143 Объявляет — const TSharedPtr<FJsonObject>* InputSchema = nullptr;
144 Если (!(TestTrue("Input", Schema->TryGetObjectField(TEXT("inputSchema"), InputSchema)) && InputSchema))
147   Завершает вызов без значения
150 Вызывает TestFalse("NoRequired", InputSchema->Get()->HasField(TEXT("required")))
152 Объявляет — const TSharedPtr<FJsonObject>* Properties = nullptr;
153 Если (!(TestTrue("Properties", InputSchema->Get()->TryGetObjectField(TEXT("properties"), Properties)) && Properties))
156   Завершает вызов без значения
159 Объявляет — const TSharedPtr<FJsonObject>* TestColor = nullptr;
160 Если (!(TestTrue("testColor", Properties->Get()->TryGetObjectField(TEXT("testColor"), TestColor)) && TestColor))
163   Завершает вызов без значения
165 Вызывает TestColorData(TestColor->Get()->GetObjectField(TEXT("default")), FColor(10, 20, 30, 40))
167 Объявляет — const TSharedPtr<FJsonObject>* TestLinearColor = nullptr;
168 Если (!(TestTrue("testLinearColor", Properties->Get()->TryGetObjectField(TEXT("testLinearColor"), TestLinearColor)) && TestLinearColor))
171   Завершает вызов без значения
173 Вызывает TestColorData( TestLinearColor->Get()->GetObjectField(TEXT("default")), FLinearColor(0.1f, 0.2f, 0.3f, 0.4f).ToFColor(false))
```

<a id="sym-332537"></a>

## UColorConverterTestObject::TestDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ColorConverterTest.h, строка 16 · function

```
void UColorConverterTestObject::TestDefault(FColor TestColor=FColor (10,20,30,40),FLinearColor TestLinearColor=FLinearColor (0.1f,0.2f,0.3f,0.4f))
```

AST · строки 16–18

```
18 Пустое тело функции.
```

<a id="sym-332538"></a>

## UE::ToolsetRegistry::__anond921977b0111::FCallCounter::Call

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 22 · function

```
void UE::ToolsetRegistry::__anond921977b0111::FCallCounter::Call()
```

AST · строки 22–25

```
24 Операция — CallCount++
```

<a id="sym-332539"></a>

## UE::ToolsetRegistry::__anond921977b0111::FCallCounter::Callable

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 27 · function

```
TFunction<void ()> UE::ToolsetRegistry::__anond921977b0111::FCallCounter::Callable()
```

AST · строки 27–30

```
29 Возвращает [this]() -> void { Call(); }
```

<a id="sym-332540"></a>

## UE::ToolsetRegistry::__anond921977b0111::FCallCounter::Callable::__anond921977b0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 29 · function

```
void UE::ToolsetRegistry::__anond921977b0111::FCallCounter::Callable::__anond921977b0202()
```

Лямбда AST · строки 29–29

```
29 Захват лямбды — [this]
29 Вызывает Call()
```

<a id="sym-332541"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 38 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC(FToolsetRegistryDelegateHandleRaii)
```

Границы Ctags · строки 38–139

```
42 Вызывает Describe(TEXT("TDelegateHandleRaii"), [this] { It(TEXT("can construct a container attached to a delegate handle"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; auto RawDelegateHandle = OnTest.AddLambda(CallCounter.Callable()); auto RawDelegateHandleToMove = RawDelegateHandle; TDelegateHandleRaii Handle(OnTest, MoveTemp(RawDelegateHandleToMove)); (void)TestEqual(TEXT("Delegate handle"), Handle.Get(), RawDelegateHandle); }); It(TEXT("can construct a container that references an invalid handle"), [this] { FToolsetRegistryOnTest OnTest; FDelegateHandle RawDelegateHandle; TDelegateHandleRaii Handle(OnTest, MoveTemp(RawDelegateHandle)); (void)TestFalse( TEXT("Delegate handle is not valid"), Handle.Get().IsValid()); }); It(TEXT("should unregister a delegate handler on reset"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; TDelegateHandleRaii Handle( OnTest, OnTest.AddLambda(CallCounter.Callable())); OnTest.Broadcast(); (void)TestEqual(TEXT("Called once"), CallCounter.CallCount, 1); Handle.Reset(); OnTest.Broadcast(); (void)TestEqual(TEXT("Still called once"), CallCounter.CallCount, 1); (void)TestFalse( TEXT("Delegate handle is not valid"), Handle.Get().IsValid()); }); It(TEXT("should unregister a delegate handler on destruction"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; { TDelegateHandleRaii Handle( OnTest, OnTest.AddLambda(CallCounter.Callable())); OnTest.Broadcast(); (void)TestEqual(TEXT("Called once"), CallCounter.CallCount, 1); } OnTest.Broadcast(); (void)TestEqual(TEXT("Still called once"), CallCounter.CallCount, 1); }); })
96 Вызывает Describe(TEXT("FDelegateHandleRaii::Create"), [this] { It(TEXT("should create a container attached to a delegate handle"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; auto RawDelegateHandle = OnTest.AddLambda(CallCounter.Callable()); auto RawDelegateHandleToMove = RawDelegateHandle; auto Handle = FDelegateHandleRaii::Create( OnTest, MoveTemp(RawDelegateHandleToMove)); if (!TestTrue(TEXT("Handle created"), Handle.IsValid())) return; (void)TestEqual(TEXT("Delegate handle"), Handle->Get(), RawDelegateHandle); }); })
112 Вызывает Describe(TEXT("FDelegateHandleRaii::IsValid"), [this] { It(TEXT("should return false if it does not reference a valid pointer"), [this] { FDelegateHandleRaii Handle; (void)TestFalse(TEXT("Not valid on construction"), Handle.IsValid()); }); It(TEXT("should return true if it references a valid pointer and handle"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; auto Handle = FDelegateHandleRaii::Create( OnTest, OnTest.AddLambda(CallCounter.Callable())); (void)TestTrue(TEXT("Valid after create"), Handle.IsValid()); }); It(TEXT("should return false if it references an invalid handle"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; auto Handle = FDelegateHandleRaii::Create( OnTest, OnTest.AddLambda(CallCounter.Callable())); Handle->Reset(); (void)TestFalse(TEXT("Not valid after reset"), Handle.IsValid()); }); })
```

<a id="sym-332542"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 43 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302
```

Лямбда AST · строки 43–94

```
42 Захват лямбды — [this]
44 Вызывает It(TEXT("can construct a container attached to a delegate handle"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; auto RawDelegateHandle = OnTest.AddLambda(CallCounter.Callable()); auto RawDelegateHandleToMove = RawDelegateHandle; TDelegateHandleRaii Handle(OnTest, MoveTemp(RawDelegateHandleToMove)); (void)TestEqual(TEXT("Delegate handle"), Handle.Get(), RawDelegateHandle); })
54 Вызывает It(TEXT("can construct a container that references an invalid handle"), [this] { FToolsetRegistryOnTest OnTest; FDelegateHandle RawDelegateHandle; TDelegateHandleRaii Handle(OnTest, MoveTemp(RawDelegateHandle)); (void)TestFalse( TEXT("Delegate handle is not valid"), Handle.Get().IsValid()); })
63 Вызывает It(TEXT("should unregister a delegate handler on reset"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; TDelegateHandleRaii Handle( OnTest, OnTest.AddLambda(CallCounter.Callable())); OnTest.Broadcast(); (void)TestEqual(TEXT("Called once"), CallCounter.CallCount, 1); Handle.Reset(); OnTest.Broadcast(); (void)TestEqual(TEXT("Still called once"), CallCounter.CallCount, 1); (void)TestFalse( TEXT("Delegate handle is not valid"), Handle.Get().IsValid()); })
80 Вызывает It(TEXT("should unregister a delegate handler on destruction"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; { TDelegateHandleRaii Handle( OnTest, OnTest.AddLambda(CallCounter.Callable())); OnTest.Broadcast(); (void)TestEqual(TEXT("Called once"), CallCounter.CallCount, 1); } OnTest.Broadcast(); (void)TestEqual(TEXT("Still called once"), CallCounter.CallCount, 1); })
```

<a id="sym-332543"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302::__anond921977b0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 45 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302::__anond921977b0402
```

Лямбда AST · строки 45–52

```
44 Захват лямбды — [this]
46 Объявляет — FToolsetRegistryOnTest OnTest;
47 Объявляет — FCallCounter CallCounter;
48 Объявляет — auto RawDelegateHandle = OnTest.AddLambda(CallCounter.Callable());
49 Объявляет — auto RawDelegateHandleToMove = RawDelegateHandle;
50 Объявляет — TDelegateHandleRaii Handle(OnTest, MoveTemp(RawDelegateHandleToMove));
51 Операция — (void)TestEqual(TEXT("Delegate handle"), Handle.Get(), RawDelegateHandle)
```

<a id="sym-332544"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302::__anond921977b0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 55 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302::__anond921977b0502
```

Лямбда AST · строки 55–61

```
54 Захват лямбды — [this]
56 Объявляет — FToolsetRegistryOnTest OnTest;
57 Объявляет — FDelegateHandle RawDelegateHandle;
58 Объявляет — TDelegateHandleRaii Handle(OnTest, MoveTemp(RawDelegateHandle));
59 Операция — (void)TestFalse( TEXT("Delegate handle is not valid"), Handle.Get().IsValid())
```

<a id="sym-332545"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302::__anond921977b0602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 64 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302::__anond921977b0602
```

Лямбда AST · строки 64–78

```
63 Захват лямбды — [this]
65 Объявляет — FToolsetRegistryOnTest OnTest;
66 Объявляет — FCallCounter CallCounter;
67 Объявляет — TDelegateHandleRaii Handle( OnTest, OnTest.AddLambda(CallCounter.Callable()));
69 Вызывает OnTest.Broadcast()
70 Операция — (void)TestEqual(TEXT("Called once"), CallCounter.CallCount, 1)
71 Вызывает Handle.Reset()
73 Вызывает OnTest.Broadcast()
74 Операция — (void)TestEqual(TEXT("Still called once"), CallCounter.CallCount, 1)
75 Операция — (void)TestFalse( TEXT("Delegate handle is not valid"), Handle.Get().IsValid())
```

<a id="sym-332546"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302::__anond921977b0702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 81 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0302::__anond921977b0702
```

Лямбда AST · строки 81–93

```
80 Захват лямбды — [this]
82 Объявляет — FToolsetRegistryOnTest OnTest;
83 Объявляет — FCallCounter CallCounter;
85 Объявляет — TDelegateHandleRaii Handle( OnTest, OnTest.AddLambda(CallCounter.Callable()));
87 Вызывает OnTest.Broadcast()
88 Операция — (void)TestEqual(TEXT("Called once"), CallCounter.CallCount, 1)
91 Вызывает OnTest.Broadcast()
92 Операция — (void)TestEqual(TEXT("Still called once"), CallCounter.CallCount, 1)
```

<a id="sym-332547"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 97 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0802
```

Лямбда AST · строки 97–110

```
96 Захват лямбды — [this]
98 Вызывает It(TEXT("should create a container attached to a delegate handle"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; auto RawDelegateHandle = OnTest.AddLambda(CallCounter.Callable()); auto RawDelegateHandleToMove = RawDelegateHandle; auto Handle = FDelegateHandleRaii::Create( OnTest, MoveTemp(RawDelegateHandleToMove)); if (!TestTrue(TEXT("Handle created"), Handle.IsValid())) return; (void)TestEqual(TEXT("Delegate handle"), Handle->Get(), RawDelegateHandle); })
```

<a id="sym-332548"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0802::__anond921977b0902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 99 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0802::__anond921977b0902
```

Лямбда AST · строки 99–109

```
98 Захват лямбды — [this]
100 Объявляет — FToolsetRegistryOnTest OnTest;
101 Объявляет — FCallCounter CallCounter;
102 Объявляет — auto RawDelegateHandle = OnTest.AddLambda(CallCounter.Callable());
103 Объявляет — auto RawDelegateHandleToMove = RawDelegateHandle;
104 Объявляет — auto Handle = FDelegateHandleRaii::Create( OnTest, MoveTemp(RawDelegateHandleToMove));
106 Если (!TestTrue(TEXT("Handle created"), Handle.IsValid()))
106   Завершает вызов без значения
107 Операция — (void)TestEqual(TEXT("Delegate handle"), Handle->Get(), RawDelegateHandle)
```

<a id="sym-332549"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 113 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0a02
```

Лямбда AST · строки 113–138

```
112 Захват лямбды — [this]
114 Вызывает It(TEXT("should return false if it does not reference a valid pointer"), [this] { FDelegateHandleRaii Handle; (void)TestFalse(TEXT("Not valid on construction"), Handle.IsValid()); })
120 Вызывает It(TEXT("should return true if it references a valid pointer and handle"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; auto Handle = FDelegateHandleRaii::Create( OnTest, OnTest.AddLambda(CallCounter.Callable())); (void)TestTrue(TEXT("Valid after create"), Handle.IsValid()); })
129 Вызывает It(TEXT("should return false if it references an invalid handle"), [this] { FToolsetRegistryOnTest OnTest; FCallCounter CallCounter; auto Handle = FDelegateHandleRaii::Create( OnTest, OnTest.AddLambda(CallCounter.Callable())); Handle->Reset(); (void)TestFalse(TEXT("Not valid after reset"), Handle.IsValid()); })
```

<a id="sym-332550"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0a02::__anond921977b0b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 115 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0a02::__anond921977b0b02
```

Лямбда AST · строки 115–118

```
114 Захват лямбды — [this]
116 Объявляет — FDelegateHandleRaii Handle;
117 Операция — (void)TestFalse(TEXT("Not valid on construction"), Handle.IsValid())
```

<a id="sym-332551"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0a02::__anond921977b0c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 121 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0a02::__anond921977b0c02
```

Лямбда AST · строки 121–127

```
120 Захват лямбды — [this]
122 Объявляет — FToolsetRegistryOnTest OnTest;
123 Объявляет — FCallCounter CallCounter;
124 Объявляет — auto Handle = FDelegateHandleRaii::Create( OnTest, OnTest.AddLambda(CallCounter.Callable()));
126 Операция — (void)TestTrue(TEXT("Valid after create"), Handle.IsValid())
```

<a id="sym-332552"></a>

## UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0a02::__anond921977b0d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/DelegateHandleTest.cpp, строка 130 · function

```
UE::ToolsetRegistry::END_DEFINE_SPEC::__anond921977b0a02::__anond921977b0d02
```

Лямбда AST · строки 130–137

```
129 Захват лямбды — [this]
131 Объявляет — FToolsetRegistryOnTest OnTest;
132 Объявляет — FCallCounter CallCounter;
133 Объявляет — auto Handle = FDelegateHandleRaii::Create( OnTest, OnTest.AddLambda(CallCounter.Callable()));
135 Вызывает Handle->Reset()
136 Операция — (void)TestFalse(TEXT("Not valid after reset"), Handle.IsValid())
```

<a id="sym-332553"></a>

## UE::ToolsetRegistry::FFakeConverter::FFakeConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.cpp, строка 11 · prototype

```
UE::ToolsetRegistry::FFakeConverter::FFakeConverter()
```

Явное объявление · строки 11–11

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-332554"></a>

## UE::ToolsetRegistry::FFakeConverter::~FFakeConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.cpp, строка 13 · prototype

```
UE::ToolsetRegistry::FFakeConverter::~FFakeConverter()
```

Явное объявление · строки 13–13

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-332555"></a>

## UE::ToolsetRegistry::FFakeConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.cpp, строка 15 · function

```
FString UE::ToolsetRegistry::FFakeConverter::GetName() const
```

AST · строки 15–19

```
17 Объявляет — static FString Name(TEXT("FakeConverter"));
18 Возвращает Name
```

<a id="sym-332556"></a>

## UE::ToolsetRegistry::FFakeConverter::FFakeConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.h, строка 30 · prototype

```
UE_API UE::ToolsetRegistry::FFakeConverter::FFakeConverter()
```

[Разбор связанной реализации](symbols-0333.md#sym-332553)

<a id="sym-332557"></a>

## UE::ToolsetRegistry::FFakeConverter::~FFakeConverter

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.h, строка 31 · prototype

```
UE_API UE::ToolsetRegistry::FFakeConverter::~FFakeConverter()
```

[Разбор связанной реализации](symbols-0333.md#sym-332554)

<a id="sym-332558"></a>

## UE::ToolsetRegistry::FFakeConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.h, строка 34 · prototype

```
FString UE::ToolsetRegistry::FFakeConverter::GetName() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332555)

Комментарий исходника

```
Returns the name of the converter
```

<a id="sym-332559"></a>

## UE::ToolsetRegistry::FFakeConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.h, строка 36 · function

```
bool UE::ToolsetRegistry::FFakeConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

AST · строки 36–39

```
38 Возвращает CastField<FNumericProperty>(Property) != nullptr
```

<a id="sym-332560"></a>

## UE::ToolsetRegistry::FFakeConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.h, строка 41 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::FFakeConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 41–45

```
44 Возвращает nullptr
```

<a id="sym-332561"></a>

## UE::ToolsetRegistry::FFakeConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.h, строка 47 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FFakeConverter::PropertyToDefault(TNotNull<const FProperty * > Property,const FString & DefaultString)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 47–51

```
50 Возвращает nullptr
```

<a id="sym-332562"></a>

## UE::ToolsetRegistry::FFakeConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.h, строка 53 · function

```
TSharedPtr<FJsonValue> UE::ToolsetRegistry::FFakeConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 53–57

```
56 Возвращает nullptr
```

<a id="sym-332563"></a>

## UE::ToolsetRegistry::FFakeConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeConverter.h, строка 59 · function

```
bool UE::ToolsetRegistry::FFakeConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 59–64

```
63 Возвращает false
```

<a id="sym-332564"></a>

## UE::ToolsetRegistry::FFakeToolset::FFakeToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.cpp, строка 11 · function

```
UE::ToolsetRegistry::FFakeToolset::FFakeToolset(const FString & Name)
```

AST · строки 11–19

```
11 Инициализирует — : Name(Name)
14 Вызывает ToolPromises.Add( TEXT("SomeTool"), MakeShared<TPromise<TValueOrError<FString, FString>>>( MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeValue(SUCCESSFUL_RESULT))))
```

<a id="sym-332565"></a>

## UE::ToolsetRegistry::FFakeToolset::~FFakeToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.cpp, строка 21 · prototype

```
UE::ToolsetRegistry::FFakeToolset::~FFakeToolset()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-332566"></a>

## UE::ToolsetRegistry::FFakeToolset::ExecuteToolInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.cpp, строка 23 · function

```
TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FFakeToolset::ExecuteToolInternal(const FString & ToolName,const FString & JsonInput)
```

AST · строки 23–35

```
26 Объявляет — TSharedPtr<TPromise<TValueOrError<FString, FString>>> Promise;
27 Если (!ToolPromises.RemoveAndCopyValue(ToolName, Promise) || !Promise)
29   Записывает в Promise значение MakeShared<TPromise<TValueOrError<FString, FString>>>( MakeFulfilledPromise<TValueOrError<FString, FString>>( MakeError(FString(TEXT("Tool not found")))))
34 Возвращает Promise->GetFuture()
```

<a id="sym-332567"></a>

## UE::ToolsetRegistry::FFakeToolset::GetJsonSchemaInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.cpp, строка 37 · function

```
FString UE::ToolsetRegistry::FFakeToolset::GetJsonSchemaInternal() const
```

AST · строки 37–52

```
41 Объявляет — FString Tools;
42 Объявляет — bool bFirst = true;
43 Перебор — for (const auto& [ToolName, ToolPromise] : ToolPromises)
45   Если (!bFirst)
45     Обновляет Tools операцией += с ","
46   Записывает в bFirst значение false
47   Обновляет Tools операцией += с FString::Printf( TEXT(R"json({"name":"%s.%s"})json"), *GetToolsetName(), *ToolName)
50 Возвращает FString::Printf( TEXT(R"json({"name":"%s","tools":[%s]})json"), *GetToolsetName(), *Tools)
```

<a id="sym-332568"></a>

## UE::ToolsetRegistry::FFakeToolset::GetToolsetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.cpp, строка 54 · function

```
FString UE::ToolsetRegistry::FFakeToolset::GetToolsetName() const
```

AST · строки 54–57

```
56 Возвращает Name
```

<a id="sym-332569"></a>

## UE::ToolsetRegistry::FFakeToolset::GetToolsetVersion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.cpp, строка 59 · function

```
FString UE::ToolsetRegistry::FFakeToolset::GetToolsetVersion() const
```

Возвращает результат TEXT с аргументами "1.0". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 59–62

```
61 Возвращает TEXT("1.0")
```

<a id="sym-332570"></a>

## UE::ToolsetRegistry::FFakeToolset::GetToolsetDescription

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.cpp, строка 64 · function

```
FString UE::ToolsetRegistry::FFakeToolset::GetToolsetDescription() const
```

Возвращает результат TEXT с аргументами "Fake Toolset for testing.". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–67

```
66 Возвращает TEXT("Fake Toolset for testing.")
```

<a id="sym-332571"></a>

## UE::ToolsetRegistry::FFakeToolset::AddFakeToolCall

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.cpp, строка 69 · function

```
TSharedPtr<TPromise<TValueOrError<FString,FString>>> UE::ToolsetRegistry::FFakeToolset::AddFakeToolCall(const FString & ToolName,TPromise<TValueOrError<FString,FString>> && Promise)
```

AST · строки 69–75

```
73 Возвращает ToolPromises.Add( ToolName, MakeShared<TPromise<TValueOrError<FString, FString>>>(MoveTemp(Promise)))
```

<a id="sym-332572"></a>

## UE::ToolsetRegistry::FFakeToolset::FFakeToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.h, строка 26 · prototype

```
UE_API UE::ToolsetRegistry::FFakeToolset::FFakeToolset(const FString & Name)
```

[Разбор связанной реализации](symbols-0333.md#sym-332564)

<a id="sym-332573"></a>

## UE::ToolsetRegistry::FFakeToolset::~FFakeToolset

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.h, строка 27 · prototype

```
UE_API UE::ToolsetRegistry::FFakeToolset::~FFakeToolset()
```

[Разбор связанной реализации](symbols-0333.md#sym-332565)

<a id="sym-332574"></a>

## UE::ToolsetRegistry::FFakeToolset::GetToolsetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.h, строка 29 · prototype

```
UE_API FString UE::ToolsetRegistry::FFakeToolset::GetToolsetName() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332568)

<a id="sym-332575"></a>

## UE::ToolsetRegistry::FFakeToolset::GetToolsetVersion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.h, строка 31 · prototype

```
UE_API FString UE::ToolsetRegistry::FFakeToolset::GetToolsetVersion() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332569)

<a id="sym-332576"></a>

## UE::ToolsetRegistry::FFakeToolset::GetToolsetDescription

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.h, строка 32 · prototype

```
UE_API FString UE::ToolsetRegistry::FFakeToolset::GetToolsetDescription() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332570)

<a id="sym-332577"></a>

## UE::ToolsetRegistry::FFakeToolset::ExecuteToolInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.h, строка 40 · prototype

```
UE_API TFuture<TValueOrError<FString,FString>> UE::ToolsetRegistry::FFakeToolset::ExecuteToolInternal(const FString & ToolName,const FString & JsonInput)
```

[Разбор связанной реализации](symbols-0333.md#sym-332566)

<a id="sym-332578"></a>

## UE::ToolsetRegistry::FFakeToolset::GetJsonSchemaInternal

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FakeToolset.h, строка 43 · prototype

```
UE_API FString UE::ToolsetRegistry::FFakeToolset::GetJsonSchemaInternal() const
```

[Разбор связанной реализации](symbols-0333.md#sym-332567)

<a id="sym-332579"></a>

## ToolsetRegistryContainer::ToolsetRegistryContainer

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 39 · function

```
ToolsetRegistryContainer::ToolsetRegistryContainer(TSubclassOf<UToolsetDefinition> InToolsetClass)
```

AST · строки 39–43

```
40 Инициализирует — : ToolsetClass(InToolsetClass)
42 Вызывает UToolsetRegistry::RegisterToolsetClass(ToolsetClass)
```

<a id="sym-332580"></a>

## ToolsetRegistryContainer::~ToolsetRegistryContainer

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 45 · function

```
ToolsetRegistryContainer::~ToolsetRegistryContainer()
```

Передаёт управление UToolsetRegistry::UnregisterToolsetClass с аргументами ToolsetClass. Сам вызов записан как отдельная инструкция.

AST · строки 45–48

```
47 Вызывает UToolsetRegistry::UnregisterToolsetClass(ToolsetClass)
```

<a id="sym-332581"></a>

## ToolsetRegistryContainer::ToolsetHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 50 · function

```
TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> ToolsetRegistryContainer::ToolsetHandler()
```

AST · строки 50–61

```
52 Объявляет — TSharedPtr<UE::ToolsetRegistry::FToolset> Handler;
53 Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(TEXT("Test Register"));
54 Если (ToolsetRegistrySubsystem.HasValue() && ToolsetClass)
56   Объявляет — FString ToolsetName = UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClassName(ToolsetClass);
58   Записывает в Handler значение ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.Find(ToolsetName)
60 Возвращает StaticCastSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset>(Handler)
```

<a id="sym-332582"></a>

## GetFakeToolsetExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 66 · function

```
TSharedPtr<FJsonObject> GetFakeToolsetExpectedSchema()
```

AST · строки 66–114

```
68 Объявляет — FJsonDomBuilder::FObject SchemaBuilder = MakeSchemaBuilder( FString(FakeToolsetName), FString("1.0"), FString(TEXT("Fake Toolset that does nothing.")));
71 Объявляет — FJsonDomBuilder::FArray ToolsArray;
74 Объявляет — FJsonDomBuilder::FObject InputSchema = MakeSchema();
75 Объявляет — FJsonDomBuilder::FObject Properties;
77 Объявляет — FString ParamName = TEXT("inString");
78 Вызывает Properties.Set(ParamName, MakeProperty(TEXT("string")))
79 Вызывает AddPropertiesToSchema(InputSchema, Properties)
80 Вызывает AddRequiredListToSchema(InputSchema, TArray<FString>({ParamName}))
82 Объявляет — FJsonDomBuilder::FObject OutputSchema = MakeSchema();
83 Объявляет — FJsonDomBuilder::FObject OutputProperties;
84 Вызывает OutputProperties.Set(ReturnValueName, MakeProperty(TEXT("string")))
85 Вызывает AddPropertiesToSchema(OutputSchema, OutputProperties)
86 Вызывает AddRequiredListToSchema(OutputSchema, TArray<FString>({ReturnValueName}))
88 Объявляет — FJsonDomBuilder::FObject ToolEntry = MakeToolSchemaEntry( TEXT("ToolsetRegistry.FakeToolset.SimpleTool"), TEXT("Simple tool that does nothing."), InputSchema, OutputSchema);
92 Вызывает AddToolSchema(SchemaBuilder, ToolsArray, ToolEntry)
97 Объявляет — FJsonDomBuilder::FObject InputSchema = MakeSchema();
98 Объявляет — FJsonDomBuilder::FObject Properties;
100 Объявляет — FString ParamName = TEXT("inString");
101 Вызывает Properties.Set(ParamName, MakeProperty(TEXT("string")))
102 Вызывает AddPropertiesToSchema(InputSchema, Properties)
103 Вызывает AddRequiredListToSchema(InputSchema, TArray<FString>({ParamName}))
105 Объявляет — FJsonDomBuilder::FObject ToolEntry;
106 Вызывает ToolEntry.Set(TEXT("description"), TEXT("Simple tool that does nothing and returns nothing."))
107 Вызывает ToolEntry.Set(TEXT("name"), TEXT("ToolsetRegistry.FakeToolset.SimpleNoReturnTool"))
108 Вызывает ToolEntry.Set(TEXT("inputSchema"), InputSchema)
110 Вызывает AddToolSchema(SchemaBuilder, ToolsArray, ToolEntry)
113 Возвращает SchemaBuilder.AsJsonObject()
```

<a id="sym-332583"></a>

## GetFakeToolsetWithDefaultParamsExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 116 · function

```
TSharedPtr<FJsonObject> GetFakeToolsetWithDefaultParamsExpectedSchema()
```

AST · строки 116–148

```
118 Объявляет — FJsonDomBuilder::FObject SchemaBuilder = MakeSchemaBuilder( FString(TEXT("ToolsetRegistry.FakeToolsetWithDefaultParams")), FString("1.0"), FString(TEXT("Fake Toolset that has method with default parameters.")));
122 Объявляет — FJsonDomBuilder::FObject InputSchema = MakeSchema();
123 Объявляет — FJsonDomBuilder::FObject Properties;
125 Объявляет — FString ParamName1 = TEXT("inString");
126 Объявляет — FString ParamName2 = TEXT("inValue");
128 Вызывает Properties.Set(ParamName1, MakeProperty(TEXT("string")))
129 Вызывает Properties.Set(ParamName2, MakeProperty(TEXT("integer"), MakeShared<FJsonValueNumber>(42)))
130 Вызывает AddPropertiesToSchema(InputSchema, Properties)
131 Вызывает AddRequiredListToSchema(InputSchema, TArray<FString>({ParamName1}))
133 Объявляет — FJsonDomBuilder::FObject OutputSchema = MakeSchema();
134 Объявляет — FJsonDomBuilder::FObject OutputProperties;
135 Вызывает OutputProperties.Set(ReturnValueName, MakeProperty(TEXT("string")))
136 Вызывает AddPropertiesToSchema(OutputSchema, OutputProperties)
137 Вызывает AddRequiredListToSchema(OutputSchema, TArray<FString>({ReturnValueName}))
139 Объявляет — FJsonDomBuilder::FObject ToolEntry = MakeToolSchemaEntry( TEXT("ToolsetRegistry.FakeToolsetWithDefaultParams.ToolWithDefaults"), TEXT("Method with some params with default values."), InputSchema, OutputSchema);
144 Объявляет — FJsonDomBuilder::FArray ToolsArray;
145 Вызывает AddToolSchema(SchemaBuilder, ToolsArray, ToolEntry)
147 Возвращает SchemaBuilder.AsJsonObject()
```

<a id="sym-332584"></a>

## GetFakeToolsetWithArrayParamsExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 150 · function

```
TSharedPtr<FJsonObject> GetFakeToolsetWithArrayParamsExpectedSchema()
```

AST · строки 150–182

```
152 Объявляет — FJsonDomBuilder::FObject SchemaBuilder = MakeSchemaBuilder( FString(TEXT("ToolsetRegistry.FakeToolsetWithArrayParams")), FString("1.0"), FString(TEXT("Fake Toolset that has method with TArray parameters.")));
156 Объявляет — FJsonDomBuilder::FObject InputSchema = MakeSchema();
158 Объявляет — FString ParamName1 = TEXT("arrayParamOne");
159 Объявляет — FString ParamName2 = TEXT("arrayParamTwo");
161 Объявляет — FJsonDomBuilder::FObject InputProperties;
162 Вызывает InputProperties.Set(ParamName1, MakeArrayProperty(TEXT("integer")))
163 Вызывает InputProperties.Set(ParamName2, MakeArrayProperty(TEXT("string")))
164 Вызывает AddPropertiesToSchema(InputSchema, InputProperties)
165 Вызывает AddRequiredListToSchema(InputSchema, TArray<FString>({ParamName1, ParamName2}))
167 Объявляет — FJsonDomBuilder::FObject OutputSchema = MakeSchema();
168 Объявляет — FJsonDomBuilder::FObject OutputProperties;
169 Вызывает OutputProperties.Set(ReturnValueName, MakeArrayProperty(TEXT("number")))
170 Вызывает AddPropertiesToSchema(OutputSchema, OutputProperties)
171 Вызывает AddRequiredListToSchema(OutputSchema, TArray<FString>({ReturnValueName}))
173 Объявляет — FJsonDomBuilder::FObject ToolEntry = MakeToolSchemaEntry( TEXT("ToolsetRegistry.FakeToolsetWithArrayParams.ToolWithArrays"), TEXT("Method with some params with TArray values."), InputSchema, OutputSchema);
178 Объявляет — FJsonDomBuilder::FArray ToolsArray;
179 Вызывает AddToolSchema(SchemaBuilder, ToolsArray, ToolEntry)
181 Возвращает SchemaBuilder.AsJsonObject()
```

<a id="sym-332585"></a>

## GetFakeToolsetWithSetParamsExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 184 · function

```
TSharedPtr<FJsonObject> GetFakeToolsetWithSetParamsExpectedSchema()
```

AST · строки 184–216

```
186 Объявляет — FJsonDomBuilder::FObject SchemaBuilder = MakeSchemaBuilder( FString(TEXT("ToolsetRegistry.FakeToolsetWithSetParams")), FString("1.0"), FString(TEXT("Fake Toolset that has method with TSet parameters.")));
190 Объявляет — FJsonDomBuilder::FObject InputSchema = MakeSchema();
192 Объявляет — FString ParamName1 = TEXT("setParamOne");
193 Объявляет — FString ParamName2 = TEXT("setParamTwo");
195 Объявляет — FJsonDomBuilder::FObject InputProperties;
196 Вызывает InputProperties.Set(ParamName1, MakeSetProperty(TEXT("integer")))
197 Вызывает InputProperties.Set(ParamName2, MakeSetProperty(TEXT("string")))
198 Вызывает AddPropertiesToSchema(InputSchema, InputProperties)
199 Вызывает AddRequiredListToSchema(InputSchema, TArray<FString>({ParamName1, ParamName2}))
201 Объявляет — FJsonDomBuilder::FObject OutputSchema = MakeSchema();
202 Объявляет — FJsonDomBuilder::FObject OutputProperties;
203 Вызывает OutputProperties.Set(ReturnValueName, MakeSetProperty(TEXT("number")))
204 Вызывает AddPropertiesToSchema(OutputSchema, OutputProperties)
205 Вызывает AddRequiredListToSchema(OutputSchema, TArray<FString>({ReturnValueName}))
207 Объявляет — FJsonDomBuilder::FObject ToolEntry = MakeToolSchemaEntry( TEXT("ToolsetRegistry.FakeToolsetWithSetParams.ToolWithSets"), TEXT("Method with some params with TSet values."), InputSchema, OutputSchema);
212 Объявляет — FJsonDomBuilder::FArray ToolsArray;
213 Вызывает AddToolSchema(SchemaBuilder, ToolsArray, ToolEntry)
215 Возвращает SchemaBuilder.AsJsonObject()
```

<a id="sym-332586"></a>

## GetFakeToolsetWithMapParamsExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 218 · function

```
TSharedPtr<FJsonObject> GetFakeToolsetWithMapParamsExpectedSchema()
```

AST · строки 218–250

```
220 Объявляет — FJsonDomBuilder::FObject SchemaBuilder = MakeSchemaBuilder( FString(TEXT("ToolsetRegistry.FakeToolsetWithMapParams")), FString("1.0"), FString(TEXT("Fake Toolset that has method with TMap parameters.")));
224 Объявляет — FJsonDomBuilder::FObject InputSchema = MakeSchema();
226 Объявляет — FString ParamName1 = TEXT("mapParamOne");
227 Объявляет — FString ParamName2 = TEXT("mapParamTwo");
229 Объявляет — FJsonDomBuilder::FObject InputProperties;
230 Вызывает InputProperties.Set(ParamName1, MakeMapProperty(TEXT("integer")))
231 Вызывает InputProperties.Set(ParamName2, MakeMapProperty(TEXT("string")))
232 Вызывает AddPropertiesToSchema(InputSchema, InputProperties)
233 Вызывает AddRequiredListToSchema(InputSchema, TArray<FString>({ParamName1, ParamName2}))
235 Объявляет — FJsonDomBuilder::FObject OutputSchema = MakeSchema();
236 Объявляет — FJsonDomBuilder::FObject OutputProperties;
237 Вызывает OutputProperties.Set(ReturnValueName, MakeMapProperty(TEXT("number")))
238 Вызывает AddPropertiesToSchema(OutputSchema, OutputProperties)
239 Вызывает AddRequiredListToSchema(OutputSchema, TArray<FString>({ReturnValueName}))
241 Объявляет — FJsonDomBuilder::FObject ToolEntry = MakeToolSchemaEntry( TEXT("ToolsetRegistry.FakeToolsetWithMapParams.ToolWithMaps"), TEXT("Method with some params with TMap values."), InputSchema, OutputSchema);
246 Объявляет — FJsonDomBuilder::FArray ToolsArray;
247 Вызывает AddToolSchema(SchemaBuilder, ToolsArray, ToolEntry)
249 Возвращает SchemaBuilder.AsJsonObject()
```

<a id="sym-332587"></a>

## UToolsetRegistryExecuteTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 253 · function

```
void UToolsetRegistryExecuteTool(FAutomationTestBase & Test,const FString & ToolsetName,const FString & ToolName,const FString & JsonInput,TFunction<void (UE::ToolsetRegistry::FJsonValueOrError &&)> && OnResult)
```

AST · строки 253–264

```
257 Вызывает Test.AddCommand( UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create< UE::ToolsetRegistry::FJsonValueOrError>( UToolCallAsyncResultFutureHandler::Create( UToolsetRegistry::ExecuteTool( ToolsetName, ToolName, JsonInput))->GetValueAsJson(), MoveTemp(OnResult)))
```

<a id="sym-332588"></a>

## FFunctionLibraryToolsetTestRegisterNullClass::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 272 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestRegisterNullClass,"AI.ToolsetRegistry.FunctionLibraryToolset.RegisterNullClass",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestRegisterNullClass::RunTest(const FString & UnusedParameters)
```

AST · строки 272–284

```
274 Вызывает AddExpectedError( TEXT("Cannot register null toolset class"), EAutomationExpectedErrorFlags::Contains)
276 Объявляет — ToolsetRegistryContainer Container(nullptr);
277 Вызывает TestTrue("Null toolset class", Container.ToolsetClass == nullptr)
279 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
281 Вызывает TestTrue("Null toolset wrapper", Toolset == nullptr)
283 Возвращает true
```

<a id="sym-332589"></a>

## FFunctionLibraryToolsetTestConstructWithNullClass::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 292 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestConstructWithNullClass,"AI.ToolsetRegistry.FunctionLibraryToolset.ConstructWithNullClass",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestConstructWithNullClass::RunTest(const FString & UnusedParameters)
```

AST · строки 292–298

```
295 Объявляет — UE::ToolsetRegistry::FFunctionLibraryToolset Toolset(nullptr);
296 Вызывает TestFalse("Invalid function library toolset with null class", Toolset.HasValidTools())
297 Возвращает true
```

<a id="sym-332590"></a>

## FFunctionLibraryToolsetTestRegisterUnregisterToolset::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 306 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestRegisterUnregisterToolset,"AI.ToolsetRegistry.FunctionLibraryToolset.RegisterUnregisterToolset",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestRegisterUnregisterToolset::RunTest(const FString & UnusedParameters)
```

AST · строки 306–328

```
308 Объявляет — UClass* ToolsetClass = UFakeToolset::StaticClass();
310 Вызывает TestFalse("Toolset unregistered before registering itself.", UToolsetRegistry::IsToolsetClassRegistered(ToolsetClass))
315 Объявляет — ToolsetRegistryContainer Container(ToolsetClass);
316 Вызывает TestTrue("Toolset registered after registering itself.", UToolsetRegistry::IsToolsetClassRegistered(ToolsetClass))
319 Вызывает UToolsetRegistry::UnregisterToolsetClass(ToolsetClass)
320 Вызывает TestFalse("Toolset unregistered after unregistering itself.", UToolsetRegistry::IsToolsetClassRegistered(ToolsetClass))
323 Вызывает UToolsetRegistry::RegisterToolsetClass(ToolsetClass)
324 Вызывает TestTrue("Toolset registered after re-registering itself.", UToolsetRegistry::IsToolsetClassRegistered(ToolsetClass))
327 Возвращает true
```

<a id="sym-332591"></a>

## FFunctionLibraryToolsetTestNoToolsRegistrationRejected::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 336 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestNoToolsRegistrationRejected,"AI.ToolsetRegistry.FunctionLibraryToolset.NoToolsRegistrationRejected",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestNoToolsRegistrationRejected::RunTest(const FString & UnusedParameters)
```

AST · строки 336–345

```
339 Объявляет — UClass* ToolsetClass = UFakeToolsetWithNoTools::StaticClass();
340 Вызывает AddExpectedError(TEXT("invalid tool list"))
341 Объявляет — ToolsetRegistryContainer Container(ToolsetClass);
342 Вызывает TestFalse("Toolset with no tools is not registered.", UToolsetRegistry::IsToolsetClassRegistered(ToolsetClass))
344 Возвращает true
```

<a id="sym-332592"></a>

## FFunctionLibraryToolsetTestCanGetValues::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 353 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestCanGetValues,"AI.ToolsetRegistry.FunctionLibraryToolset.CanGetValues",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestCanGetValues::RunTest(const FString & UnusedParameters)
```

AST · строки 353–366

```
355 Объявляет — ToolsetRegistryContainer Container(UFakeToolset::StaticClass());
356 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
357 Если (!TestTrue("Valid toolset handler returned", Toolset.IsValid()))
357   Возвращает false
359 Вызывает TestEqual("Toolset returns its own name", Toolset->GetToolsetName(), FakeToolsetName)
361 Вызывает TestEqual("Toolset returns default non-overridden version", Toolset->GetToolsetVersion(), FString(TEXT("1.0")))
363 Вызывает TestEqual("Toolset returns description from class definition", Toolset->GetToolsetDescription(), FString(TEXT("Fake Toolset that does nothing.")))
365 Возвращает true
```

<a id="sym-332593"></a>

## FFunctionLibraryToolsetTestGetSchema::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 374 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestGetSchema,"AI.ToolsetRegistry.FunctionLibraryToolset.GetSchema",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestGetSchema::RunTest(const FString & UnusedParameters)
```

AST · строки 374–387

```
376 Объявляет — ToolsetRegistryContainer Container(UFakeToolset::StaticClass());
377 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
378 Если (!TestTrue("Valid toolset handler returned", Toolset.IsValid()))
378   Возвращает false
380 Объявляет — TSharedPtr<FJsonObject> ExpectedSchema = GetFakeToolsetExpectedSchema();
382 Объявляет — FString ExpectedSchemaJson = UE::ToolsetRegistry::Internal::JsonToString(ExpectedSchema.ToSharedRef());
384 Объявляет — FString OutputSchemaJson = Toolset->GetJsonSchema();
385 Вызывает TestEqual("Toolset schema matches expected", OutputSchemaJson, ExpectedSchemaJson)
386 Возвращает true
```

<a id="sym-332594"></a>

## FFunctionLibraryToolsetTestGetSchemaWithDefaultParams::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 395 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestGetSchemaWithDefaultParams,"AI.ToolsetRegistry.FunctionLibraryToolset.GetSchemaWithDefaultParams",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestGetSchemaWithDefaultParams::RunTest(const FString & UnusedParameters)
```

AST · строки 395–409

```
398 Объявляет — ToolsetRegistryContainer Container(UFakeToolsetWithDefaultParams::StaticClass());
399 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
400 Если (!TestTrue("Valid toolset handler returned", Toolset.IsValid()))
400   Возвращает true
402 Объявляет — TSharedPtr<FJsonObject> ExpectedSchema = GetFakeToolsetWithDefaultParamsExpectedSchema();
404 Объявляет — FString ExpectedSchemaJson = UE::ToolsetRegistry::Internal::JsonToString(ExpectedSchema.ToSharedRef());
406 Объявляет — FString OutputSchemaJson = Toolset->GetJsonSchema();
407 Вызывает TestEqual("Toolset schema matches expected", OutputSchemaJson, ExpectedSchemaJson)
408 Возвращает true
```

<a id="sym-332595"></a>

## FFunctionLibraryToolsetTestGetSchemaWithArrayParams::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 417 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestGetSchemaWithArrayParams,"AI.ToolsetRegistry.FunctionLibraryToolset.GetSchemaWithArrayParams",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestGetSchemaWithArrayParams::RunTest(const FString & UnusedParameters)
```

AST · строки 417–430

```
419 Объявляет — ToolsetRegistryContainer Container(UFakeToolsetWithArrayParams::StaticClass());
420 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
421 Если (!TestTrue("Valid toolset handler returned", Toolset.IsValid()))
421   Возвращает true
423 Объявляет — TSharedPtr<FJsonObject> ExpectedSchema = GetFakeToolsetWithArrayParamsExpectedSchema();
425 Объявляет — FString ExpectedSchemaJson = UE::ToolsetRegistry::Internal::JsonToString(ExpectedSchema.ToSharedRef());
427 Объявляет — FString OutputSchemaJson = Toolset->GetJsonSchema();
428 Вызывает TestEqual("Toolset schema matches expected", OutputSchemaJson, ExpectedSchemaJson)
429 Возвращает true
```

<a id="sym-332596"></a>

## FFunctionLibraryToolsetTestGetSchemaWithMapParams::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 438 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestGetSchemaWithMapParams,"AI.ToolsetRegistry.FunctionLibraryToolset.GetSchemaWithMapParams",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestGetSchemaWithMapParams::RunTest(const FString & UnusedParameters)
```

AST · строки 438–451

```
440 Объявляет — ToolsetRegistryContainer Container(UFakeToolsetWithMapParams::StaticClass());
441 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
442 Если (!TestTrue("Valid toolset handler returned", Toolset.IsValid()))
442   Возвращает true
444 Объявляет — TSharedPtr<FJsonObject> ExpectedSchema = GetFakeToolsetWithMapParamsExpectedSchema();
446 Объявляет — FString ExpectedSchemaJson = UE::ToolsetRegistry::Internal::JsonToString(ExpectedSchema.ToSharedRef());
448 Объявляет — FString OutputSchemaJson = Toolset->GetJsonSchema();
449 Вызывает TestEqual("Toolset schema matches expected", OutputSchemaJson, ExpectedSchemaJson)
450 Возвращает true
```

<a id="sym-332597"></a>

## FFunctionLibraryToolsetTestGetSchemaWithSetParams::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 459 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestGetSchemaWithSetParams,"AI.ToolsetRegistry.FunctionLibraryToolset.GetSchemaWithSetParams",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestGetSchemaWithSetParams::RunTest(const FString & UnusedParameters)
```

AST · строки 459–472

```
461 Объявляет — ToolsetRegistryContainer Container(UFakeToolsetWithSetParams::StaticClass());
462 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
463 Если (!TestTrue("Valid toolset handler returned", Toolset.IsValid()))
463   Возвращает true
465 Объявляет — TSharedPtr<FJsonObject> ExpectedSchema = GetFakeToolsetWithSetParamsExpectedSchema();
467 Объявляет — FString ExpectedSchemaJson = UE::ToolsetRegistry::Internal::JsonToString(ExpectedSchema.ToSharedRef());
469 Объявляет — FString OutputSchemaJson = Toolset->GetJsonSchema();
470 Вызывает TestEqual("Toolset schema matches expected", OutputSchemaJson, ExpectedSchemaJson)
471 Возвращает true
```

<a id="sym-332598"></a>

## FFunctionLibraryToolsetTestExecuteTool::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 480 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecuteTool,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecuteTool",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecuteTool::RunTest(const FString & UnusedParameters)
```

AST · строки 480–500

```
482 Объявляет — ToolsetRegistryContainer Container(UFakeToolset::StaticClass());
483 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
484 Если (!TestTrue(TEXT("Valid toolset handler returned"), Toolset.IsValid()))
484   Возвращает false
486 Вызывает AddCommand( UE::ToolsetRegistry::Internal::FUntilFutureCommand::Create< TValueOrError<FString, FString>>( Toolset->ExecuteTool(FakeToolName, FakeToolsetInput), [this](TValueOrError<FString, FString>&& Result) -> void { if (TestTrue(TEXT("Tool has value"), Result.HasValue())) { TestEqual(TEXT("Tool execution returns expected output"), Result.GetValue(), TEXT(R"({"returnValue":"hello"})")); } }))
499 Возвращает true
```

<a id="sym-332599"></a>

## FFunctionLibraryToolsetTestExecuteTool::RunTest::__anone9252e590102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 491 · function

```
void FFunctionLibraryToolsetTestExecuteTool::RunTest::__anone9252e590102(TValueOrError<FString, FString>&& Result)
```

Лямбда AST · строки 491–498

```
490 Захват лямбды — [this]
492 Если (TestTrue(TEXT("Tool has value"), Result.HasValue()))
494   Вызывает TestEqual(TEXT("Tool execution returns expected output"), Result.GetValue(), TEXT(R"({"returnValue":"hello"})"))
```

<a id="sym-332600"></a>

## FFunctionLibraryToolsetTestExecuteToolInvalidToolsetName::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 508 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecuteToolInvalidToolsetName,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecuteToolInvalidToolsetName",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecuteToolInvalidToolsetName::RunTest(const FString & UnusedParameters)
```

AST · строки 508–521

```
511 Вызывает AddExpectedError(TEXT("not found"), EAutomationExpectedErrorFlags::Contains)
512 Вызывает UToolsetRegistryExecuteTool( *this, TEXT("ToolsetRegistry.FakeToolsetInvalid"), FakeToolName, FakeToolsetInput, [this](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> void { TestTrue( TEXT("Tool execution with invalid toolset name returns error"), Result.HasError()); })
520 Возвращает true
```

<a id="sym-332601"></a>

## FFunctionLibraryToolsetTestExecuteToolInvalidToolsetName::RunTest::__anone9252e590202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 515 · function

```
void FFunctionLibraryToolsetTestExecuteToolInvalidToolsetName::RunTest::__anone9252e590202(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 515–519

```
514 Захват лямбды — [this]
516 Вызывает TestTrue( TEXT("Tool execution with invalid toolset name returns error"), Result.HasError())
```

<a id="sym-332602"></a>

## FFunctionLibraryToolsetTestExecuteToolInvalidToolname::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 529 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecuteToolInvalidToolname,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecuteToolInvalidToolname",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecuteToolInvalidToolname::RunTest(const FString & UnusedParameters)
```

AST · строки 529–545

```
532 Объявляет — ToolsetRegistryContainer Container(UFakeToolset::StaticClass());
533 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
534 Вызывает TestTrue("Valid toolset handler returned", Toolset.IsValid())
536 Вызывает UToolsetRegistryExecuteTool( *this, FakeToolsetName, TEXT("SimpleToolInvalid"), FakeToolsetInput, [this](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> void { TestTrue( TEXT("Tool execution with invalid tool name returns error"), Result.HasError()); })
544 Возвращает true
```

<a id="sym-332603"></a>

## FFunctionLibraryToolsetTestExecuteToolInvalidToolname::RunTest::__anone9252e590302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 539 · function

```
void FFunctionLibraryToolsetTestExecuteToolInvalidToolname::RunTest::__anone9252e590302(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 539–543

```
538 Захват лямбды — [this]
540 Вызывает TestTrue( TEXT("Tool execution with invalid tool name returns error"), Result.HasError())
```

<a id="sym-332604"></a>

## FFunctionLibraryToolsetTestExecuteToolUnregisteredToolset::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 553 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecuteToolUnregisteredToolset,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecuteToolUnregisteredToolset",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecuteToolUnregisteredToolset::RunTest(const FString & UnusedParameters)
```

AST · строки 553–569

```
557 Вызывает UToolsetRegistry::UnregisterToolsetClass(UFakeToolset::StaticClass())
559 Вызывает AddExpectedError(TEXT("not found"), EAutomationExpectedErrorFlags::Contains)
560 Вызывает UToolsetRegistryExecuteTool( *this, FakeToolsetName, FakeToolName, FakeToolsetInput, [this](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> void { TestTrue( TEXT("Tool execution with unregistered toolset returns error"), Result.HasError()); })
568 Возвращает true
```

<a id="sym-332605"></a>

## FFunctionLibraryToolsetTestExecuteToolUnregisteredToolset::RunTest::__anone9252e590402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 563 · function

```
void FFunctionLibraryToolsetTestExecuteToolUnregisteredToolset::RunTest::__anone9252e590402(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 563–567

```
562 Захват лямбды — [this]
564 Вызывает TestTrue( TEXT("Tool execution with unregistered toolset returns error"), Result.HasError())
```

<a id="sym-332606"></a>

## FFunctionLibraryToolsetTestExecuteToolWithNoReturn::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 577 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecuteToolWithNoReturn,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecuteToolWithNoReturn",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecuteToolWithNoReturn::RunTest(const FString & UnusedParameters)
```

AST · строки 577–600

```
580 Объявляет — ToolsetRegistryContainer Container(UFakeToolset::StaticClass());
581 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
582 Вызывает TestTrue("Valid toolset handler returned", Toolset.IsValid())
584 Вызывает UToolsetRegistryExecuteTool( *this, FakeToolsetName, TEXT("SimpleNoReturnTool"), FakeToolsetInput, [this](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> void { if (!TestFalse( TEXT("Tool execution with no return value runs without error"), Result.HasError())) { return; } TestEqual( TEXT("Tool execution returns expected output"), Result.GetValue()->AsString(), TEXT(R"({"returnValue":null})")); })
599 Возвращает true
```

<a id="sym-332607"></a>

## FFunctionLibraryToolsetTestExecuteToolWithNoReturn::RunTest::__anone9252e590502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 587 · function

```
void FFunctionLibraryToolsetTestExecuteToolWithNoReturn::RunTest::__anone9252e590502(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 587–598

```
586 Захват лямбды — [this]
588 Если (!TestFalse( TEXT("Tool execution with no return value runs without error"), Result.HasError()))
592   Завершает вызов без значения
594 Вызывает TestEqual( TEXT("Tool execution returns expected output"), Result.GetValue()->AsString(), TEXT(R"({"returnValue":null})"))
```

<a id="sym-332608"></a>

## FFunctionLibraryToolsetTestExecuteToolWithDefaultParam::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 608 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecuteToolWithDefaultParam,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecuteToolWithDefaultParam",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecuteToolWithDefaultParam::RunTest(const FString & UnusedParameters)
```

AST · строки 608–634

```
611 Объявляет — ToolsetRegistryContainer Container(UFakeToolsetWithDefaultParams::StaticClass());
612 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
613 Вызывает TestTrue("Valid toolset handler returned", Toolset.IsValid())
615 Вызывает UToolsetRegistryExecuteTool( *this, TEXT("ToolsetRegistry.FakeToolsetWithDefaultParams"), TEXT("ToolWithDefaults"), FakeToolsetInput, [this](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> void { if (!TestFalse( TEXT("Tool execution with default param returns without error"), Result.HasError())) { return; } TestEqual( TEXT("Tool execution returns expected output"), Result.GetValue()->AsString(), TEXT(R"({"returnValue":"hello: 42"})")); })
633 Возвращает true
```

<a id="sym-332609"></a>

## FFunctionLibraryToolsetTestExecuteToolWithDefaultParam::RunTest::__anone9252e590602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 621 · function

```
void FFunctionLibraryToolsetTestExecuteToolWithDefaultParam::RunTest::__anone9252e590602(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 621–632

```
620 Захват лямбды — [this]
622 Если (!TestFalse( TEXT("Tool execution with default param returns without error"), Result.HasError()))
626   Завершает вызов без значения
628 Вызывает TestEqual( TEXT("Tool execution returns expected output"), Result.GetValue()->AsString(), TEXT(R"({"returnValue":"hello: 42"})"))
```

<a id="sym-332610"></a>

## FFunctionLibraryToolsetTestExecuteToolWithBadInput::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 642 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecuteToolWithBadInput,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecuteToolWithBadInput",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecuteToolWithBadInput::RunTest(const FString & UnusedParameters)
```

AST · строки 642–661

```
645 Объявляет — ToolsetRegistryContainer Container(UFakeToolset::StaticClass());
646 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
647 Вызывает TestTrue(TEXT("Valid toolset handler returned"), Toolset.IsValid())
649 Объявляет — FString Input = TEXT(R"({"not_expected":"bad_value"})");
651 Вызывает UToolsetRegistryExecuteTool( *this, FakeToolsetName, FakeToolName, Input, [this](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> void { TestTrue( TEXT("Tool execution with invalid param returns with error"), Result.HasError()); })
660 Возвращает true
```

<a id="sym-332611"></a>

## FFunctionLibraryToolsetTestExecuteToolWithBadInput::RunTest::__anone9252e590702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 655 · function

```
void FFunctionLibraryToolsetTestExecuteToolWithBadInput::RunTest::__anone9252e590702(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 655–659

```
654 Захват лямбды — [this]
656 Вызывает TestTrue( TEXT("Tool execution with invalid param returns with error"), Result.HasError())
```

<a id="sym-332612"></a>

## FFunctionLibraryToolsetTestValidateToolMethods::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 669 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestValidateToolMethods,"AI.ToolsetRegistry.FunctionLibraryToolset.ValidateToolMethods",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestValidateToolMethods::RunTest(const FString & UnusedParameters)
```

AST · строки 669–692

```
672 Вызывает AddExpectedError(TEXT("is not static and will not be added as a Tool."), EAutomationExpectedMessageFlags::Contains)
674 Вызывает AddExpectedError(TEXT("is not AICallable and will not be added as a Tool."), EAutomationExpectedMessageFlags::Contains)
676 Объявляет — ToolsetRegistryContainer Container(UFakeToolsetWithInvalidUFunctions::StaticClass());
677 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
678 Если (!TestTrue("Valid toolset handler returned", Toolset.IsValid()))
680   Возвращает false
683 Объявляет — TArray<FString> ToolNames = Toolset->GetToolNames();
685 Если (!TestEqual("Only one valid tool should be included", ToolNames.Num(), 1))
687   Возвращает false
689 Вызывает TestEqual("Only \"SimplePrivateTool\" should be valid tool", ToolNames[0], FString("SimplePrivateTool"))
691 Возвращает true
```

<a id="sym-332613"></a>

## FFunctionLibraryToolsetTestExecuteCppToolWithError::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 700 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecuteCppToolWithError,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecuteCppToolWithError",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecuteCppToolWithError::RunTest(const FString & UnusedParameters)
```

AST · строки 700–723

```
703 Объявляет — ToolsetRegistryContainer Container(UFakeErrorProneToolset::StaticClass());
704 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
705 Вызывает TestTrue(TEXT("Valid toolset handler returned"), Toolset.IsValid())
707 Вызывает UToolsetRegistryExecuteTool( *this, Toolset->GetToolsetName(), TEXT("BuggyTool"), TEXT(""), [this](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> void { if (!TestTrue( TEXT("Tool execution with invalid param returns with error"), Result.HasError())) { return; } TestEqual( TEXT("Tool execution with buggy tool returns correct raised exception"), Result.GetError(), UFakeErrorProneToolset::ErrorMessage); })
722 Возвращает true
```

<a id="sym-332614"></a>

## FFunctionLibraryToolsetTestExecuteCppToolWithError::RunTest::__anone9252e590802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 711 · function

```
void FFunctionLibraryToolsetTestExecuteCppToolWithError::RunTest::__anone9252e590802(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 711–721

```
710 Захват лямбды — [this]
712 Если (!TestTrue( TEXT("Tool execution with invalid param returns with error"), Result.HasError()))
716   Завершает вызов без значения
718 Вызывает TestEqual( TEXT("Tool execution with buggy tool returns correct raised exception"), Result.GetError(), UFakeErrorProneToolset::ErrorMessage)
```

<a id="sym-332615"></a>

## FFunctionLibraryToolsetTestExecuteCppToolWithBadParam::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 731 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecuteCppToolWithBadParam,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecuteCppToolWithBadParam",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecuteCppToolWithBadParam::RunTest(const FString & UnusedParameters)
```

AST · строки 731–759

```
734 Объявляет — ToolsetRegistryContainer Container(UFakeToolsetWithObjectParams::StaticClass());
735 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
736 Если (!TestTrue("Valid toolset handler returned", Toolset.IsValid()))
738   Возвращает false
741 Вызывает UToolsetRegistryExecuteTool( *this, Toolset->GetToolsetName(), TEXT("TestObjectParam"), TEXT(R"({"testObject": {"refPath": "/Invalid/Path/DoesNotExist"}})"), [this](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> void { if (!TestTrue( TEXT("Tool call with invalid object param has error"), Result.HasError())) { return; } TestTrue( TEXT("Tool call with invalid object param error"), Result.GetError().Contains(TEXT("is not a valid"))); })
758 Возвращает true
```

<a id="sym-332616"></a>

## FFunctionLibraryToolsetTestExecuteCppToolWithBadParam::RunTest::__anone9252e590902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 747 · function

```
void FFunctionLibraryToolsetTestExecuteCppToolWithBadParam::RunTest::__anone9252e590902(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 747–757

```
746 Захват лямбды — [this]
748 Если (!TestTrue( TEXT("Tool call with invalid object param has error"), Result.HasError()))
752   Завершает вызов без значения
754 Вызывает TestTrue( TEXT("Tool call with invalid object param error"), Result.GetError().Contains(TEXT("is not a valid")))
```

<a id="sym-332617"></a>

## FFunctionLibraryToolsetTestExecutePythonToolWithError::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 767 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestExecutePythonToolWithError,"AI.ToolsetRegistry.FunctionLibraryToolset.ExecutePythonToolWithError",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestExecutePythonToolWithError::RunTest(const FString & UnusedParameters)
```

AST · строки 767–808

```
770 Если (!IPythonScriptPlugin::Get()->IsPythonAvailable())
772   Возвращает true
775 Объявляет — FPythonCommandEx PythonCommand = FPythonCommandEx();
776 Записывает в PythonCommand.ExecutionMode значение EPythonCommandExecutionMode::ExecuteStatement
777 Записывает в PythonCommand.Command значение TEXT( "from toolset_registry.tests.demo_toolset import ErrorProneToolset; " "import unreal; unreal.ToolsetRegistry.register_toolset_class(ErrorProneToolset)")
780 Если (!TestTrue(TEXT("Register ErrorProneToolset"), IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommand)))
783   Возвращает false
786 Вызывает UToolsetRegistryExecuteTool( *this, TEXT("toolset_registry.tests.demo_toolset.ErrorProneToolset"), TEXT("bad_tool"), TEXT(R"({"msg":"Hi"})"), [this](UE::ToolsetRegistry::FJsonValueOrError&& Result) -> void { if (TestTrue(TEXT("Tool error was returned"), Result.HasError())) { TestEqual( TEXT("Error is expected exception message"), Result.GetError(), TEXT("Bad tool bad")); } FPythonCommandEx PythonCommand = FPythonCommandEx(); PythonCommand.ExecutionMode = EPythonCommandExecutionMode::ExecuteStatement; PythonCommand.Command = TEXT( "from toolset_registry.tests.demo_toolset import ErrorProneToolset; " "import unreal; unreal.ToolsetRegistry.unregister_toolset_class(ErrorProneToolset)"); TestTrue( "Unregister ErrorProneToolset", IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommand)); })
807 Возвращает true
```

<a id="sym-332618"></a>

## FFunctionLibraryToolsetTestExecutePythonToolWithError::RunTest::__anone9252e590a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 791 · function

```
void FFunctionLibraryToolsetTestExecutePythonToolWithError::RunTest::__anone9252e590a02(UE::ToolsetRegistry::FJsonValueOrError&& Result)
```

Лямбда AST · строки 791–806

```
790 Захват лямбды — [this]
792 Если (TestTrue(TEXT("Tool error was returned"), Result.HasError()))
794   Вызывает TestEqual( TEXT("Error is expected exception message"), Result.GetError(), TEXT("Bad tool bad"))
798 Объявляет — FPythonCommandEx PythonCommand = FPythonCommandEx();
799 Записывает в PythonCommand.ExecutionMode значение EPythonCommandExecutionMode::ExecuteStatement
800 Записывает в PythonCommand.Command значение TEXT( "from toolset_registry.tests.demo_toolset import ErrorProneToolset; " "import unreal; unreal.ToolsetRegistry.unregister_toolset_class(ErrorProneToolset)")
803 Вызывает TestTrue( "Unregister ErrorProneToolset", IPythonScriptPlugin::Get()->ExecPythonCommandEx(PythonCommand))
```

<a id="sym-332619"></a>

## FFunctionLibraryToolsetTestToolsetNaming::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 815 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestToolsetNaming,"AI.ToolsetRegistry.FunctionLibraryToolset.ToolsetNaming",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestToolsetNaming::RunTest(const FString & UnusedParameters)
```

AST · строки 815–836

```
818 Объявляет — UClass* ToolsetClass = UFakeToolset::StaticClass();
819 Объявляет — FString ToolsetName = UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClassName(ToolsetClass);
820 Объявляет — FString PackageName = ToolsetClass->GetOuter()->GetName();
821 Объявляет — FString PathName = ToolsetClass->GetPathName();
822 Объявляет — FString ClassName = ToolsetClass->GetName();
823 Вызывает TestNotEqual("Toolset name should not be Class name", ToolsetName, ClassName)
824 Вызывает TestNotEqual("Toolset name should not be same as Path name", ToolsetName, PathName)
825 Вызывает TestTrue("Toolset name should include Class name", ToolsetName.Contains(ClassName))
826 Объявляет — int32 DotIndex;
827 Вызывает TestTrue("Toolset name should include a namespace qualifier", ToolsetName.FindLastChar('.', DotIndex))
828 Объявляет — FString ToolsetNamespace = ToolsetName.Left(DotIndex);
829 Объявляет — FString ToolsetNameClass = ToolsetName.RightChop(DotIndex + 1);
830 Вызывает TestEqual("Toolset name should have class name last", ToolsetNameClass, ClassName)
831 Объявляет — int32 SlashIndex;
832 Вызывает TestTrue("Toolset package should be slash-separated", PackageName.FindLastChar('/', SlashIndex))
833 Объявляет — FString PackageLast = PackageName.RightChop(SlashIndex + 1);
834 Вызывает TestEqual("Toolset name namespace should be rightmost package part", ToolsetNamespace, PackageLast)
835 Возвращает true
```

<a id="sym-332620"></a>

## FFunctionLibraryToolsetTestToolsetVersionOverride::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 843 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestToolsetVersionOverride,"AI.ToolsetRegistry.FunctionLibraryToolset.ToolsetVersionOverride",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestToolsetVersionOverride::RunTest(const FString & UnusedParameters)
```

AST · строки 843–854

```
846 Объявляет — ToolsetRegistryContainer Container(UFakeToolsetWithVersionOverride::StaticClass());
847 Объявляет — TSharedPtr<UE::ToolsetRegistry::FFunctionLibraryToolset> Toolset = Container.ToolsetHandler();
848 Если (!TestTrue("Valid toolset handler returned", Toolset.IsValid()))
848   Возвращает false
850 Вызывает TestEqual("Toolset returns overridden version", Toolset->GetToolsetVersion(), FString(TEXT("1.5")))
853 Возвращает true
```

<a id="sym-332621"></a>

## FFunctionLibraryToolsetTestToolsetNamingNull::RunTest

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 861 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (FFunctionLibraryToolsetTestToolsetNamingNull,"AI.ToolsetRegistry.FunctionLibraryToolset.ToolsetNamingNull",ToolsetRegistryTest::Flags)bool FFunctionLibraryToolsetTestToolsetNamingNull::RunTest(const FString & UnusedParameters)
```

AST · строки 861–866

```
864 Объявляет — FString ToolsetName = UE::ToolsetRegistry::FFunctionLibraryToolset::GetToolsetClassName(nullptr);
865 Возвращает TestTrue("Toolset name for null UClass should be empty", ToolsetName.IsEmpty())
```

<a id="sym-332622"></a>

## FToolsetRegistryToolsetTestGetAllSchemas::Define

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 871 · function

```
DEFINE_SPEC (FToolsetRegistryToolsetTestGetAllSchemas,"AI.ToolsetRegistry.FunctionLibraryToolset.GetAllSchemas",ToolsetRegistryTest::Flags)void FToolsetRegistryToolsetTestGetAllSchemas::Define()
```

AST · строки 871–889

```
873 Вызывает Describe("UToolsetRegistry::GetAllToolsetJsonSchemas", [this]() { It("should return exactly what FToolsetRegistry::GetToolsetJsonSchemas does", [this]() { auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(); if (!ToolsetRegistrySubsystem.HasValue()) { AddError(TEXT("Toolset Registry subsystem unavailable")); return; } FString AllSchemas = ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.GetToolsetJsonSchemas(); TestEqual(TEXT("Schemas text output"), AllSchemas, UToolsetRegistry::GetAllToolsetJsonSchemas()); }); })
```

<a id="sym-332623"></a>

## FToolsetRegistryToolsetTestGetAllSchemas::Define::__anone9252e590b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 874 · function

```
FToolsetRegistryToolsetTestGetAllSchemas::Define::__anone9252e590b02()
```

Лямбда AST · строки 874–888

```
873 Захват лямбды — [this]
875 Вызывает It("should return exactly what FToolsetRegistry::GetToolsetJsonSchemas does", [this]() { auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get(); if (!ToolsetRegistrySubsystem.HasValue()) { AddError(TEXT("Toolset Registry subsystem unavailable")); return; } FString AllSchemas = ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.GetToolsetJsonSchemas(); TestEqual(TEXT("Schemas text output"), AllSchemas, UToolsetRegistry::GetAllToolsetJsonSchemas()); })
```

<a id="sym-332624"></a>

## FToolsetRegistryToolsetTestGetAllSchemas::Define::__anone9252e590b02::__anone9252e590c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.cpp, строка 876 · function

```
FToolsetRegistryToolsetTestGetAllSchemas::Define::__anone9252e590b02::__anone9252e590c02()
```

Лямбда AST · строки 876–887

```
875 Захват лямбды — [this]
877 Объявляет — auto ToolsetRegistrySubsystem = UToolsetRegistrySubsystem::Get();
878 Если (!ToolsetRegistrySubsystem.HasValue())
880   Вызывает AddError(TEXT("Toolset Registry subsystem unavailable"))
881   Завершает вызов без значения
883 Объявляет — FString AllSchemas = ToolsetRegistrySubsystem.GetValue()->ToolsetRegistry.GetToolsetJsonSchemas();
885 Вызывает TestEqual(TEXT("Schemas text output"), AllSchemas, UToolsetRegistry::GetAllToolsetJsonSchemas())
```

<a id="sym-332625"></a>

## UFakeToolset::SimpleTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 24 · function

```
FString UFakeToolset::SimpleTool(const FString & InString)
```

AST · строки 24–27

```
26 Возвращает InString
```

<a id="sym-332626"></a>

## UFakeToolset::SimpleNoReturnTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 31 · function

```
void UFakeToolset::SimpleNoReturnTool(const FString & InString)
```

AST · строки 31–34

```
33 Завершает вызов без значения
```

<a id="sym-332627"></a>

## UFakeToolset::SimpleInternalMethod

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 38 · function

```
void UFakeToolset::SimpleInternalMethod()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-332628"></a>

## GetFakeToolsetExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 41 · prototype

```
TSharedPtr<FJsonObject> GetFakeToolsetExpectedSchema()
```

[Разбор связанной реализации](symbols-0333.md#sym-332582)

<a id="sym-332629"></a>

## UFakeToolsetWithDefaultParams::ToolWithDefaults

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 53 · function

```
FString UFakeToolsetWithDefaultParams::ToolWithDefaults(const FString & InString,int InValue=42)
```

AST · строки 53–56

```
55 Возвращает FString::Printf(TEXT("%s: %d"), *InString, InValue)
```

<a id="sym-332630"></a>

## GetFakeToolsetWithDefaultParamsExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 59 · prototype

```
TSharedPtr<FJsonObject> GetFakeToolsetWithDefaultParamsExpectedSchema()
```

[Разбор связанной реализации](symbols-0333.md#sym-332583)

<a id="sym-332631"></a>

## GetFakeToolsetWithNoToolsExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 69 · prototype

```
TSharedPtr<FJsonObject> GetFakeToolsetWithNoToolsExpectedSchema()
```

Реализация для этой записи пока не установлена.

<a id="sym-332632"></a>

## UFakeToolsetWithArrayParams::ToolWithArrays

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 81 · function

```
TArray<float> UFakeToolsetWithArrayParams::ToolWithArrays(const TArray<int> ArrayParamOne,TArray<FString> ArrayParamTwo)
```

AST · строки 81–84

```
83 Возвращает TArray<float>()
```

<a id="sym-332633"></a>

## GetFakeToolsetWithArrayParamsExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 87 · prototype

```
TSharedPtr<FJsonObject> GetFakeToolsetWithArrayParamsExpectedSchema()
```

[Разбор связанной реализации](symbols-0333.md#sym-332584)

<a id="sym-332634"></a>

## UFakeToolsetWithMapParams::ToolWithMaps

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 99 · function

```
TMap<FString,float> UFakeToolsetWithMapParams::ToolWithMaps(const TMap<FString,int> MapParamOne,TMap<FString,FString> MapParamTwo)
```

AST · строки 99–102

```
101 Возвращает TMap<FString, float>()
```

<a id="sym-332635"></a>

## GetFakeToolsetWithMapParamsExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 105 · prototype

```
TSharedPtr<FJsonObject> GetFakeToolsetWithMapParamsExpectedSchema()
```

[Разбор связанной реализации](symbols-0333.md#sym-332586)

<a id="sym-332636"></a>

## UFakeToolsetWithSetParams::ToolWithSets

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 117 · function

```
TSet<float> UFakeToolsetWithSetParams::ToolWithSets(const TSet<int> SetParamOne,TSet<FString> SetParamTwo)
```

AST · строки 117–120

```
119 Возвращает TSet<float>()
```

<a id="sym-332637"></a>

## GetFakeToolsetWithSetParamsExpectedSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 123 · prototype

```
TSharedPtr<FJsonObject> GetFakeToolsetWithSetParamsExpectedSchema()
```

[Разбор связанной реализации](symbols-0333.md#sym-332585)

<a id="sym-332638"></a>

## UFakeToolsetWithInvalidUFunctions::UntaggedFunction

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 133 · function

```
void UFakeToolsetWithInvalidUFunctions::UntaggedFunction()
```

AST · строки 133–133

```
133 Пустое тело функции.
```

<a id="sym-332639"></a>

## UFakeToolsetWithInvalidUFunctions::NonStaticFunction

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 137 · function

```
void UFakeToolsetWithInvalidUFunctions::NonStaticFunction() const
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-332640"></a>

## UFakeToolsetWithInvalidUFunctions::SimplePrivateTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 141 · function

```
void UFakeToolsetWithInvalidUFunctions::SimplePrivateTool()
```

AST · строки 141–141

```
141 Пустое тело функции.
```

<a id="sym-332641"></a>

## UFakeErrorProneToolset::BuggyTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 157 · function

```
void UFakeErrorProneToolset::BuggyTool()
```

Передаёт управление UKismetSystemLibrary::RaiseScriptError с аргументами ErrorMessage. Сам вызов записан как отдельная инструкция.

AST · строки 157–160

```
159 Вызывает UKismetSystemLibrary::RaiseScriptError(ErrorMessage)
```

<a id="sym-332642"></a>

## UFakeToolsetWithObjectParams::TestObjectParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 172 · function

```
void UFakeToolsetWithObjectParams::TestObjectParam(UObject * TestObject)
```

AST · строки 172–172

```
172 Пустое тело функции.
```

<a id="sym-332643"></a>

## UFakeToolsetWithObjectParams::TestClassParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 175 · function

```
void UFakeToolsetWithObjectParams::TestClassParam(UClass * TestClass)
```

AST · строки 175–175

```
175 Пустое тело функции.
```

<a id="sym-332644"></a>

## UFakeToolsetWithVersionOverride::SimpleTool

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 187 · function

```
void UFakeToolsetWithVersionOverride::SimpleTool()
```

AST · строки 187–187

```
187 Пустое тело функции.
```

<a id="sym-332645"></a>

## UFakeToolsetWithVersionOverride::GetToolsetVersion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/FunctionLibraryToolsetTest.h, строка 189 · function

```
FString UFakeToolsetWithVersionOverride::GetToolsetVersion() const
```

AST · строки 189–192

```
191 Возвращает FString(TEXT("1.5"))
```

<a id="sym-332646"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 28 · function

```
FToolsetGuidConverterSpec,"AI.ToolsetRegistry.GuidConverterSpec",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FToolsetGuidConverterSpec)
```

Границы Ctags · строки 28–198

```
32 Объявляет — using namespace UE::ToolsetRegistry::Internal;
33 Объявляет — using namespace UE::ToolsetRegistry::Internal::ToolsetJson;
35 Вызывает It("Publishes a string-typed schema for FGuid properties", [this]() { UStruct* Struct = FGuidConverterTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName("TestGuid"); const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Property); if (!TestTrue("Schema", Schema.IsValid())) { return; } FString Type; TestTrue("Type", Schema->TryGetStringField(TEXT("type"), Type)); TestEqual("Type", Type, FString(TEXT("string"))); TestFalse("NoProperties", Schema->HasField(TEXT("properties"))); FString Description; TestTrue("Description", Schema->TryGetStringField(TEXT("description"), Description)); TestFalse("DescriptionNonEmpty", Description.IsEmpty()); FString Pattern; TestTrue("Pattern", Schema->TryGetStringField(TEXT("pattern"), Pattern)); TestFalse("PatternNonEmpty", Pattern.IsEmpty()); })
60 Вызывает It("Serializes FGuid as a hyphenated string", [this]() { UStruct* Struct = FGuidConverterTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName("TestGuid"); FGuidConverterTest TestIn; TestIn.TestGuid = SampleGuid; const TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestGuid); if (!TestTrue("OutJson", OutJson.IsValid())) { return; } TestEqual("Type", static_cast<int32>(OutJson->Type), static_cast<int32>(EJson::String)); TestEqual("Value", OutJson->AsString(), SampleHyphenated); })
78 Вызывает It("Round-trips FGuid through JSON", [this]() { UStruct* Struct = FGuidConverterTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName("TestGuid"); FGuidConverterTest TestIn; TestIn.TestGuid = SampleGuid; const TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestGuid); FGuidConverterTest TestOut; TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestGuid)); TestEqual("GuidCheck", TestOut.TestGuid, TestIn.TestGuid); })
93 Вызывает It("Rejects the un-hyphenated form", [this]() { TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), TEXT(R"({"testGuid": "E05FCC134D379D7AE23883859F29AD74"})")); TestTrue("Should have error", Result.HasError()); })
103 Вызывает It("Rejects the brace-wrapped form", [this]() { TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), FString::Printf(TEXT(R"({"testGuid": "{%s}"})"), *SampleHyphenated)); TestTrue("Should have error", Result.HasError()); })
113 Вызывает It("Rejects non-string JSON input", [this]() { TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), TEXT(R"({"testGuid": 42})")); TestTrue("Should have error", Result.HasError()); })
123 Вызывает It("Rejects malformed string input", [this]() { TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), TEXT(R"({"testGuid": "not-a-guid"})")); TestTrue("Should have error", Result.HasError()); })
133 Вызывает It("Accepts canonical hyphenated GUID via tool call", [this]() { TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), FString::Printf(TEXT(R"({"testGuid": "%s"})"), *SampleHyphenated)); TestFalse("Should not have error", Result.HasError()); })
143 Вызывает It("Accepts lowercase hyphenated GUID via tool call", [this]() { TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), FString::Printf(TEXT(R"({"testGuid": "%s"})"), *SampleHyphenated.ToLower())); TestFalse("Should not have error", Result.HasError()); })
153 Вызывает It("Rejects 36-char hyphenated input with non-hex characters", [this]() { TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), TEXT(R"({"testGuid": "XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX"})")); TestTrue("Should have error", Result.HasError()); })
163 Вызывает It("Can read FGuid default in UFunction inputSchema", [this]() { UFunction* FunctionPtr = UGuidConverterTestObject::StaticClass()->FindFunctionByName("TestDefault"); const TSharedPtr<FJsonObject> Schema = StructToJsonSchema(FunctionPtr); if (!TestTrue("Schema", Schema.IsValid())) { return; } const TSharedPtr<FJsonObject>* InputSchema = nullptr; if (!(TestTrue("Input", Schema->TryGetObjectField(TEXT("inputSchema"), InputSchema)) && InputSchema)) { return; } const TSharedPtr<FJsonObject>* Properties = nullptr; if (!(TestTrue("Properties", InputSchema->Get()->TryGetObjectField(TEXT("properties"), Properties)) && Properties)) { return; } const TSharedPtr<FJsonObject>* TestGuidSchema = nullptr; if (!(TestTrue("testGuid", Properties->Get()->TryGetObjectField(TEXT("testGuid"), TestGuidSchema)) && TestGuidSchema)) { return; } FString Type; TestTrue("Type", TestGuidSchema->Get()->TryGetStringField(TEXT("type"), Type)); TestEqual("Type", Type, FString(TEXT("string"))); FString Default; TestTrue("Default", TestGuidSchema->Get()->TryGetStringField(TEXT("default"), Default)); TestEqual("Default", Default, ZeroHyphenated); })
```

<a id="sym-332647"></a>

## END_DEFINE_SPEC::__anon0927e3350202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 36 · function

```
END_DEFINE_SPEC::__anon0927e3350202()
```

Лямбда AST · строки 36–58

```
35 Захват лямбды — [this]
37 Объявляет — UStruct* Struct = FGuidConverterTest::StaticStruct();
38 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestGuid");
39 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Property);
40 Если (!TestTrue("Schema", Schema.IsValid()))
42   Завершает вызов без значения
45 Объявляет — FString Type;
46 Вызывает TestTrue("Type", Schema->TryGetStringField(TEXT("type"), Type))
47 Вызывает TestEqual("Type", Type, FString(TEXT("string")))
49 Вызывает TestFalse("NoProperties", Schema->HasField(TEXT("properties")))
51 Объявляет — FString Description;
52 Вызывает TestTrue("Description", Schema->TryGetStringField(TEXT("description"), Description))
53 Вызывает TestFalse("DescriptionNonEmpty", Description.IsEmpty())
55 Объявляет — FString Pattern;
56 Вызывает TestTrue("Pattern", Schema->TryGetStringField(TEXT("pattern"), Pattern))
57 Вызывает TestFalse("PatternNonEmpty", Pattern.IsEmpty())
```

<a id="sym-332648"></a>

## END_DEFINE_SPEC::__anon0927e3350302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 61 · function

```
END_DEFINE_SPEC::__anon0927e3350302()
```

Лямбда AST · строки 61–76

```
60 Захват лямбды — [this]
62 Объявляет — UStruct* Struct = FGuidConverterTest::StaticStruct();
63 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestGuid");
65 Объявляет — FGuidConverterTest TestIn;
66 Записывает в TestIn.TestGuid значение SampleGuid
68 Объявляет — const TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestGuid);
69 Если (!TestTrue("OutJson", OutJson.IsValid()))
71   Завершает вызов без значения
74 Вызывает TestEqual("Type", static_cast<int32>(OutJson->Type), static_cast<int32>(EJson::String))
75 Вызывает TestEqual("Value", OutJson->AsString(), SampleHyphenated)
```

<a id="sym-332649"></a>

## END_DEFINE_SPEC::__anon0927e3350402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 79 · function

```
END_DEFINE_SPEC::__anon0927e3350402()
```

Лямбда AST · строки 79–91

```
78 Захват лямбды — [this]
80 Объявляет — UStruct* Struct = FGuidConverterTest::StaticStruct();
81 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestGuid");
83 Объявляет — FGuidConverterTest TestIn;
84 Записывает в TestIn.TestGuid значение SampleGuid
86 Объявляет — const TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestGuid);
88 Объявляет — FGuidConverterTest TestOut;
89 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestGuid))
90 Вызывает TestEqual("GuidCheck", TestOut.TestGuid, TestIn.TestGuid)
```

<a id="sym-332650"></a>

## END_DEFINE_SPEC::__anon0927e3350502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 94 · function

```
END_DEFINE_SPEC::__anon0927e3350502()
```

Лямбда AST · строки 94–101

```
93 Захват лямбды — [this]
95 Объявляет — TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>();
96 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), TEXT(R"({"testGuid": "E05FCC134D379D7AE23883859F29AD74"})"));
100 Вызывает TestTrue("Should have error", Result.HasError())
```

<a id="sym-332651"></a>

## END_DEFINE_SPEC::__anon0927e3350602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 104 · function

```
END_DEFINE_SPEC::__anon0927e3350602()
```

Лямбда AST · строки 104–111

```
103 Захват лямбды — [this]
105 Объявляет — TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>();
106 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), FString::Printf(TEXT(R"({"testGuid": "{%s}"})"), *SampleHyphenated));
110 Вызывает TestTrue("Should have error", Result.HasError())
```

<a id="sym-332652"></a>

## END_DEFINE_SPEC::__anon0927e3350702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 114 · function

```
END_DEFINE_SPEC::__anon0927e3350702()
```

Лямбда AST · строки 114–121

```
113 Захват лямбды — [this]
115 Объявляет — TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>();
116 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), TEXT(R"({"testGuid": 42})"));
120 Вызывает TestTrue("Should have error", Result.HasError())
```

<a id="sym-332653"></a>

## END_DEFINE_SPEC::__anon0927e3350802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 124 · function

```
END_DEFINE_SPEC::__anon0927e3350802()
```

Лямбда AST · строки 124–131

```
123 Захват лямбды — [this]
125 Объявляет — TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>();
126 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), TEXT(R"({"testGuid": "not-a-guid"})"));
130 Вызывает TestTrue("Should have error", Result.HasError())
```

<a id="sym-332654"></a>

## END_DEFINE_SPEC::__anon0927e3350902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 134 · function

```
END_DEFINE_SPEC::__anon0927e3350902()
```

Лямбда AST · строки 134–141

```
133 Захват лямбды — [this]
135 Объявляет — TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>();
136 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), FString::Printf(TEXT(R"({"testGuid": "%s"})"), *SampleHyphenated));
140 Вызывает TestFalse("Should not have error", Result.HasError())
```

<a id="sym-332655"></a>

## END_DEFINE_SPEC::__anon0927e3350a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 144 · function

```
END_DEFINE_SPEC::__anon0927e3350a02()
```

Лямбда AST · строки 144–151

```
143 Захват лямбды — [this]
145 Объявляет — TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>();
146 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), FString::Printf(TEXT(R"({"testGuid": "%s"})"), *SampleHyphenated.ToLower()));
150 Вызывает TestFalse("Should not have error", Result.HasError())
```

<a id="sym-332656"></a>

## END_DEFINE_SPEC::__anon0927e3350b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 154 · function

```
END_DEFINE_SPEC::__anon0927e3350b02()
```

Лямбда AST · строки 154–161

```
153 Захват лямбды — [this]
155 Объявляет — TObjectPtr<UGuidConverterTestObject> TestObject = NewObject<UGuidConverterTestObject>();
156 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestGuidParam"), TEXT(R"({"testGuid": "XXXXXXXX-XXXX-XXXX-XXXX-XXXXXXXXXXXX"})"));
160 Вызывает TestTrue("Should have error", Result.HasError())
```

<a id="sym-332657"></a>

## END_DEFINE_SPEC::__anon0927e3350c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.cpp, строка 164 · function

```
END_DEFINE_SPEC::__anon0927e3350c02()
```

Лямбда AST · строки 164–197

```
163 Захват лямбды — [this]
165 Объявляет — UFunction* FunctionPtr = UGuidConverterTestObject::StaticClass()->FindFunctionByName("TestDefault");
166 Объявляет — const TSharedPtr<FJsonObject> Schema = StructToJsonSchema(FunctionPtr);
167 Если (!TestTrue("Schema", Schema.IsValid()))
169   Завершает вызов без значения
172 Объявляет — const TSharedPtr<FJsonObject>* InputSchema = nullptr;
173 Если (!(TestTrue("Input", Schema->TryGetObjectField(TEXT("inputSchema"), InputSchema)) && InputSchema))
175   Завершает вызов без значения
178 Объявляет — const TSharedPtr<FJsonObject>* Properties = nullptr;
179 Если (!(TestTrue("Properties", InputSchema->Get()->TryGetObjectField(TEXT("properties"), Properties)) && Properties))
181   Завершает вызов без значения
184 Объявляет — const TSharedPtr<FJsonObject>* TestGuidSchema = nullptr;
185 Если (!(TestTrue("testGuid", Properties->Get()->TryGetObjectField(TEXT("testGuid"), TestGuidSchema)) && TestGuidSchema))
187   Завершает вызов без значения
190 Объявляет — FString Type;
191 Вызывает TestTrue("Type", TestGuidSchema->Get()->TryGetStringField(TEXT("type"), Type))
192 Вызывает TestEqual("Type", Type, FString(TEXT("string")))
194 Объявляет — FString Default;
195 Вызывает TestTrue("Default", TestGuidSchema->Get()->TryGetStringField(TEXT("default"), Default))
196 Вызывает TestEqual("Default", Default, ZeroHyphenated)
```

<a id="sym-332658"></a>

## UGuidConverterTestObject::TestGuidParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.h, строка 16 · function

```
void UGuidConverterTestObject::TestGuidParam(FGuid TestGuid)
```

AST · строки 16–16

```
16 Пустое тело функции.
```

<a id="sym-332659"></a>

## UGuidConverterTestObject::TestDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/GuidConverterTest.h, строка 19 · function

```
void UGuidConverterTestObject::TestDefault(FGuid TestGuid=FGuid ())
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-332660"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 16 · function

```
FToolsetRegistryJsonConversionSpec,"AI.ToolsetRegistry.JsonConversionTest",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FToolsetRegistryJsonConversionSpec)
```

Границы Ctags · строки 16–127

```
20 Объявляет — using namespace UE::ToolsetRegistry::Internal;
22 Вызывает Describe(TEXT("JsonStringToJsonObject"), [this]() { It(TEXT("should return no object from an empty string"), [this]() { TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT("")); TestFalse(TEXT("IsValid"), JsonObject.IsValid()); }); It(TEXT("should return no object given an invalid string"), [this]() { TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(R"json("a_value")json")); TestFalse(TEXT("IsValid"), JsonObject.IsValid()); }); It(TEXT("should return an object from a valid object string"), [this]() { TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(R"json({"hello": "world"})json")); if (!TestTrue(TEXT("IsValid"), JsonObject.IsValid())) return; TSharedPtr<FJsonValue> JsonValue = JsonObject->TryGetField(TEXT("hello")); if (!TestTrue(TEXT("Has 'hello' field"), JsonValue.IsValid())) return; TestEqual(TEXT("Field value"), JsonValue->AsString(), TEXT("world")); }); })
50 Вызывает Describe(TEXT("JsonObjectOrEmpty"), [this]() { It(TEXT("Should return an existing object when provided an object"), [this]() { TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(R"json({"hello": "world"})json")); TestEqual(TEXT("Json object"), &JsonObjectOrEmpty(JsonObject).Get(), JsonObject.Get()); }); It(TEXT("Should return an empty when provided no object"), [this]() { TSharedRef<FJsonObject> JsonObject = JsonObjectOrEmpty(TSharedPtr<FJsonObject>()); TestTrue(TEXT("Json object with no values"), JsonObject->Values.IsEmpty()); }); })
66 Вызывает Describe(TEXT("JsonStringToJsonValue"), [this]() { It(TEXT("should return no value from an empty string"), [this]() { TSharedPtr<FJsonValue> JsonValue = JsonStringToJsonValue(TEXT("")); TestFalse(TEXT("IsValid"), JsonValue.IsValid()); }); It(TEXT("should return no value given an invalid string"), [this]() { TSharedPtr<FJsonValue> JsonValue = JsonStringToJsonValue(TEXT(R"json(a_value)json")); TestFalse(TEXT("IsValid"), JsonValue.IsValid()); }); It(TEXT("should return a value from a valid value string"), [this]() { TSharedPtr<FJsonValue> JsonValue = JsonStringToJsonValue(TEXT(R"json("hello")json")); if (!TestTrue(TEXT("IsValid"), JsonValue.IsValid())) return; TestEqual(TEXT("Value"), JsonValue->AsString(), TEXT("hello")); }); })
90 Вызывает Describe(TEXT("JsonToString"), [this]() { It(TEXT("should return an empty object string from an empty object"), [this]() { TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>(); TestEqual( TEXT("No JSON object"), JsonToString(JsonObject), TEXT("{}")); }); It(TEXT("should return a JSON object string from a JSON object"), [this]() { TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetStringField(TEXT("hello"), TEXT("world")); TestEqual( TEXT("JSON object"), JsonToString(JsonObject), TEXT(R"json({"hello":"world"})json")); }); It(TEXT("should return a string value from a JSON value string"), [this]() { TSharedRef<FJsonValue> JsonValue = MakeShared<FJsonValueString>(TEXT("yo")); TestEqual( TEXT("JSON object"), JsonToString(JsonValue), FString::Printf(TEXT(R"json("%s")json"), *JsonValue->AsString())); }); It(TEXT("should return an null string from a null JSON value"), [this]() { TSharedRef<FJsonValue> JsonValue = MakeShared<FJsonValueNull>(); TestEqual( TEXT("JSON object"), JsonToString(JsonValue), TEXT("null")); }); })
```

<a id="sym-332661"></a>

## END_DEFINE_SPEC::__anon5ef756140102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 23 · function

```
END_DEFINE_SPEC::__anon5ef756140102()
```

Лямбда AST · строки 23–48

```
22 Захват лямбды — [this]
24 Вызывает It(TEXT("should return no object from an empty string"), [this]() { TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT("")); TestFalse(TEXT("IsValid"), JsonObject.IsValid()); })
30 Вызывает It(TEXT("should return no object given an invalid string"), [this]() { TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(R"json("a_value")json")); TestFalse(TEXT("IsValid"), JsonObject.IsValid()); })
37 Вызывает It(TEXT("should return an object from a valid object string"), [this]() { TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(R"json({"hello": "world"})json")); if (!TestTrue(TEXT("IsValid"), JsonObject.IsValid())) return; TSharedPtr<FJsonValue> JsonValue = JsonObject->TryGetField(TEXT("hello")); if (!TestTrue(TEXT("Has 'hello' field"), JsonValue.IsValid())) return; TestEqual(TEXT("Field value"), JsonValue->AsString(), TEXT("world")); })
```

<a id="sym-332662"></a>

## END_DEFINE_SPEC::__anon5ef756140102::__anon5ef756140202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anon5ef756140102::__anon5ef756140202()
```

Лямбда AST · строки 25–28

```
24 Захват лямбды — [this]
26 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(""));
27 Вызывает TestFalse(TEXT("IsValid"), JsonObject.IsValid())
```

<a id="sym-332663"></a>

## END_DEFINE_SPEC::__anon5ef756140102::__anon5ef756140302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 31 · function

```
END_DEFINE_SPEC::__anon5ef756140102::__anon5ef756140302()
```

Лямбда AST · строки 31–35

```
30 Захват лямбды — [this]
32 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(R"json("a_value")json"));
34 Вызывает TestFalse(TEXT("IsValid"), JsonObject.IsValid())
```

<a id="sym-332664"></a>

## END_DEFINE_SPEC::__anon5ef756140102::__anon5ef756140402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 38 · function

```
END_DEFINE_SPEC::__anon5ef756140102::__anon5ef756140402()
```

Лямбда AST · строки 38–47

```
37 Захват лямбды — [this]
39 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(R"json({"hello": "world"})json"));
41 Если (!TestTrue(TEXT("IsValid"), JsonObject.IsValid()))
41   Завершает вызов без значения
43 Объявляет — TSharedPtr<FJsonValue> JsonValue = JsonObject->TryGetField(TEXT("hello"));
44 Если (!TestTrue(TEXT("Has 'hello' field"), JsonValue.IsValid()))
44   Завершает вызов без значения
46 Вызывает TestEqual(TEXT("Field value"), JsonValue->AsString(), TEXT("world"))
```

<a id="sym-332665"></a>

## END_DEFINE_SPEC::__anon5ef756140502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 51 · function

```
END_DEFINE_SPEC::__anon5ef756140502()
```

Лямбда AST · строки 51–64

```
50 Захват лямбды — [this]
52 Вызывает It(TEXT("Should return an existing object when provided an object"), [this]() { TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(R"json({"hello": "world"})json")); TestEqual(TEXT("Json object"), &JsonObjectOrEmpty(JsonObject).Get(), JsonObject.Get()); })
59 Вызывает It(TEXT("Should return an empty when provided no object"), [this]() { TSharedRef<FJsonObject> JsonObject = JsonObjectOrEmpty(TSharedPtr<FJsonObject>()); TestTrue(TEXT("Json object with no values"), JsonObject->Values.IsEmpty()); })
```

<a id="sym-332666"></a>

## END_DEFINE_SPEC::__anon5ef756140502::__anon5ef756140602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 53 · function

```
END_DEFINE_SPEC::__anon5ef756140502::__anon5ef756140602()
```

Лямбда AST · строки 53–57

```
52 Захват лямбды — [this]
54 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(TEXT(R"json({"hello": "world"})json"));
56 Вызывает TestEqual(TEXT("Json object"), &JsonObjectOrEmpty(JsonObject).Get(), JsonObject.Get())
```

<a id="sym-332667"></a>

## END_DEFINE_SPEC::__anon5ef756140502::__anon5ef756140702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 60 · function

```
END_DEFINE_SPEC::__anon5ef756140502::__anon5ef756140702()
```

Лямбда AST · строки 60–63

```
59 Захват лямбды — [this]
61 Объявляет — TSharedRef<FJsonObject> JsonObject = JsonObjectOrEmpty(TSharedPtr<FJsonObject>());
62 Вызывает TestTrue(TEXT("Json object with no values"), JsonObject->Values.IsEmpty())
```

<a id="sym-332668"></a>

## END_DEFINE_SPEC::__anon5ef756140802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 67 · function

```
END_DEFINE_SPEC::__anon5ef756140802()
```

Лямбда AST · строки 67–88

```
66 Захват лямбды — [this]
68 Вызывает It(TEXT("should return no value from an empty string"), [this]() { TSharedPtr<FJsonValue> JsonValue = JsonStringToJsonValue(TEXT("")); TestFalse(TEXT("IsValid"), JsonValue.IsValid()); })
74 Вызывает It(TEXT("should return no value given an invalid string"), [this]() { TSharedPtr<FJsonValue> JsonValue = JsonStringToJsonValue(TEXT(R"json(a_value)json")); TestFalse(TEXT("IsValid"), JsonValue.IsValid()); })
81 Вызывает It(TEXT("should return a value from a valid value string"), [this]() { TSharedPtr<FJsonValue> JsonValue = JsonStringToJsonValue(TEXT(R"json("hello")json")); if (!TestTrue(TEXT("IsValid"), JsonValue.IsValid())) return; TestEqual(TEXT("Value"), JsonValue->AsString(), TEXT("hello")); })
```

<a id="sym-332669"></a>

## END_DEFINE_SPEC::__anon5ef756140802::__anon5ef756140902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 69 · function

```
END_DEFINE_SPEC::__anon5ef756140802::__anon5ef756140902()
```

Лямбда AST · строки 69–72

```
68 Захват лямбды — [this]
70 Объявляет — TSharedPtr<FJsonValue> JsonValue = JsonStringToJsonValue(TEXT(""));
71 Вызывает TestFalse(TEXT("IsValid"), JsonValue.IsValid())
```

<a id="sym-332670"></a>

## END_DEFINE_SPEC::__anon5ef756140802::__anon5ef756140a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 75 · function

```
END_DEFINE_SPEC::__anon5ef756140802::__anon5ef756140a02()
```

Лямбда AST · строки 75–79

```
74 Захват лямбды — [this]
76 Объявляет — TSharedPtr<FJsonValue> JsonValue = JsonStringToJsonValue(TEXT(R"json(a_value)json"));
78 Вызывает TestFalse(TEXT("IsValid"), JsonValue.IsValid())
```

<a id="sym-332671"></a>

## END_DEFINE_SPEC::__anon5ef756140802::__anon5ef756140b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 82 · function

```
END_DEFINE_SPEC::__anon5ef756140802::__anon5ef756140b02()
```

Лямбда AST · строки 82–87

```
81 Захват лямбды — [this]
83 Объявляет — TSharedPtr<FJsonValue> JsonValue = JsonStringToJsonValue(TEXT(R"json("hello")json"));
85 Если (!TestTrue(TEXT("IsValid"), JsonValue.IsValid()))
85   Завершает вызов без значения
86 Вызывает TestEqual(TEXT("Value"), JsonValue->AsString(), TEXT("hello"))
```

<a id="sym-332672"></a>

## END_DEFINE_SPEC::__anon5ef756140c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 91 · function

```
END_DEFINE_SPEC::__anon5ef756140c02()
```

Лямбда AST · строки 91–126

```
90 Захват лямбды — [this]
92 Вызывает It(TEXT("should return an empty object string from an empty object"), [this]() { TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>(); TestEqual( TEXT("No JSON object"), JsonToString(JsonObject), TEXT("{}")); })
99 Вызывает It(TEXT("should return a JSON object string from a JSON object"), [this]() { TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetStringField(TEXT("hello"), TEXT("world")); TestEqual( TEXT("JSON object"), JsonToString(JsonObject), TEXT(R"json({"hello":"world"})json")); })
109 Вызывает It(TEXT("should return a string value from a JSON value string"), [this]() { TSharedRef<FJsonValue> JsonValue = MakeShared<FJsonValueString>(TEXT("yo")); TestEqual( TEXT("JSON object"), JsonToString(JsonValue), FString::Printf(TEXT(R"json("%s")json"), *JsonValue->AsString())); })
118 Вызывает It(TEXT("should return an null string from a null JSON value"), [this]() { TSharedRef<FJsonValue> JsonValue = MakeShared<FJsonValueNull>(); TestEqual( TEXT("JSON object"), JsonToString(JsonValue), TEXT("null")); })
```

<a id="sym-332673"></a>

## END_DEFINE_SPEC::__anon5ef756140c02::__anon5ef756140d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 93 · function

```
END_DEFINE_SPEC::__anon5ef756140c02::__anon5ef756140d02()
```

Лямбда AST · строки 93–97

```
92 Захват лямбды — [this]
94 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
95 Вызывает TestEqual( TEXT("No JSON object"), JsonToString(JsonObject), TEXT("{}"))
```

<a id="sym-332674"></a>

## END_DEFINE_SPEC::__anon5ef756140c02::__anon5ef756140e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 100 · function

```
END_DEFINE_SPEC::__anon5ef756140c02::__anon5ef756140e02()
```

Лямбда AST · строки 100–107

```
99 Захват лямбды — [this]
101 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
102 Вызывает JsonObject->SetStringField(TEXT("hello"), TEXT("world"))
103 Вызывает TestEqual( TEXT("JSON object"), JsonToString(JsonObject), TEXT(R"json({"hello":"world"})json"))
```

<a id="sym-332675"></a>

## END_DEFINE_SPEC::__anon5ef756140c02::__anon5ef756140f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 110 · function

```
END_DEFINE_SPEC::__anon5ef756140c02::__anon5ef756140f02()
```

Лямбда AST · строки 110–116

```
109 Захват лямбды — [this]
111 Объявляет — TSharedRef<FJsonValue> JsonValue = MakeShared<FJsonValueString>(TEXT("yo"));
112 Вызывает TestEqual( TEXT("JSON object"), JsonToString(JsonValue), FString::Printf(TEXT(R"json("%s")json"), *JsonValue->AsString()))
```

<a id="sym-332676"></a>

## END_DEFINE_SPEC::__anon5ef756140c02::__anon5ef756141002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonConversionTest.cpp, строка 119 · function

```
END_DEFINE_SPEC::__anon5ef756140c02::__anon5ef756141002()
```

Лямбда AST · строки 119–125

```
118 Захват лямбды — [this]
120 Объявляет — TSharedRef<FJsonValue> JsonValue = MakeShared<FJsonValueNull>();
121 Вызывает TestEqual( TEXT("JSON object"), JsonToString(JsonValue), TEXT("null"))
```

<a id="sym-332677"></a>

## FToolsetRegistryJsonSchemaSpec::Define

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonSchemaTest.cpp, строка 24 · function

```
void FToolsetRegistryJsonSchemaSpec::Define()
```

AST · строки 24–105

```
26 Объявляет — using namespace UE::ToolsetRegistry::Internal;
28 Вызывает Describe(TEXT("CreateJsonSchema"), [this]() { It("can create a schema for an array with no constraints", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Array)), FString::Printf( TEXT(R"json({"description":"%s","type":"array"})json"), *ExpectedDescription)); }); It("can create a schema for a boolean", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Boolean)), FString::Printf( TEXT(R"json({"description":"%s","type":"boolean"})json"), *ExpectedDescription)); }); It("can create a schema for null", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Null)), FString::Printf( TEXT(R"json({"description":"%s","type":"null"})json"), *ExpectedDescription)); }); It("can create a schema for a number", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Number)), FString::Printf( TEXT(R"json({"description":"%s","type":"number"})json"), *ExpectedDescription)); }); It("can create a schema for a string", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::String)), FString::Printf( TEXT(R"json({"description":"%s","type":"string"})json"), *ExpectedDescription)); }); It("can create a schema for an empty object", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Object)), FString::Printf( TEXT(R"json({"description":"%s","type":"object"})json"), *ExpectedDescription)); }); It("can create a schema for an object", [this]() { const FString SpellDescription = TEXT("a spell to cast"); TSharedRef<FJsonObject> SpellSchema = CreateJsonSchema(SpellDescription, EJson::String); TSharedRef<FJsonObject> Properties = MakeShared<FJsonObject>(); Properties->SetObjectField(TEXT("spell"), SpellSchema); TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Object, Properties)), FString::Printf( TEXT(R"json({"description":"%s","type":"object","properties":%s})json"), *ExpectedDescription, *JsonToString(Properties))); }); })
```

<a id="sym-332678"></a>

## FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonSchemaTest.cpp, строка 29 · function

```
FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202()
```

Лямбда AST · строки 29–104

```
28 Захват лямбды — [this]
30 Вызывает It("can create a schema for an array with no constraints", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Array)), FString::Printf( TEXT(R"json({"description":"%s","type":"array"})json"), *ExpectedDescription)); })
40 Вызывает It("can create a schema for a boolean", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Boolean)), FString::Printf( TEXT(R"json({"description":"%s","type":"boolean"})json"), *ExpectedDescription)); })
50 Вызывает It("can create a schema for null", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Null)), FString::Printf( TEXT(R"json({"description":"%s","type":"null"})json"), *ExpectedDescription)); })
60 Вызывает It("can create a schema for a number", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Number)), FString::Printf( TEXT(R"json({"description":"%s","type":"number"})json"), *ExpectedDescription)); })
70 Вызывает It("can create a schema for a string", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::String)), FString::Printf( TEXT(R"json({"description":"%s","type":"string"})json"), *ExpectedDescription)); })
80 Вызывает It("can create a schema for an empty object", [this]() { TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Object)), FString::Printf( TEXT(R"json({"description":"%s","type":"object"})json"), *ExpectedDescription)); })
90 Вызывает It("can create a schema for an object", [this]() { const FString SpellDescription = TEXT("a spell to cast"); TSharedRef<FJsonObject> SpellSchema = CreateJsonSchema(SpellDescription, EJson::String); TSharedRef<FJsonObject> Properties = MakeShared<FJsonObject>(); Properties->SetObjectField(TEXT("spell"), SpellSchema); TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Object, Properties)), FString::Printf( TEXT(R"json({"description":"%s","type":"object","properties":%s})json"), *ExpectedDescription, *JsonToString(Properties))); })
```

<a id="sym-332679"></a>

## FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonSchemaTest.cpp, строка 31 · function

```
FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0302()
```

Лямбда AST · строки 31–38

```
30 Захват лямбды — [this]
32 Вызывает TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Array)), FString::Printf( TEXT(R"json({"description":"%s","type":"array"})json"), *ExpectedDescription))
```

<a id="sym-332680"></a>

## FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonSchemaTest.cpp, строка 41 · function

```
FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0402()
```

Лямбда AST · строки 41–48

```
40 Захват лямбды — [this]
42 Вызывает TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Boolean)), FString::Printf( TEXT(R"json({"description":"%s","type":"boolean"})json"), *ExpectedDescription))
```

<a id="sym-332681"></a>

## FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonSchemaTest.cpp, строка 51 · function

```
FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0502()
```

Лямбда AST · строки 51–58

```
50 Захват лямбды — [this]
52 Вызывает TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Null)), FString::Printf( TEXT(R"json({"description":"%s","type":"null"})json"), *ExpectedDescription))
```

<a id="sym-332682"></a>

## FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonSchemaTest.cpp, строка 61 · function

```
FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0602()
```

Лямбда AST · строки 61–68

```
60 Захват лямбды — [this]
62 Вызывает TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Number)), FString::Printf( TEXT(R"json({"description":"%s","type":"number"})json"), *ExpectedDescription))
```

<a id="sym-332683"></a>

## FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonSchemaTest.cpp, строка 71 · function

```
FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0702()
```

Лямбда AST · строки 71–78

```
70 Захват лямбды — [this]
72 Вызывает TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::String)), FString::Printf( TEXT(R"json({"description":"%s","type":"string"})json"), *ExpectedDescription))
```

<a id="sym-332684"></a>

## FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonSchemaTest.cpp, строка 81 · function

```
FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0802()
```

Лямбда AST · строки 81–88

```
80 Захват лямбды — [this]
82 Вызывает TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Object)), FString::Printf( TEXT(R"json({"description":"%s","type":"object"})json"), *ExpectedDescription))
```

<a id="sym-332685"></a>

## FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonSchemaTest.cpp, строка 91 · function

```
FToolsetRegistryJsonSchemaSpec::Define::__anon77c2217f0202::__anon77c2217f0902()
```

Лямбда AST · строки 91–103

```
90 Захват лямбды — [this]
92 Объявляет — const FString SpellDescription = TEXT("a spell to cast");
93 Объявляет — TSharedRef<FJsonObject> SpellSchema = CreateJsonSchema(SpellDescription, EJson::String);
95 Объявляет — TSharedRef<FJsonObject> Properties = MakeShared<FJsonObject>();
96 Вызывает Properties->SetObjectField(TEXT("spell"), SpellSchema)
97 Вызывает TestEqual( TEXT("JSON schema"), JsonToString(CreateJsonSchema(ExpectedDescription, EJson::Object, Properties)), FString::Printf( TEXT(R"json({"description":"%s","type":"object","properties":%s})json"), *ExpectedDescription, *JsonToString(Properties)))
```

<a id="sym-332686"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 19 · function

```
FToolsetRegistryJsonValueOrErrorSpec,"AI.ToolsetRegistry.JsonValueOrError",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FToolsetRegistryJsonValueOrErrorSpec)
```

Границы Ctags · строки 19–172

```
23 Объявляет — using namespace UE::ToolsetRegistry;
24 Объявляет — using namespace UE::ToolsetRegistry::Internal;
26 Вызывает Describe(TEXT("ToJsonObject"), [this]() { It(TEXT("should return a value if set"), [this]() { TSharedRef<FJsonValue> ExpectedValue = MakeShared<FJsonValueString>(TEXT("yo")); FJsonValueOrError ValueOrError = MakeValue(ExpectedValue); TSharedRef<FJsonObject> JsonObject = ValueOrError.ToJsonObject(); TestEqual( TEXT("JSON object"), JsonToString(JsonObject), FString::Printf(TEXT(R"json({"%s":%s})json"), *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *JsonToString(ExpectedValue))); }); It(TEXT("should return null if a null value is set"), [this]() { FJsonValueOrError ValueOrError = MakeValue(TSharedPtr<FJsonValue>()); TSharedRef<FJsonObject> JsonObject = ValueOrError.ToJsonObject(); TestEqual( TEXT("JSON object"), JsonToString(JsonObject), FString::Printf(TEXT(R"json({"%s":null})json"), *FJsonValueOrError::DefaultDescriptor.ValueFieldName)); }); It(TEXT("should return an error if set"), [this]() { FString ExpectedError = TEXT("Failed"); FJsonValueOrError ValueOrError = MakeError(ExpectedError); TSharedRef<FJsonObject> JsonObject = ValueOrError.ToJsonObject(); TestEqual( TEXT("JSON object"), JsonToString(JsonObject), FString::Printf(TEXT(R"json({"%s":"%s"})json"), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *ExpectedError)); }); })
66 Вызывает Describe(TEXT("ToJsonString"), [this]() { It(TEXT("should return a value if set"), [this]() { FJsonValueOrError ValueOrError = MakeValue(MakeShared<FJsonValueString>(TEXT("yo"))); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), ValueOrError.ToJsonString()); }); It(TEXT("should return an error if set"), [this]() { FJsonValueOrError ValueOrError = MakeError(TEXT("Failed")); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), ValueOrError.ToJsonString()); }); })
87 Вызывает Describe(TEXT("FromJsonStringOrError"), [this]() { It(TEXT("should return a value if set"), [this]() { FString ExpectedValueString = TEXT(R"json("yo")json"); FJsonValueOrError ValueOrError = FJsonValueOrError::FromJsonStringOrError(MakeValue(ExpectedValueString)); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), FString::Printf( TEXT(R"json({"%s":%s})json"), *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *ExpectedValueString)); }); It(TEXT("should return an error if set"), [this]() { FString ExpectedError = TEXT("Failed"); FJsonValueOrError ValueOrError = FJsonValueOrError::FromJsonStringOrError(MakeError(ExpectedError)); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), FString::Printf( TEXT(R"json({"%s":"%s"})json"), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *ExpectedError)); }); It(TEXT("should fail if provided an invalid JSON string"), [this]() { FString NotJson = TEXT("not_json"); FJsonValueOrError ValueOrError = FJsonValueOrError::FromJsonStringOrError(MakeValue(NotJson)); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), FString::Printf( TEXT(R"json({"%s":"Failed to parse JSON result '%s'"})json"), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *NotJson)); }); })
133 Вызывает Describe(TEXT("GetJsonSchema"), [this]() { It(TEXT("should return a value / error schema from an object schema"), [this]() { TSharedRef<FJsonObject> NestedSchema = CreateJsonSchema(TEXT("magic"), EJson::String); TSharedRef<FJsonObject> Schema = FJsonValueOrError::GetJsonSchema(NestedSchema); TestEqual( TEXT("JSON schema"), JsonToString(Schema), FString::Printf( TEXT( R"json({"description":"%s","type":"object","properties":{)json" R"json("%s":%s,"%s":{"description":"%s","type":"string"}}})json"), *FJsonValueOrError::DefaultDescriptor.ObjectDescription, *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *JsonToString(NestedSchema), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *FJsonValueOrError::DefaultDescriptor.ErrorFieldDescription)); }); It(TEXT("should return a value / error schema with a null value from no schema"), [this]() { TSharedRef<FJsonObject> Schema = FJsonValueOrError::GetJsonSchema(TSharedPtr<FJsonObject>()); TestEqual( TEXT("JSON schema"), JsonToString(Schema), FString::Printf( TEXT( R"json({"description":"%s","type":"object","properties":{)json" R"json("%s":{"description":"%s","type":"null"},)json" R"json("%s":{"description":"%s","type":"string"}}})json"), *FJsonValueOrError::DefaultDescriptor.ObjectDescription, *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *FJsonValueOrError::DefaultDescriptor.NullValueFieldDescription, *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *FJsonValueOrError::DefaultDescriptor.ErrorFieldDescription)); }); })
```

<a id="sym-332687"></a>

## END_DEFINE_SPEC::__anond1d129f60102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 27 · function

```
END_DEFINE_SPEC::__anond1d129f60102()
```

Лямбда AST · строки 27–64

```
26 Захват лямбды — [this]
28 Вызывает It(TEXT("should return a value if set"), [this]() { TSharedRef<FJsonValue> ExpectedValue = MakeShared<FJsonValueString>(TEXT("yo")); FJsonValueOrError ValueOrError = MakeValue(ExpectedValue); TSharedRef<FJsonObject> JsonObject = ValueOrError.ToJsonObject(); TestEqual( TEXT("JSON object"), JsonToString(JsonObject), FString::Printf(TEXT(R"json({"%s":%s})json"), *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *JsonToString(ExpectedValue))); })
41 Вызывает It(TEXT("should return null if a null value is set"), [this]() { FJsonValueOrError ValueOrError = MakeValue(TSharedPtr<FJsonValue>()); TSharedRef<FJsonObject> JsonObject = ValueOrError.ToJsonObject(); TestEqual( TEXT("JSON object"), JsonToString(JsonObject), FString::Printf(TEXT(R"json({"%s":null})json"), *FJsonValueOrError::DefaultDescriptor.ValueFieldName)); })
52 Вызывает It(TEXT("should return an error if set"), [this]() { FString ExpectedError = TEXT("Failed"); FJsonValueOrError ValueOrError = MakeError(ExpectedError); TSharedRef<FJsonObject> JsonObject = ValueOrError.ToJsonObject(); TestEqual( TEXT("JSON object"), JsonToString(JsonObject), FString::Printf(TEXT(R"json({"%s":"%s"})json"), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *ExpectedError)); })
```

<a id="sym-332688"></a>

## END_DEFINE_SPEC::__anond1d129f60102::__anond1d129f60202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 29 · function

```
END_DEFINE_SPEC::__anond1d129f60102::__anond1d129f60202()
```

Лямбда AST · строки 29–39

```
28 Захват лямбды — [this]
30 Объявляет — TSharedRef<FJsonValue> ExpectedValue = MakeShared<FJsonValueString>(TEXT("yo"));
31 Объявляет — FJsonValueOrError ValueOrError = MakeValue(ExpectedValue);
32 Объявляет — TSharedRef<FJsonObject> JsonObject = ValueOrError.ToJsonObject();
33 Вызывает TestEqual( TEXT("JSON object"), JsonToString(JsonObject), FString::Printf(TEXT(R"json({"%s":%s})json"), *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *JsonToString(ExpectedValue)))
```

<a id="sym-332689"></a>

## END_DEFINE_SPEC::__anond1d129f60102::__anond1d129f60302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 42 · function

```
END_DEFINE_SPEC::__anond1d129f60102::__anond1d129f60302()
```

Лямбда AST · строки 42–50

```
41 Захват лямбды — [this]
43 Объявляет — FJsonValueOrError ValueOrError = MakeValue(TSharedPtr<FJsonValue>());
44 Объявляет — TSharedRef<FJsonObject> JsonObject = ValueOrError.ToJsonObject();
45 Вызывает TestEqual( TEXT("JSON object"), JsonToString(JsonObject), FString::Printf(TEXT(R"json({"%s":null})json"), *FJsonValueOrError::DefaultDescriptor.ValueFieldName))
```

<a id="sym-332690"></a>

## END_DEFINE_SPEC::__anond1d129f60102::__anond1d129f60402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 53 · function

```
END_DEFINE_SPEC::__anond1d129f60102::__anond1d129f60402()
```

Лямбда AST · строки 53–63

```
52 Захват лямбды — [this]
54 Объявляет — FString ExpectedError = TEXT("Failed");
55 Объявляет — FJsonValueOrError ValueOrError = MakeError(ExpectedError);
56 Объявляет — TSharedRef<FJsonObject> JsonObject = ValueOrError.ToJsonObject();
57 Вызывает TestEqual( TEXT("JSON object"), JsonToString(JsonObject), FString::Printf(TEXT(R"json({"%s":"%s"})json"), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *ExpectedError))
```

<a id="sym-332691"></a>

## END_DEFINE_SPEC::__anond1d129f60502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 67 · function

```
END_DEFINE_SPEC::__anond1d129f60502()
```

Лямбда AST · строки 67–85

```
66 Захват лямбды — [this]
68 Вызывает It(TEXT("should return a value if set"), [this]() { FJsonValueOrError ValueOrError = MakeValue(MakeShared<FJsonValueString>(TEXT("yo"))); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), ValueOrError.ToJsonString()); })
77 Вызывает It(TEXT("should return an error if set"), [this]() { FJsonValueOrError ValueOrError = MakeError(TEXT("Failed")); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), ValueOrError.ToJsonString()); })
```

<a id="sym-332692"></a>

## END_DEFINE_SPEC::__anond1d129f60502::__anond1d129f60602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 69 · function

```
END_DEFINE_SPEC::__anond1d129f60502::__anond1d129f60602()
```

Лямбда AST · строки 69–75

```
68 Захват лямбды — [this]
70 Объявляет — FJsonValueOrError ValueOrError = MakeValue(MakeShared<FJsonValueString>(TEXT("yo")));
71 Вызывает TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), ValueOrError.ToJsonString())
```

<a id="sym-332693"></a>

## END_DEFINE_SPEC::__anond1d129f60502::__anond1d129f60702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 78 · function

```
END_DEFINE_SPEC::__anond1d129f60502::__anond1d129f60702()
```

Лямбда AST · строки 78–84

```
77 Захват лямбды — [this]
79 Объявляет — FJsonValueOrError ValueOrError = MakeError(TEXT("Failed"));
80 Вызывает TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), ValueOrError.ToJsonString())
```

<a id="sym-332694"></a>

## END_DEFINE_SPEC::__anond1d129f60802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 88 · function

```
END_DEFINE_SPEC::__anond1d129f60802()
```

Лямбда AST · строки 88–131

```
87 Захват лямбды — [this]
89 Вызывает It(TEXT("should return a value if set"), [this]() { FString ExpectedValueString = TEXT(R"json("yo")json"); FJsonValueOrError ValueOrError = FJsonValueOrError::FromJsonStringOrError(MakeValue(ExpectedValueString)); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), FString::Printf( TEXT(R"json({"%s":%s})json"), *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *ExpectedValueString)); })
104 Вызывает It(TEXT("should return an error if set"), [this]() { FString ExpectedError = TEXT("Failed"); FJsonValueOrError ValueOrError = FJsonValueOrError::FromJsonStringOrError(MakeError(ExpectedError)); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), FString::Printf( TEXT(R"json({"%s":"%s"})json"), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *ExpectedError)); })
118 Вызывает It(TEXT("should fail if provided an invalid JSON string"), [this]() { FString NotJson = TEXT("not_json"); FJsonValueOrError ValueOrError = FJsonValueOrError::FromJsonStringOrError(MakeValue(NotJson)); TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), FString::Printf( TEXT(R"json({"%s":"Failed to parse JSON result '%s'"})json"), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *NotJson)); })
```

<a id="sym-332695"></a>

## END_DEFINE_SPEC::__anond1d129f60802::__anond1d129f60902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anond1d129f60802::__anond1d129f60902()
```

Лямбда AST · строки 90–101

```
89 Захват лямбды — [this]
91 Объявляет — FString ExpectedValueString = TEXT(R"json("yo")json");
92 Объявляет — FJsonValueOrError ValueOrError = FJsonValueOrError::FromJsonStringOrError(MakeValue(ExpectedValueString));
94 Вызывает TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), FString::Printf( TEXT(R"json({"%s":%s})json"), *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *ExpectedValueString))
```

<a id="sym-332696"></a>

## END_DEFINE_SPEC::__anond1d129f60802::__anond1d129f60a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 105 · function

```
END_DEFINE_SPEC::__anond1d129f60802::__anond1d129f60a02()
```

Лямбда AST · строки 105–116

```
104 Захват лямбды — [this]
106 Объявляет — FString ExpectedError = TEXT("Failed");
107 Объявляет — FJsonValueOrError ValueOrError = FJsonValueOrError::FromJsonStringOrError(MakeError(ExpectedError));
109 Вызывает TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), FString::Printf( TEXT(R"json({"%s":"%s"})json"), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *ExpectedError))
```

<a id="sym-332697"></a>

## END_DEFINE_SPEC::__anond1d129f60802::__anond1d129f60b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 119 · function

```
END_DEFINE_SPEC::__anond1d129f60802::__anond1d129f60b02()
```

Лямбда AST · строки 119–130

```
118 Захват лямбды — [this]
120 Объявляет — FString NotJson = TEXT("not_json");
121 Объявляет — FJsonValueOrError ValueOrError = FJsonValueOrError::FromJsonStringOrError(MakeValue(NotJson));
123 Вызывает TestEqual( TEXT("JSON object"), JsonToString(ValueOrError.ToJsonObject()), FString::Printf( TEXT(R"json({"%s":"Failed to parse JSON result '%s'"})json"), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *NotJson))
```

<a id="sym-332698"></a>

## END_DEFINE_SPEC::__anond1d129f60c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 134 · function

```
END_DEFINE_SPEC::__anond1d129f60c02()
```

Лямбда AST · строки 134–171

```
133 Захват лямбды — [this]
135 Вызывает It(TEXT("should return a value / error schema from an object schema"), [this]() { TSharedRef<FJsonObject> NestedSchema = CreateJsonSchema(TEXT("magic"), EJson::String); TSharedRef<FJsonObject> Schema = FJsonValueOrError::GetJsonSchema(NestedSchema); TestEqual( TEXT("JSON schema"), JsonToString(Schema), FString::Printf( TEXT( R"json({"description":"%s","type":"object","properties":{)json" R"json("%s":%s,"%s":{"description":"%s","type":"string"}}})json"), *FJsonValueOrError::DefaultDescriptor.ObjectDescription, *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *JsonToString(NestedSchema), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *FJsonValueOrError::DefaultDescriptor.ErrorFieldDescription)); })
153 Вызывает It(TEXT("should return a value / error schema with a null value from no schema"), [this]() { TSharedRef<FJsonObject> Schema = FJsonValueOrError::GetJsonSchema(TSharedPtr<FJsonObject>()); TestEqual( TEXT("JSON schema"), JsonToString(Schema), FString::Printf( TEXT( R"json({"description":"%s","type":"object","properties":{)json" R"json("%s":{"description":"%s","type":"null"},)json" R"json("%s":{"description":"%s","type":"string"}}})json"), *FJsonValueOrError::DefaultDescriptor.ObjectDescription, *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *FJsonValueOrError::DefaultDescriptor.NullValueFieldDescription, *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *FJsonValueOrError::DefaultDescriptor.ErrorFieldDescription)); })
```

<a id="sym-332699"></a>

## END_DEFINE_SPEC::__anond1d129f60c02::__anond1d129f60d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 136 · function

```
END_DEFINE_SPEC::__anond1d129f60c02::__anond1d129f60d02()
```

Лямбда AST · строки 136–151

```
135 Захват лямбды — [this]
137 Объявляет — TSharedRef<FJsonObject> NestedSchema = CreateJsonSchema(TEXT("magic"), EJson::String);
138 Объявляет — TSharedRef<FJsonObject> Schema = FJsonValueOrError::GetJsonSchema(NestedSchema);
139 Вызывает TestEqual( TEXT("JSON schema"), JsonToString(Schema), FString::Printf( TEXT( R"json({"description":"%s","type":"object","properties":{)json" R"json("%s":%s,"%s":{"description":"%s","type":"string"}}})json"), *FJsonValueOrError::DefaultDescriptor.ObjectDescription, *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *JsonToString(NestedSchema), *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *FJsonValueOrError::DefaultDescriptor.ErrorFieldDescription))
```

<a id="sym-332700"></a>

## END_DEFINE_SPEC::__anond1d129f60c02::__anond1d129f60e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/JsonValueOrErrorTest.cpp, строка 154 · function

```
END_DEFINE_SPEC::__anond1d129f60c02::__anond1d129f60e02()
```

Лямбда AST · строки 154–170

```
153 Захват лямбды — [this]
155 Объявляет — TSharedRef<FJsonObject> Schema = FJsonValueOrError::GetJsonSchema(TSharedPtr<FJsonObject>());
157 Вызывает TestEqual( TEXT("JSON schema"), JsonToString(Schema), FString::Printf( TEXT( R"json({"description":"%s","type":"object","properties":{)json" R"json("%s":{"description":"%s","type":"null"},)json" R"json("%s":{"description":"%s","type":"string"}}})json"), *FJsonValueOrError::DefaultDescriptor.ObjectDescription, *FJsonValueOrError::DefaultDescriptor.ValueFieldName, *FJsonValueOrError::DefaultDescriptor.NullValueFieldDescription, *FJsonValueOrError::DefaultDescriptor.ErrorFieldName, *FJsonValueOrError::DefaultDescriptor.ErrorFieldDescription))
```

<a id="sym-332701"></a>

## UE::ToolsetRegistry::__anon1ae4db4b0111::PrintJsonToLog

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 29 · function

```
void UE::ToolsetRegistry::__anon1ae4db4b0111::PrintJsonToLog(const TCHAR * Name,const TSharedPtr<FJsonObject> & JsonObject)
```

AST · строки 29–43

```
32 Если (JsonObject)
34   Объявляет — FString JsonString = UE::ToolsetRegistry::Internal::JsonToString(JsonObject.ToSharedRef());
36   Вызывает UE_LOGF(LogToolsetRegistry, Display, "Json \"%ls\" is valid -\n%ls", Name, *JsonString)
39 Иначе
41   Вызывает UE_LOGF(LogToolsetRegistry, Error, "Json \"%ls\" is invalid.", Name)
```

<a id="sym-332702"></a>

## UE::ToolsetRegistry::__anon1ae4db4b0111::TestCreateToolCall

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 54 · function

```
TSharedPtr<FObjectFunctionToolCall> UE::ToolsetRegistry::__anon1ae4db4b0111::TestCreateToolCall(FAutomationTestBase & Test,TObjectPtr<UObject> InstanceObject,const FString & FunctionName)
```

AST · строки 54–66

```
58 Объявляет — auto ToolCall = FObjectFunctionToolCall::Create(InstanceObject.Get(), *FunctionName);
60 Вызывает Test.TestTrue( FString::Printf( TEXT("Construct object function tool call for function %s of %s"), *FunctionName, *InstanceObject->GetName()), ToolCall.IsValid())
65 Возвращает ToolCall
```

<a id="sym-332703"></a>

## UE::ToolsetRegistry::__anon1ae4db4b0111::TestCreateToolCall

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 71 · function

```
TOptional<FStrongObjectFunctionToolCall<ObjectT>> UE::ToolsetRegistry::__anon1ae4db4b0111::TestCreateToolCall(FAutomationTestBase & Test,const FString & FunctionName)
```

AST · строки 71–89

```
74 Объявляет — TOptional<FStrongObjectFunctionToolCall<ObjectT>> ToolCallReference;
75 Объявляет — auto InstanceObject = NewObject<ObjectT>();
76 Если (Test.TestTrue( FString::Printf(TEXT("Constructed object %s"), *ObjectT::StaticClass()->GetName()), InstanceObject != nullptr))
80   Объявляет — auto ToolCall = TestCreateToolCall(Test, InstanceObject, FunctionName);
81   Если (ToolCall)
83     Вызывает ToolCallReference.Emplace()
84     Записывает в ToolCallReference->ToolCall значение ToolCall
85     Записывает в ToolCallReference->InstanceObject значение TStrongObjectPtr(InstanceObject)
88 Возвращает ToolCallReference
```

<a id="sym-332704"></a>

## UE::ToolsetRegistry::__anon1ae4db4b0111::TestHasNoError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 92 · function

```
bool UE::ToolsetRegistry::__anon1ae4db4b0111::TestHasNoError(FAutomationTestBase & Test,FJsonValueOrError & Result)
```

AST · строки 92–97

```
94 Объявляет — const FString* Error = Result.TryGetError();
95 Возвращает !Error || Test.TestEqual(TEXT("Tool call result has no error."), *Error, TEXT(""))
```

<a id="sym-332705"></a>

## UE::ToolsetRegistry::__anon1ae4db4b0111::TestHasValue

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 100 · function

```
TSharedPtr<FJsonObject> UE::ToolsetRegistry::__anon1ae4db4b0111::TestHasValue(FAutomationTestBase & Test,FJsonValueOrError & Result)
```

AST · строки 100–117

```
103 Объявляет — TSharedPtr<FJsonObject> JsonObject;
104 Если (TestHasNoError(Test, Result) && Test.TestTrue(TEXT("Tool call result has value."), Result.HasValue()))
107   Объявляет — auto JsonValue = Result.GetValue();
108   Если (Test.TestTrue(TEXT("Tool call result has valid value."), JsonValue.IsValid()))
110     Записывает в JsonObject значение JsonValue->AsObject()
111     Ветка препроцессора — #if DEBUG_PRINT_JSONS_TO_LOG
112       Вызывает PrintJsonToLog(TEXT("Tool call result value"), JsonValue.ToSharedRef())
116 Возвращает JsonObject
```

<a id="sym-332706"></a>

## UE::ToolsetRegistry::__anon1ae4db4b0111::TestHasReturnValueField

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 120 · function

```
const TSharedPtr<FJsonObject> UE::ToolsetRegistry::__anon1ae4db4b0111::TestHasReturnValueField(FAutomationTestBase & Test,FJsonValueOrError & Result,EJson JsonType)
```

AST · строки 120–132

```
123 Объявляет — const TSharedPtr<FJsonObject> JsonObject = TestHasValue(Test, Result);
124 Если (JsonObject && !Test.TestTrue( TEXT("Tool call result has returnValue."), JsonObject->HasTypedField(TEXT("returnValue"), JsonType)))
129   Возвращает TSharedPtr<FJsonObject>()
131 Возвращает JsonObject
```

<a id="sym-332707"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 138 · function

```
FObjectFunctionToolCallTest,"AI.ToolsetRegistry.ObjectFunctionToolCall",ToolsetRegistryTest::Flags END_DEFINE_SPEC(FObjectFunctionToolCallTest)
```

Границы Ctags · строки 138–282

```
142 Объявляет — using namespace UE::ToolsetRegistry;
143 Объявляет — using namespace UE::ToolsetRegistry::Internal;
145 Вызывает Describe(TEXT("ExecuteToolCall"), [this]() { It(TEXT("should execute a function with a required parameter"), [this]() { static constexpr float ClassFloatValue = 20.0f; static constexpr float FunctionInputFloatValue = 3.0f; auto ToolCallRef = TestCreateToolCall<UToolCallFakeClass>(*this, TEXT("TestFuncWithRequiredParam")); if (!ToolCallRef.IsSet()) return; ToolCallRef->InstanceObject->Float = ClassFloatValue; // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), FString::Printf( TEXT(R"json({"InFloat": %f})json"), FunctionInputFloatValue))), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::Number); if (!JsonObject) return; TestNearlyEqual( TEXT("Tool call result value's returnValue"), static_cast<float>(JsonObject->GetNumberField(TEXT("returnValue"))), InstanceObject->TestFuncWithRequiredParam(FunctionInputFloatValue), 0.0001f); })); }); It(TEXT("should execute a function with an optional parameter"), [this]() { static constexpr float ClassFloatValue = 20.0f; auto ToolCallRef = TestCreateToolCall<UToolCallFakeClass>(*this, TEXT("TestFuncWithOptionalParam")); if (!ToolCallRef.IsSet()) return; ToolCallRef->InstanceObject->Float = ClassFloatValue; // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute(), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::Number); if (!JsonObject) return; TestNearlyEqual( TEXT("Tool call result value's returnValue"), static_cast<float>(JsonObject->GetNumberField(TEXT("returnValue"))), InstanceObject->TestFuncWithOptionalParam(), 0.0001f); })); }); It(TEXT("should execute an asynchronous function"), [this]() { auto ToolCallRef = TestCreateToolCall<UToolCallAsyncResultReturnPropertyTest>( *this, TEXT("SlowGreeting")); if (!ToolCallRef.IsSet()) return; // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), TEXT(R"json({"Subject": "world", "DelayInSeconds": 0.1})json"))), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::String); if (!JsonObject) return; TestEqual( TEXT("Return value"), JsonObject->GetStringField(TEXT("returnValue")), TEXT("Hello world")); })); }); It(TEXT("should execute an asynchronous function that returns an error"), [this]() { auto ToolCallRef = TestCreateToolCall<UToolCallAsyncResultReturnPropertyTest>( *this, TEXT("SlowError")); if (!ToolCallRef.IsSet()) return; static FString ErrorMessage = TEXT("Failed"); // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), FString::Printf( TEXT(R"json({"Error": "%s", "DelayInSeconds": 0.1})json"), *ErrorMessage))), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { if (!TestTrue(TEXT("Has Error"), ToolCallResult.HasError())) return; TestEqual(TEXT("Error Matches"), ToolCallResult.GetError(), ErrorMessage); })); }); It(TEXT("should fail to execute an asynchronous function that returns null"), [this]() { auto ToolCallRef = TestCreateToolCall<UToolCallAsyncResultReturnPropertyTest>( *this, TEXT("Broken")); if (!ToolCallRef.IsSet()) return; // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute(), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { if (!TestTrue(TEXT("Has Error"), ToolCallResult.HasError())) return; TestEqual( TEXT("Error Matches"), ToolCallResult.GetError(), TEXT("Broken failed to return a UToolCallAsyncResult instance.")); })); }); })
```

<a id="sym-332708"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 146 · function

```
END_DEFINE_SPEC::__anon1ae4db4b0202()
```

Лямбда AST · строки 146–281

```
145 Захват лямбды — [this]
147 Вызывает It(TEXT("should execute a function with a required parameter"), [this]() { static constexpr float ClassFloatValue = 20.0f; static constexpr float FunctionInputFloatValue = 3.0f; auto ToolCallRef = TestCreateToolCall<UToolCallFakeClass>(*this, TEXT("TestFuncWithRequiredParam")); if (!ToolCallRef.IsSet()) return; ToolCallRef->InstanceObject->Float = ClassFloatValue; // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), FString::Printf( TEXT(R"json({"InFloat": %f})json"), FunctionInputFloatValue))), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::Number); if (!JsonObject) return; TestNearlyEqual( TEXT("Tool call result value's returnValue"), static_cast<float>(JsonObject->GetNumberField(TEXT("returnValue"))), InstanceObject->TestFuncWithRequiredParam(FunctionInputFloatValue), 0.0001f); })); })
179 Вызывает It(TEXT("should execute a function with an optional parameter"), [this]() { static constexpr float ClassFloatValue = 20.0f; auto ToolCallRef = TestCreateToolCall<UToolCallFakeClass>(*this, TEXT("TestFuncWithOptionalParam")); if (!ToolCallRef.IsSet()) return; ToolCallRef->InstanceObject->Float = ClassFloatValue; // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute(), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::Number); if (!JsonObject) return; TestNearlyEqual( TEXT("Tool call result value's returnValue"), static_cast<float>(JsonObject->GetNumberField(TEXT("returnValue"))), InstanceObject->TestFuncWithOptionalParam(), 0.0001f); })); })
207 Вызывает It(TEXT("should execute an asynchronous function"), [this]() { auto ToolCallRef = TestCreateToolCall<UToolCallAsyncResultReturnPropertyTest>( *this, TEXT("SlowGreeting")); if (!ToolCallRef.IsSet()) return; // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), TEXT(R"json({"Subject": "world", "DelayInSeconds": 0.1})json"))), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::String); if (!JsonObject) return; TestEqual( TEXT("Return value"), JsonObject->GetStringField(TEXT("returnValue")), TEXT("Hello world")); })); })
235 Вызывает It(TEXT("should execute an asynchronous function that returns an error"), [this]() { auto ToolCallRef = TestCreateToolCall<UToolCallAsyncResultReturnPropertyTest>( *this, TEXT("SlowError")); if (!ToolCallRef.IsSet()) return; static FString ErrorMessage = TEXT("Failed"); // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), FString::Printf( TEXT(R"json({"Error": "%s", "DelayInSeconds": 0.1})json"), *ErrorMessage))), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { if (!TestTrue(TEXT("Has Error"), ToolCallResult.HasError())) return; TestEqual(TEXT("Error Matches"), ToolCallResult.GetError(), ErrorMessage); })); })
260 Вызывает It(TEXT("should fail to execute an asynchronous function that returns null"), [this]() { auto ToolCallRef = TestCreateToolCall<UToolCallAsyncResultReturnPropertyTest>( *this, TEXT("Broken")); if (!ToolCallRef.IsSet()) return; // Execute. AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute(), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { if (!TestTrue(TEXT("Has Error"), ToolCallResult.HasError())) return; TestEqual( TEXT("Error Matches"), ToolCallResult.GetError(), TEXT("Broken failed to return a UToolCallAsyncResult instance.")); })); })
```

<a id="sym-332709"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 148 · function

```
END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0302()
```

Лямбда AST · строки 148–177

```
147 Захват лямбды — [this]
149 Объявляет — static constexpr float ClassFloatValue = 20.0f;
150 Объявляет — static constexpr float FunctionInputFloatValue = 3.0f;
152 Объявляет — auto ToolCallRef = TestCreateToolCall<UToolCallFakeClass>(*this, TEXT("TestFuncWithRequiredParam"));
154 Если (!ToolCallRef.IsSet())
154   Завершает вызов без значения
155 Записывает в ToolCallRef->InstanceObject->Float значение ClassFloatValue
158 Вызывает AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), FString::Printf( TEXT(R"json({"InFloat": %f})json"), FunctionInputFloatValue))), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::Number); if (!JsonObject) return; TestNearlyEqual( TEXT("Tool call result value's returnValue"), static_cast<float>(JsonObject->GetNumberField(TEXT("returnValue"))), InstanceObject->TestFuncWithRequiredParam(FunctionInputFloatValue), 0.0001f); }))
```

<a id="sym-332710"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0302::__anon1ae4db4b0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 167 · function

```
void END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0302::__anon1ae4db4b0402( FJsonValueOrError&& ToolCallResult)
```

Лямбда AST · строки 167–176

```
165 Захват лямбды — [this, InstanceObject = ToolCallRef->InstanceObject]
168 Объявляет — TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::Number);
170 Если (!JsonObject)
170   Завершает вызов без значения
171 Вызывает TestNearlyEqual( TEXT("Tool call result value's returnValue"), static_cast<float>(JsonObject->GetNumberField(TEXT("returnValue"))), InstanceObject->TestFuncWithRequiredParam(FunctionInputFloatValue), 0.0001f)
```

<a id="sym-332711"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 180 · function

```
END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0502()
```

Лямбда AST · строки 180–205

```
179 Захват лямбды — [this]
181 Объявляет — static constexpr float ClassFloatValue = 20.0f;
183 Объявляет — auto ToolCallRef = TestCreateToolCall<UToolCallFakeClass>(*this, TEXT("TestFuncWithOptionalParam"));
185 Если (!ToolCallRef.IsSet())
185   Завершает вызов без значения
186 Записывает в ToolCallRef->InstanceObject->Float значение ClassFloatValue
189 Вызывает AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute(), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::Number); if (!JsonObject) return; TestNearlyEqual( TEXT("Tool call result value's returnValue"), static_cast<float>(JsonObject->GetNumberField(TEXT("returnValue"))), InstanceObject->TestFuncWithOptionalParam(), 0.0001f); }))
```

<a id="sym-332712"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0502::__anon1ae4db4b0602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 194 · function

```
void END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0502::__anon1ae4db4b0602( FJsonValueOrError&& ToolCallResult)
```

Лямбда AST · строки 194–204

```
192 Захват лямбды — [this, InstanceObject = ToolCallRef->InstanceObject]
195 Объявляет — TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::Number);
197 Если (!JsonObject)
197   Завершает вызов без значения
199 Вызывает TestNearlyEqual( TEXT("Tool call result value's returnValue"), static_cast<float>(JsonObject->GetNumberField(TEXT("returnValue"))), InstanceObject->TestFuncWithOptionalParam(), 0.0001f)
```

<a id="sym-332713"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 208 · function

```
END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0702()
```

Лямбда AST · строки 208–233

```
207 Захват лямбды — [this]
209 Объявляет — auto ToolCallRef = TestCreateToolCall<UToolCallAsyncResultReturnPropertyTest>( *this, TEXT("SlowGreeting"));
212 Если (!ToolCallRef.IsSet())
212   Завершает вызов без значения
215 Вызывает AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), TEXT(R"json({"Subject": "world", "DelayInSeconds": 0.1})json"))), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::String); if (!JsonObject) return; TestEqual( TEXT("Return value"), JsonObject->GetStringField(TEXT("returnValue")), TEXT("Hello world")); }))
```

<a id="sym-332714"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0702::__anon1ae4db4b0802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 223 · function

```
void END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0702::__anon1ae4db4b0802( FJsonValueOrError&& ToolCallResult)
```

Лямбда AST · строки 223–232

```
221 Захват лямбды — [this, InstanceObject = ToolCallRef->InstanceObject]
224 Объявляет — TSharedPtr<FJsonObject> JsonObject = TestHasReturnValueField(*this, ToolCallResult, EJson::String);
226 Если (!JsonObject)
226   Завершает вызов без значения
228 Вызывает TestEqual( TEXT("Return value"), JsonObject->GetStringField(TEXT("returnValue")), TEXT("Hello world"))
```

<a id="sym-332715"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 236 · function

```
END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0902()
```

Лямбда AST · строки 236–258

```
235 Захват лямбды — [this]
237 Объявляет — auto ToolCallRef = TestCreateToolCall<UToolCallAsyncResultReturnPropertyTest>( *this, TEXT("SlowError"));
240 Если (!ToolCallRef.IsSet())
240   Завершает вызов без значения
242 Объявляет — static FString ErrorMessage = TEXT("Failed");
244 Вызывает AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), FString::Printf( TEXT(R"json({"Error": "%s", "DelayInSeconds": 0.1})json"), *ErrorMessage))), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { if (!TestTrue(TEXT("Has Error"), ToolCallResult.HasError())) return; TestEqual(TEXT("Error Matches"), ToolCallResult.GetError(), ErrorMessage); }))
```

<a id="sym-332716"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0902::__anon1ae4db4b0a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 254 · function

```
void END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0902::__anon1ae4db4b0a02( FJsonValueOrError&& ToolCallResult)
```

Лямбда AST · строки 254–257

```
252 Захват лямбды — [this, InstanceObject = ToolCallRef->InstanceObject]
255 Если (!TestTrue(TEXT("Has Error"), ToolCallResult.HasError()))
255   Завершает вызов без значения
256 Вызывает TestEqual(TEXT("Error Matches"), ToolCallResult.GetError(), ErrorMessage)
```

<a id="sym-332717"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 261 · function

```
END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0b02()
```

Лямбда AST · строки 261–280

```
260 Захват лямбды — [this]
262 Объявляет — auto ToolCallRef = TestCreateToolCall<UToolCallAsyncResultReturnPropertyTest>( *this, TEXT("Broken"));
265 Если (!ToolCallRef.IsSet())
265   Завершает вызов без значения
268 Вызывает AddCommand( FUntilFutureCommand::Create<FJsonValueOrError>( ToolCallRef->ToolCall->Execute(), [this, InstanceObject = ToolCallRef->InstanceObject]( FJsonValueOrError&& ToolCallResult) -> void { if (!TestTrue(TEXT("Has Error"), ToolCallResult.HasError())) return; TestEqual( TEXT("Error Matches"), ToolCallResult.GetError(), TEXT("Broken failed to return a UToolCallAsyncResult instance.")); }))
```

<a id="sym-332718"></a>

## END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0b02::__anon1ae4db4b0c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.cpp, строка 273 · function

```
void END_DEFINE_SPEC::__anon1ae4db4b0202::__anon1ae4db4b0b02::__anon1ae4db4b0c02( FJsonValueOrError&& ToolCallResult)
```

Лямбда AST · строки 273–279

```
271 Захват лямбды — [this, InstanceObject = ToolCallRef->InstanceObject]
274 Если (!TestTrue(TEXT("Has Error"), ToolCallResult.HasError()))
274   Завершает вызов без значения
275 Вызывает TestEqual( TEXT("Error Matches"), ToolCallResult.GetError(), TEXT("Broken failed to return a UToolCallAsyncResult instance."))
```

<a id="sym-332719"></a>

## UToolCallFakeClass::TestFuncWithRequiredParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.h, строка 20 · function

```
float UToolCallFakeClass::TestFuncWithRequiredParam(const float InFloat) const
```

AST · строки 20–23

```
22 Возвращает 100.0f + Float + InFloat
```

<a id="sym-332720"></a>

## UToolCallFakeClass::TestFuncWithOptionalParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ObjectFunctionToolCallTest.h, строка 26 · function

```
float UToolCallFakeClass::TestFuncWithOptionalParam(const float InFloat=3.0f) const
```

AST · строки 26–29

```
28 Возвращает 100.0f + Float + InFloat
```

<a id="sym-332721"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.cpp, строка 16 · function

```
FToolsetRegistryPropertyAccessorsTest,"AI.ToolsetRegistry.PropertyAccessors",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FToolsetRegistryPropertyAccessorsTest)
```

Границы Ctags · строки 16–79

```
20 Объявляет — using namespace UE::ToolsetRegistry::Internal;
22 Вызывает Describe(TEXT("PropertyValueAsObject"), [this]() { It(TEXT("Should return a matching object property for null value"), [this]() { FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestObjectProperty(*this); if (!Property) return; FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct; auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestObject); if (!TestTrue(TEXT("Matches object"), MaybeObject.IsSet())) return; TestTrue(TEXT("Matches value"), (*MaybeObject).Get() == TestStruct.TestObject.Get()); }); It(TEXT("Should return a matching object property for non-null value"), [this]() { FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestObjectProperty(*this); if (!Property) return; FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct; TestStruct.TestObject = NewObject<UToolsetRegistryPropertyAccessorsTestObject>(); auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestObject); if (!TestTrue(TEXT("Matches object"), MaybeObject.IsSet())) return; TestTrue(TEXT("Matches value"), (*MaybeObject).Get() == TestStruct.TestObject.Get()); }); It(TEXT("Should not return a non-matching object property value"), [this]() { FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestAssetManager(*this); if (!Property) return; FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct; auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestAssetManager); TestFalse(TEXT("Does not match object"), MaybeObject.IsSet()); }); It(TEXT("Should not return a non-matching property value"), [this]() { FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindIntProperty(*this); if (!Property) return; FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct; auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestObject); TestFalse(TEXT("Does not match object"), MaybeObject.IsSet()); }); })
```

<a id="sym-332722"></a>

## END_DEFINE_SPEC::__anon94b0cd1f0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.cpp, строка 23 · function

```
END_DEFINE_SPEC::__anon94b0cd1f0102()
```

Лямбда AST · строки 23–78

```
22 Захват лямбды — [this]
24 Вызывает It(TEXT("Should return a matching object property for null value"), [this]() { FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestObjectProperty(*this); if (!Property) return; FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct; auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestObject); if (!TestTrue(TEXT("Matches object"), MaybeObject.IsSet())) return; TestTrue(TEXT("Matches value"), (*MaybeObject).Get() == TestStruct.TestObject.Get()); })
38 Вызывает It(TEXT("Should return a matching object property for non-null value"), [this]() { FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestObjectProperty(*this); if (!Property) return; FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct; TestStruct.TestObject = NewObject<UToolsetRegistryPropertyAccessorsTestObject>(); auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestObject); if (!TestTrue(TEXT("Matches object"), MaybeObject.IsSet())) return; TestTrue(TEXT("Matches value"), (*MaybeObject).Get() == TestStruct.TestObject.Get()); })
53 Вызывает It(TEXT("Should not return a non-matching object property value"), [this]() { FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestAssetManager(*this); if (!Property) return; FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct; auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestAssetManager); TestFalse(TEXT("Does not match object"), MaybeObject.IsSet()); })
66 Вызывает It(TEXT("Should not return a non-matching property value"), [this]() { FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindIntProperty(*this); if (!Property) return; FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct; auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestObject); TestFalse(TEXT("Does not match object"), MaybeObject.IsSet()); })
```

<a id="sym-332723"></a>

## END_DEFINE_SPEC::__anon94b0cd1f0102::__anon94b0cd1f0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anon94b0cd1f0102::__anon94b0cd1f0202()
```

Лямбда AST · строки 25–36

```
24 Захват лямбды — [this]
26 Объявляет — FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestObjectProperty(*this);
28 Если (!Property)
28   Завершает вызов без значения
30 Объявляет — FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct;
31 Объявляет — auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestObject);
34 Если (!TestTrue(TEXT("Matches object"), MaybeObject.IsSet()))
34   Завершает вызов без значения
35 Вызывает TestTrue(TEXT("Matches value"), (*MaybeObject).Get() == TestStruct.TestObject.Get())
```

<a id="sym-332724"></a>

## END_DEFINE_SPEC::__anon94b0cd1f0102::__anon94b0cd1f0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.cpp, строка 39 · function

```
END_DEFINE_SPEC::__anon94b0cd1f0102::__anon94b0cd1f0302()
```

Лямбда AST · строки 39–51

```
38 Захват лямбды — [this]
40 Объявляет — FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestObjectProperty(*this);
42 Если (!Property)
42   Завершает вызов без значения
44 Объявляет — FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct;
45 Записывает в TestStruct.TestObject значение NewObject<UToolsetRegistryPropertyAccessorsTestObject>()
46 Объявляет — auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestObject);
49 Если (!TestTrue(TEXT("Matches object"), MaybeObject.IsSet()))
49   Завершает вызов без значения
50 Вызывает TestTrue(TEXT("Matches value"), (*MaybeObject).Get() == TestStruct.TestObject.Get())
```

<a id="sym-332725"></a>

## END_DEFINE_SPEC::__anon94b0cd1f0102::__anon94b0cd1f0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.cpp, строка 54 · function

```
END_DEFINE_SPEC::__anon94b0cd1f0102::__anon94b0cd1f0402()
```

Лямбда AST · строки 54–64

```
53 Захват лямбды — [this]
55 Объявляет — FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestAssetManager(*this);
57 Если (!Property)
57   Завершает вызов без значения
59 Объявляет — FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct;
60 Объявляет — auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestAssetManager);
63 Вызывает TestFalse(TEXT("Does not match object"), MaybeObject.IsSet())
```

<a id="sym-332726"></a>

## END_DEFINE_SPEC::__anon94b0cd1f0102::__anon94b0cd1f0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.cpp, строка 67 · function

```
END_DEFINE_SPEC::__anon94b0cd1f0102::__anon94b0cd1f0502()
```

Лямбда AST · строки 67–77

```
66 Захват лямбды — [this]
68 Объявляет — FProperty* Property = FToolsetRegistryPropertyValueAsObjectTestStruct::FindIntProperty(*this);
70 Если (!Property)
70   Завершает вызов без значения
72 Объявляет — FToolsetRegistryPropertyValueAsObjectTestStruct TestStruct;
73 Объявляет — auto MaybeObject = PropertyValueAsObject<UToolsetRegistryPropertyAccessorsTestObject>( Property, &TestStruct.TestObject);
76 Вызывает TestFalse(TEXT("Does not match object"), MaybeObject.IsSet())
```

<a id="sym-332727"></a>

## FToolsetRegistryPropertyValueAsObjectTestStruct::FindPropertyByName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.h, строка 36 · function

```
FProperty * FToolsetRegistryPropertyValueAsObjectTestStruct::FindPropertyByName(FAutomationTestBase & Test,const FString & PropertyName)
```

AST · строки 36–47

```
39 Объявляет — FProperty* Property = StaticStruct()->FindPropertyByName(*PropertyName);
40 Если (!Test.TestTrue( FString::Printf(TEXT("Has %s"), *PropertyName), Property != nullptr))
44   Возвращает nullptr
46 Возвращает Property
```

<a id="sym-332728"></a>

## FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestObjectProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.h, строка 49 · function

```
FProperty * FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestObjectProperty(FAutomationTestBase & Test)
```

AST · строки 49–52

```
51 Возвращает FindPropertyByName(Test, TEXT("TestObject"))
```

<a id="sym-332729"></a>

## FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestAssetManager

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.h, строка 54 · function

```
FProperty * FToolsetRegistryPropertyValueAsObjectTestStruct::FindTestAssetManager(FAutomationTestBase & Test)
```

AST · строки 54–57

```
56 Возвращает FindPropertyByName(Test, TEXT("TestAssetManager"))
```

<a id="sym-332730"></a>

## FToolsetRegistryPropertyValueAsObjectTestStruct::FindIntProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PropertyAccessorsTest.h, строка 59 · function

```
FProperty * FToolsetRegistryPropertyValueAsObjectTestStruct::FindIntProperty(FAutomationTestBase & Test)
```

AST · строки 59–62

```
61 Возвращает FindPropertyByName(Test, TEXT("TestInt"))
```

<a id="sym-332731"></a>

## FPythonAutomationTestAccessor::ParseJsonStringArray

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PythonTestRunnerTest.cpp, строка 17 · function

```
TValueOrError<TArray<FString>,FString> FPythonAutomationTestAccessor::ParseJsonStringArray(const FString & StringArrayJson)
```

Возвращает результат UE::ToolsetRegistry::FPythonAutomationTest::ParseJsonStringArray с аргументами StringArrayJson. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 17–21

```
20 Возвращает UE::ToolsetRegistry::FPythonAutomationTest::ParseJsonStringArray(StringArrayJson)
```

<a id="sym-332732"></a>

## FPythonAutomationTestAccessor::RunTestRunnerPythonCode

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PythonTestRunnerTest.cpp, строка 23 · function

```
TValueOrError<FString,FString> FPythonAutomationTestAccessor::RunTestRunnerPythonCode(const FString & CodeToRun,const FString & ErrorContext)
```

Возвращает результат UE::ToolsetRegistry::FPythonAutomationTest::RunTestRunnerPythonCode с аргументами  CodeToRun, ErrorContext. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 23–28

```
26 Возвращает UE::ToolsetRegistry::FPythonAutomationTest::RunTestRunnerPythonCode( CodeToRun, ErrorContext)
```

<a id="sym-332733"></a>

## FPythonAutomationTestAccessor::StartTestExecution

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PythonTestRunnerTest.cpp, строка 30 · function

```
TValueOrError<FString,FString> FPythonAutomationTestAccessor::StartTestExecution(UE::ToolsetRegistry::FPythonAutomationTest & Test,const FString & TestId)
```

Возвращает результат Test.StartTestExecution с аргументами TestId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 30–34

```
33 Возвращает Test.StartTestExecution(TestId)
```

<a id="sym-332734"></a>

## FPythonAutomationTestAccessor::PollForTestCompletion

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PythonTestRunnerTest.cpp, строка 36 · function

```
bool FPythonAutomationTestAccessor::PollForTestCompletion(UE::ToolsetRegistry::FPythonAutomationTest & Test,const FString & TestId)
```

Возвращает результат Test.PollForTestCompletion с аргументами TestId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 36–40

```
39 Возвращает Test.PollForTestCompletion(TestId)
```

<a id="sym-332735"></a>

## FPythonTestRunnerAccessor::SetRunTestDelegate

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/PythonTestRunnerTest.cpp, строка 46 · function

```
void FPythonTestRunnerAccessor::SetRunTestDelegate(TStrongObjectPtr<UPythonTestRunner> Runner,TFunction<void (const FString &)> && RunTestDelegate)
```

AST · строки 46–51

```
50 Записывает в Runner->RunTestDelegate значение MoveTemp(RunTestDelegate)
```

<a id="sym-332736"></a>

## TestObjectRefSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 20 · prototype

```
BEGIN_DEFINE_SPEC (FToolsetReferenceConverterSpec,"AI.ToolsetRegistry.ReferenceConverterSpec",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter)void TestObjectRefSchema(const TSharedPtr<FJsonObject> & Schema,UClass * Class,bool IsClass)
```

Реализация для этой записи пока не установлена.

<a id="sym-332737"></a>

## TestObjectRefData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 21 · prototype

```
void TestObjectRefData(const TSharedPtr<FJsonObject> & Schema,const FString & Expected)
```

Реализация для этой записи пока не установлена.

<a id="sym-332738"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 22 · function

```
END_DEFINE_SPEC(FToolsetReferenceConverterSpec)
```

Границы Ctags · строки 22–55

```
27 Если (!TestTrue("Schema", Schema.IsValid()))
27   Завершает вызов без значения
29 Объявляет — FString Type;
30 Вызывает TestTrue("Type", Schema->TryGetStringField(TEXT("type"), Type))
31 Вызывает TestEqual("Type", Type, FString(TEXT("object")))
33 Если (Class)
35   Объявляет — FString Title;
36   Вызывает TestTrue("Title", Schema->TryGetStringField(TEXT("title"), Title))
37   Объявляет — FString ClassPrefix(IsClass ? TEXT("Class@") : TEXT(""));
38   Вызывает TestEqual("Title", Title, ClassPrefix + Class->GetPathName())
41 Объявляет — const TSharedPtr<FJsonObject>* Properties = nullptr;
42 Если (!(TestTrue("Properties", Schema->TryGetObjectField(TEXT("properties"), Properties)) && Properties))
45   Завершает вызов без значения
47 Объявляет — const TSharedPtr<FJsonObject>* RefPath = nullptr;
48 Если (!(TestTrue("RefPath", Properties->Get()->TryGetObjectField(TEXT("refPath"), RefPath)) && RefPath))
51   Завершает вызов без значения
53 Вызывает TestTrue("RefPath", RefPath->Get()->TryGetStringField(TEXT("type"), Type))
54 Вызывает TestEqual("RefPath", Type, FString(TEXT("string")))
```

<a id="sym-332739"></a>

## FToolsetReferenceConverterSpec::TestObjectRefData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 57 · function

```
void FToolsetReferenceConverterSpec::TestObjectRefData(const TSharedPtr<FJsonObject> & Schema,const FString & Expected)
```

AST · строки 57–65

```
60 Если (!TestTrue("Schema", Schema.IsValid()))
60   Завершает вызов без значения
62 Объявляет — FString RefPath;
63 Вызывает TestTrue("Unpack", Schema->TryGetStringField(TEXT("refPath"), RefPath))
64 Вызывает TestEqual("RefPath", RefPath, Expected)
```

<a id="sym-332740"></a>

## FToolsetReferenceConverterSpec::Define

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 67 · function

```
void FToolsetReferenceConverterSpec::Define()
```

AST с фрагментами · строки 67–807

```
69 Объявляет — using namespace UE::ToolsetRegistry::Internal;
70 Объявляет — using namespace UE::ToolsetRegistry::Internal::ToolsetJson;
72 Вызывает It("Converts UObject* property to reference schema", [this]() { UStruct* Struct = FReferenceConverterTest::StaticStruct(); FProperty* Prop = Struct->FindPropertyByName("TestObject"); const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop); TestObjectRefSchema(Schema, UReferenceConverterTestObject::StaticClass(), false); })
80 Вызывает It("Converts UObject* property to and from JSON", [this]() { FReferenceConverterTest TestIn; TObjectPtr<UReferenceConverterTestObject> TestOther = NewObject<UReferenceConverterTestObject>(); TestIn.TestObject = TestOther; UStruct* Struct = FReferenceConverterTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName("TestObject"); TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestObject); TestObjectRefData(OutJson->AsObject(), TestOther->GetPathName()); FReferenceConverterTest TestOut; TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestObject)); TestEqual("RefCheck", TestIn.TestObject, TestOut.TestObject); })
97 Вызывает It("Ensures refs can be set from all forms of null", [this]() { FReferenceConverterTest Test; TObjectPtr<UReferenceConverterTestObject> TestOther = NewObject<UReferenceConverterTestObject>(); UStruct* Struct = FReferenceConverterTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName("TestObject"); TSharedPtr<FJsonObject> JsonRef = MakeShared<FJsonObject>(); // Null Json type. Test.TestObject = TestOther; TestEqual("RefCheck", Test.TestObject, TestOther); JsonRef->SetField(FString(TEXT("refPath")), MakeShared<FJsonValueNull>()); TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(JsonRef), Property, &Test.TestObject)); TestEqual("RefCheck", Test.TestObject, TObjectPtr<UReferenceConverterTestObject>()); // None is the UE standard. Test.TestObject = TestOther; TestEqual("RefCheck", Test.TestObject, TestOther); JsonRef->SetStringField(FString(TEXT("refPath")), FString(TEXT("None"))); TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(JsonRef), Property, &Test.TestObject)); TestEqual("RefCheck", Test.TestObject, TObjectPtr<UReferenceConverterTestObject>()); // Empty string also means null. Test.TestObject = TestOther; TestEqual("RefCheck", Test.TestObject, TestOther); JsonRef->SetStringField(FString(TEXT("refPath")), FString(TEXT(""))); TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(JsonRef), Property, &Test.TestObject)); TestEqual("RefCheck", Test.TestObject, TObjectPtr<UReferenceConverterTestObject>()); // And we also support null just in case. Test.TestObject = TestOther; TestEqual("RefCheck", Test.TestObject, TestOther); JsonRef->SetStringField(FString(TEXT("refPath")), FString(TEXT("null"))); TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(JsonRef), Property, &Test.TestObject)); TestEqual("RefCheck", Test.TestObject, TObjectPtr<UReferenceConverterTestObject>()); })
138 Вызывает It("Accepts null for optional parameter", [this]() { TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestOptionalObject"), TEXT(R"({"testObject": {"refPath": ""}})")); TestFalse("Should not have error", Result.HasError()); })
147 Вызывает It("Rejects null for non-optional object properties", [this]() { TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestObjectParam"), TEXT(R"({"testObject": {"refPath": ""}})")); if (!TestTrue("Should have error", Result.HasError())) { return; } TestTrue("Error message", Result.GetError().Contains(TEXT("None is not valid value for property"))); })
162 Вызывает It("Rejects invalid object path in object properties", [this]() { TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestObjectParam"), TEXT(R"({"testObject": {"refPath": "/Invalid/Path/DoesNotExist.DoesNotExist"}})")); if (!TestTrue("Should have error", Result.HasError())) { return; } TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid Object for property"))); })
177 Вызывает It("Rejects wrong object type in object properties", [this]() { TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSpecObjectParam"), FString::Printf( TEXT(R"({"testObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName())); if (!TestTrue("Should have error", Result.HasError())) { return; } TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid ReferenceConverterTestObject for property"))); })
193 Вызывает It("Rejects a destroyed object in object properties", [this]() { // FindObject still resolves an object that is destroyed but not yet collected, so without this // rejection the property would be left pointing at an object GC is about to reclaim. UReferenceConverterTestObject* Destroyed = NewObject<UReferenceConverterTestObject>(); const FString DestroyedPath = Destroyed->GetPathName(); Destroyed->MarkAsGarbage(); TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSpecObjectParam"), FString::Printf(TEXT(R"({"testObject": {"refPath": "%s"}})"), *DestroyedPath)); if (!TestTrue("Should have error", Result.HasError())) { return; } TestTrue("Error identifies the object as destroyed", Result.GetError().Contains(TEXT("has been destroyed and cannot be used for property"))); })
214 Вызывает It("Rejects invalid path for class properties", [this]() { TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestClassParam"), TEXT(R"({"testClass": {"refPath": "/Invalid/Class/Path.Path"}})")); if (!TestTrue("Should have error", Result.HasError())) { return; } TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid Class for property"))); })
229 Вызывает It("Rejects non-class object for class properties", [this]() { TObjectPtr<UReferenceConverterTestObject> TestObj = NewObject<UReferenceConverterTestObject>(); TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestClassParam"), FString::Printf(TEXT(R"({"testClass": {"refPath": "%s"}})"), *TestObj->GetPathName())); if (!TestTrue("Should have error", Result.HasError())) { return; } TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid Class for property"))); })
245 Вызывает It("Rejects a destroyed object for class properties", [this]() { // The destroyed check runs ahead of the type check, so a stale path is reported as stale rather // than as the type mismatch it would also have been. UReferenceConverterTestObject* Destroyed = NewObject<UReferenceConverterTestObject>(); const FString DestroyedPath = Destroyed->GetPathName(); Destroyed->MarkAsGarbage(); TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestClassParam"), FString::Printf(TEXT(R"({"testClass": {"refPath": "%s"}})"), *DestroyedPath)); if (!TestTrue("Should have error", Result.HasError())) { return; } TestTrue("Error identifies the object as destroyed", Result.GetError().Contains(TEXT("has been destroyed and cannot be used for property"))); })
266 Вызывает It("Rejects class not matching metaclass constraint in properties", [this]() { FString WrongClassPath = UObject::StaticClass()->GetPathName(); TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSubClassParam"), FString::Printf(TEXT(R"({"testClass": {"refPath": "%s"}})"), *WrongClassPath)); if (!TestTrue("Should have error", Result.HasError())) { return; } TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid ReferenceConverterTestObject for property"))); })
282 Вызывает It("Rejects wrong type for soft object reference", [this]() { FString InvalidJson = FString::Printf( TEXT(R"({"testObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName()); TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSoftObjectParam"), InvalidJson); if (!TestTrue("Should have error", Result.HasError())) return; TestTrue("Error message", Result.GetError().Contains(TEXT("is not valid ReferenceConverterTestObject"))); })
298 Вызывает It("Allows valid soft object reference", [this]() { UReferenceConverterTestObject* TestObj = NewObject<UReferenceConverterTestObject>(); FString ValidJson = FString::Printf( TEXT(R"({"testObject": {"refPath": "%s"}})"), *TestObj->GetPathName()); TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>(); UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSoftObjectParam"), ValidJson); TestFalse("Should not have error", Result.HasError()); })
313 Вызывает It("Accepts Blueprint asset path for FSoftClassPath parameter", [this]() { // Regression test: before the fix, FSoftClassPath validation called AssetData.GetClass() // which returns UBlueprint for Blueprint assets. Since UBlueprint is not a child of UClass, // it incorrectly raised a script error. The fix adds an explicit check for UBlueprint. // Create a transient Blueprint and register it with the Asset Registry so that // AssetData.IsValid() is true, which is required to exercise the validation branch. UBlueprint* Blueprint = NewObject<UBlueprint>( GetTransientPackage(), TEXT("TestBlueprintForSoftClassPathValidation"), RF_Transient); Blueprint->AddToRoot(); FAssetRegistryModule& AssetRegistryModule = FModuleManager::LoadModuleChecked<FAssetRegistryModule>("AssetRegistry"); IAssetRegistry& AssetRegistry = AssetRegistryModule.Get(); AssetRegistry.AssetCreated(Blueprint); ON_SCOPE_EXIT { AssetRegistry.AssetDeleted(Blueprint); Blueprint->RemoveFromRoot(); }
336 Объявляет — FString BlueprintPath = Blueprint->GetPathName();
337 Объявляет — FString Json = FString::Printf( TEXT(R"({"testClassPath": {"refPath": "%s"}})"), *BlueprintPath);
340 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
341 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSoftClassPathParam"), Json);
345 Вызывает TestFalse("Blueprint asset path should be accepted for FSoftClassPath", Result.HasError())
```

<a id="sym-332741"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 73 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0102()
```

Лямбда AST · строки 73–78

```
72 Захват лямбды — [this]
74 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
75 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestObject");
76 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop);
77 Вызывает TestObjectRefSchema(Schema, UReferenceConverterTestObject::StaticClass(), false)
```

<a id="sym-332742"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 81 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0202()
```

Лямбда AST · строки 81–95

```
80 Захват лямбды — [this]
82 Объявляет — FReferenceConverterTest TestIn;
83 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestOther = NewObject<UReferenceConverterTestObject>();
84 Записывает в TestIn.TestObject значение TestOther
86 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
87 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestObject");
89 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestObject);
90 Вызывает TestObjectRefData(OutJson->AsObject(), TestOther->GetPathName())
92 Объявляет — FReferenceConverterTest TestOut;
93 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestObject))
94 Вызывает TestEqual("RefCheck", TestIn.TestObject, TestOut.TestObject)
```

<a id="sym-332743"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 98 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0302()
```

Лямбда AST · строки 98–136

```
97 Захват лямбды — [this]
99 Объявляет — FReferenceConverterTest Test;
100 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestOther = NewObject<UReferenceConverterTestObject>();
101 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
102 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestObject");
103 Объявляет — TSharedPtr<FJsonObject> JsonRef = MakeShared<FJsonObject>();
106 Записывает в Test.TestObject значение TestOther
107 Вызывает TestEqual("RefCheck", Test.TestObject, TestOther)
108 Вызывает JsonRef->SetField(FString(TEXT("refPath")), MakeShared<FJsonValueNull>())
109 Вызывает TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(JsonRef), Property, &Test.TestObject))
111 Вызывает TestEqual("RefCheck", Test.TestObject, TObjectPtr<UReferenceConverterTestObject>())
114 Записывает в Test.TestObject значение TestOther
115 Вызывает TestEqual("RefCheck", Test.TestObject, TestOther)
116 Вызывает JsonRef->SetStringField(FString(TEXT("refPath")), FString(TEXT("None")))
117 Вызывает TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(JsonRef), Property, &Test.TestObject))
119 Вызывает TestEqual("RefCheck", Test.TestObject, TObjectPtr<UReferenceConverterTestObject>())
122 Записывает в Test.TestObject значение TestOther
123 Вызывает TestEqual("RefCheck", Test.TestObject, TestOther)
124 Вызывает JsonRef->SetStringField(FString(TEXT("refPath")), FString(TEXT("")))
125 Вызывает TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(JsonRef), Property, &Test.TestObject))
127 Вызывает TestEqual("RefCheck", Test.TestObject, TObjectPtr<UReferenceConverterTestObject>())
130 Записывает в Test.TestObject значение TestOther
131 Вызывает TestEqual("RefCheck", Test.TestObject, TestOther)
132 Вызывает JsonRef->SetStringField(FString(TEXT("refPath")), FString(TEXT("null")))
133 Вызывает TestTrue("Output", JsonDataToProperty( MakeShared<FJsonValueObject>(JsonRef), Property, &Test.TestObject))
135 Вызывает TestEqual("RefCheck", Test.TestObject, TObjectPtr<UReferenceConverterTestObject>())
```

<a id="sym-332744"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 139 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0402()
```

Лямбда AST · строки 139–145

```
138 Захват лямбды — [this]
140 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
141 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestOptionalObject"), TEXT(R"({"testObject": {"refPath": ""}})"));
144 Вызывает TestFalse("Should not have error", Result.HasError())
```

<a id="sym-332745"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 148 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0502()
```

Лямбда AST · строки 148–160

```
147 Захват лямбды — [this]
149 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
150 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestObjectParam"), TEXT(R"({"testObject": {"refPath": ""}})"));
155 Если (!TestTrue("Should have error", Result.HasError()))
157   Завершает вызов без значения
159 Вызывает TestTrue("Error message", Result.GetError().Contains(TEXT("None is not valid value for property")))
```

<a id="sym-332746"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 163 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0602()
```

Лямбда AST · строки 163–175

```
162 Захват лямбды — [this]
164 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
165 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestObjectParam"), TEXT(R"({"testObject": {"refPath": "/Invalid/Path/DoesNotExist.DoesNotExist"}})"));
169 Если (!TestTrue("Should have error", Result.HasError()))
171   Завершает вызов без значения
173 Вызывает TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid Object for property")))
```

<a id="sym-332747"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 178 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0702()
```

Лямбда AST · строки 178–191

```
177 Захват лямбды — [this]
179 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
180 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSpecObjectParam"), FString::Printf( TEXT(R"({"testObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName()));
185 Если (!TestTrue("Should have error", Result.HasError()))
187   Завершает вызов без значения
189 Вызывает TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid ReferenceConverterTestObject for property")))
```

<a id="sym-332748"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 194 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0802()
```

Лямбда AST · строки 194–212

```
193 Захват лямбды — [this]
197 Объявляет — UReferenceConverterTestObject* Destroyed = NewObject<UReferenceConverterTestObject>();
198 Объявляет — const FString DestroyedPath = Destroyed->GetPathName();
199 Вызывает Destroyed->MarkAsGarbage()
201 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
202 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSpecObjectParam"), FString::Printf(TEXT(R"({"testObject": {"refPath": "%s"}})"), *DestroyedPath));
206 Если (!TestTrue("Should have error", Result.HasError()))
208   Завершает вызов без значения
210 Вызывает TestTrue("Error identifies the object as destroyed", Result.GetError().Contains(TEXT("has been destroyed and cannot be used for property")))
```

<a id="sym-332749"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 215 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0902()
```

Лямбда AST · строки 215–227

```
214 Захват лямбды — [this]
216 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
217 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestClassParam"), TEXT(R"({"testClass": {"refPath": "/Invalid/Class/Path.Path"}})"));
221 Если (!TestTrue("Should have error", Result.HasError()))
223   Завершает вызов без значения
225 Вызывает TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid Class for property")))
```

<a id="sym-332750"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 230 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0a02()
```

Лямбда AST · строки 230–243

```
229 Захват лямбды — [this]
231 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObj = NewObject<UReferenceConverterTestObject>();
232 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
233 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestClassParam"), FString::Printf(TEXT(R"({"testClass": {"refPath": "%s"}})"), *TestObj->GetPathName()));
237 Если (!TestTrue("Should have error", Result.HasError()))
239   Завершает вызов без значения
241 Вызывает TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid Class for property")))
```

<a id="sym-332751"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 246 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0b02()
```

Лямбда AST · строки 246–264

```
245 Захват лямбды — [this]
249 Объявляет — UReferenceConverterTestObject* Destroyed = NewObject<UReferenceConverterTestObject>();
250 Объявляет — const FString DestroyedPath = Destroyed->GetPathName();
251 Вызывает Destroyed->MarkAsGarbage()
253 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
254 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestClassParam"), FString::Printf(TEXT(R"({"testClass": {"refPath": "%s"}})"), *DestroyedPath));
258 Если (!TestTrue("Should have error", Result.HasError()))
260   Завершает вызов без значения
262 Вызывает TestTrue("Error identifies the object as destroyed", Result.GetError().Contains(TEXT("has been destroyed and cannot be used for property")))
```

<a id="sym-332752"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 267 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0c02()
```

Лямбда AST · строки 267–280

```
266 Захват лямбды — [this]
268 Объявляет — FString WrongClassPath = UObject::StaticClass()->GetPathName();
269 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
270 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSubClassParam"), FString::Printf(TEXT(R"({"testClass": {"refPath": "%s"}})"), *WrongClassPath));
274 Если (!TestTrue("Should have error", Result.HasError()))
276   Завершает вызов без значения
278 Вызывает TestTrue("Error contains validation message", Result.GetError().Contains(TEXT("is not valid ReferenceConverterTestObject for property")))
```

<a id="sym-332753"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 283 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0d02()
```

Лямбда AST · строки 283–296

```
282 Захват лямбды — [this]
284 Объявляет — FString InvalidJson = FString::Printf( TEXT(R"({"testObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName());
288 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
289 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSoftObjectParam"), InvalidJson);
293 Если (!TestTrue("Should have error", Result.HasError()))
293   Завершает вызов без значения
294 Вызывает TestTrue("Error message", Result.GetError().Contains(TEXT("is not valid ReferenceConverterTestObject")))
```

<a id="sym-332754"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 299 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0e02()
```

Лямбда AST · строки 299–311

```
298 Захват лямбды — [this]
300 Объявляет — UReferenceConverterTestObject* TestObj = NewObject<UReferenceConverterTestObject>();
301 Объявляет — FString ValidJson = FString::Printf( TEXT(R"({"testObject": {"refPath": "%s"}})"), *TestObj->GetPathName());
305 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
306 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSoftObjectParam"), ValidJson);
310 Вызывает TestFalse("Should not have error", Result.HasError())
```

<a id="sym-332755"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b0f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 314 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b0f02()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-332755)

<a id="sym-332756"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 349 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1002()
```

Лямбда AST · строки 349–362

```
348 Захват лямбды — [this]
350 Объявляет — UReferenceConverterTestObject* TestObj = NewObject<UReferenceConverterTestObject>();
351 Объявляет — FString InvalidJson = FString::Printf( TEXT(R"({"testClass": {"refPath": "%s"}})"), *TestObj->GetPathName());
355 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
356 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSoftClassParam"), InvalidJson);
359 Если (!TestTrue("Should have error", Result.HasError()))
359   Завершает вызов без значения
360 Вызывает TestTrue("Error message", Result.GetError().Contains(TEXT("is not valid Class for property")))
```

<a id="sym-332757"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 365 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1102()
```

Лямбда AST · строки 365–378

```
364 Захват лямбды — [this]
366 Объявляет — FString InvalidJson = FString::Printf( TEXT(R"({"testClass": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName());
370 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
371 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSoftClassParam"), InvalidJson);
375 Если (!TestTrue("Should have error", Result.HasError()))
375   Завершает вызов без значения
376 Вызывает TestTrue("Error message", Result.GetError().Contains(TEXT("is not valid ReferenceConverterTestObject")))
```

<a id="sym-332758"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 381 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1202()
```

Лямбда AST · строки 381–392

```
380 Захват лямбды — [this]
382 Объявляет — FString ValidJson = FString::Printf( TEXT(R"({"testClass": {"refPath": "%s"}})"), *UReferenceConverterTestObject::StaticClass()->GetPathName());
386 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
387 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSoftClassParam"), ValidJson);
391 Вызывает TestFalse("Should not have error", Result.HasError())
```

<a id="sym-332759"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 395 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1302()
```

Лямбда AST · строки 395–400

```
394 Захват лямбды — [this]
396 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
397 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestObjectPath");
398 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop);
399 Вызывает TestObjectRefSchema(Schema, UObject::StaticClass(), false)
```

<a id="sym-332760"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 403 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1402()
```

Лямбда AST · строки 403–417

```
402 Захват лямбды — [this]
404 Объявляет — FReferenceConverterTest TestIn;
405 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestOther = NewObject<UReferenceConverterTestObject>();
406 Записывает в TestIn.TestObjectPath значение TestOther
408 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
409 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestObjectPath");
411 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestObjectPath);
412 Вызывает TestObjectRefData(OutJson->AsObject(), TestOther->GetPathName())
414 Объявляет — FReferenceConverterTest TestOut;
415 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestObjectPath))
416 Вызывает TestEqual("RefCheck", TestIn.TestObjectPath, TestOut.TestObjectPath)
```

<a id="sym-332761"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 420 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1502()
```

Лямбда AST · строки 420–425

```
419 Захват лямбды — [this]
421 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
422 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestObjectSoft");
423 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop);
424 Вызывает TestObjectRefSchema(Schema, UReferenceConverterTestObject::StaticClass(), false)
```

<a id="sym-332762"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 428 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1602()
```

Лямбда AST · строки 428–442

```
427 Захват лямбды — [this]
429 Объявляет — FReferenceConverterTest TestIn;
430 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestOther = NewObject<UReferenceConverterTestObject>();
431 Записывает в TestIn.TestObjectSoft значение TestOther
433 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
434 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestObjectSoft");
436 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestObjectSoft);
437 Вызывает TestObjectRefData(OutJson->AsObject(), TestOther->GetPathName())
439 Объявляет — FReferenceConverterTest TestOut;
440 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestObjectSoft))
441 Вызывает TestEqual("RefCheck", TestIn.TestObjectSoft, TestOut.TestObjectSoft)
```

<a id="sym-332763"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 445 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1702()
```

Лямбда AST · строки 445–450

```
444 Захват лямбды — [this]
446 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
447 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestObjectWeak");
448 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop);
449 Вызывает TestObjectRefSchema(Schema, UReferenceConverterTestObject::StaticClass(), false)
```

<a id="sym-332764"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 453 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1802()
```

Лямбда AST · строки 453–467

```
452 Захват лямбды — [this]
454 Объявляет — FReferenceConverterTest TestIn;
455 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestOther = NewObject<UReferenceConverterTestObject>();
456 Записывает в TestIn.TestObjectWeak значение TestOther
458 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
459 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestObjectWeak");
461 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestObjectWeak);
462 Вызывает TestObjectRefData(OutJson->AsObject(), TestOther->GetPathName())
464 Объявляет — FReferenceConverterTest TestOut;
465 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestObjectWeak))
466 Вызывает TestEqual("RefCheck", TestIn.TestObjectWeak, TestOut.TestObjectWeak)
```

<a id="sym-332765"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 470 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1902()
```

Лямбда AST · строки 470–475

```
469 Захват лямбды — [this]
471 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
472 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestClass");
473 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop);
474 Вызывает TestObjectRefSchema(Schema, UReferenceConverterTestObject::StaticClass(), true)
```

<a id="sym-332766"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 478 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1a02()
```

Лямбда AST · строки 478–491

```
477 Захват лямбды — [this]
479 Объявляет — FReferenceConverterTest TestIn;
480 Записывает в TestIn.TestClass значение UReferenceConverterTestObject::StaticClass()
482 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
483 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestClass");
485 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestClass);
486 Вызывает TestObjectRefData(OutJson->AsObject(), UReferenceConverterTestObject::StaticClass()->GetPathName())
488 Объявляет — FReferenceConverterTest TestOut;
489 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestClass))
490 Вызывает TestEqual("RefCheck", TestIn.TestClass, TestOut.TestClass)
```

<a id="sym-332767"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 494 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1b02()
```

Лямбда AST · строки 494–499

```
493 Захват лямбды — [this]
495 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
496 Объявляет — FProperty* Prop = Struct->FindPropertyByName("TestClassPath");
497 Объявляет — const TSharedPtr<FJsonObject> Schema = PropertyToJsonSchema(Prop);
498 Вызывает TestObjectRefSchema(Schema, UObject::StaticClass(), true)
```

<a id="sym-332768"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 502 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1c02()
```

Лямбда AST · строки 502–515

```
501 Захват лямбды — [this]
503 Объявляет — FReferenceConverterTest TestIn;
504 Записывает в TestIn.TestClassPath значение UReferenceConverterTestObject::StaticClass()
506 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
507 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestClassPath");
509 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestClassPath);
510 Вызывает TestObjectRefData(OutJson->AsObject(), UReferenceConverterTestObject::StaticClass()->GetPathName())
512 Объявляет — FReferenceConverterTest TestOut;
513 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestClassPath))
514 Вызывает TestEqual("RefCheck", TestIn.TestClassPath, TestOut.TestClassPath)
```

<a id="sym-332769"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 518 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1d02()
```

Лямбда AST · строки 518–527

```
517 Захват лямбды — [this]
519 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestOther = NewObject<UReferenceConverterTestObject>();
520 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
521 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestObject");
523 Объявляет — FReferenceConverterTest TestOut;
524 Объявляет — TSharedPtr<FJsonValue> OutJson = MakeShared<TJsonValueString<TCHAR>>(TestOther->GetPathName());
525 Вызывает TestTrue("Output", JsonDataToProperty(OutJson, Property, &TestOut.TestObject))
526 Вызывает TestEqual("RefCheck", TestOut.TestObject, TestOther)
```

<a id="sym-332770"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 530 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1e02()
```

Лямбда AST · строки 530–556

```
529 Захват лямбды — [this]
537 Объявляет — UObject* Outer = NewObject<UReferenceConverterTestObject>( GetTransientPackage(), TEXT("BracketNameTestOuter"));
540 Объявляет — UReferenceConverterTestObject* BracketObj = NewObject<UReferenceConverterTestObject>( Outer, FName("[Overlay] Test Content"));
543 Объявляет — FReferenceConverterTest TestIn;
544 Записывает в TestIn.TestObject значение BracketObj
546 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
547 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestObject");
549 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestObject);
550 Вызывает TestObjectRefData(OutJson->AsObject(), BracketObj->GetPathName())
552 Объявляет — FReferenceConverterTest TestOut;
553 Вызывает TestTrue("Bracket name round-trips through JSON", JsonDataToProperty(OutJson, Property, &TestOut.TestObject))
555 Вызывает TestEqual("Resolved to same object", TestIn.TestObject, TestOut.TestObject)
```

<a id="sym-332771"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b1f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 559 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b1f02()
```

Лямбда AST · строки 559–574

```
558 Захват лямбды — [this]
560 Объявляет — UObject* Outer = NewObject<UReferenceConverterTestObject>( GetTransientPackage(), TEXT("BracketNameTestOuter2"));
563 Объявляет — UReferenceConverterTestObject* BracketObj = NewObject<UReferenceConverterTestObject>( Outer, FName("[TestClass] My Content"));
566 Объявляет — TObjectPtr<UReferenceConverterTestObject> TestObject = NewObject<UReferenceConverterTestObject>();
567 Объявляет — UE::ToolsetRegistry::FJsonValueOrError Result = UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestObjectParam"), FString::Printf(TEXT(R"({"testObject": {"refPath": "%s"}})"), *BracketObj->GetPathName()));
573 Вызывает TestFalse("Bracket-named refPath should resolve without error", Result.HasError())
```

<a id="sym-332772"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 577 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2002()
```

Лямбда AST · строки 577–598

```
576 Захват лямбды — [this]
579 Объявляет — UObject* Outer = NewObject<UReferenceConverterTestObject>( GetTransientPackage(), TEXT("SpaceNameTestOuter"));
582 Объявляет — UReferenceConverterTestObject* SpaceObj = NewObject<UReferenceConverterTestObject>( Outer, FName("Camera Mode Content"));
585 Объявляет — FReferenceConverterTest TestIn;
586 Записывает в TestIn.TestObject значение SpaceObj
588 Объявляет — UStruct* Struct = FReferenceConverterTest::StaticStruct();
589 Объявляет — FProperty* Property = Struct->FindPropertyByName("TestObject");
591 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, &TestIn.TestObject);
592 Вызывает TestObjectRefData(OutJson->AsObject(), SpaceObj->GetPathName())
594 Объявляет — FReferenceConverterTest TestOut;
595 Вызывает TestTrue("Space name round-trips through JSON", JsonDataToProperty(OutJson, Property, &TestOut.TestObject))
597 Вызывает TestEqual("Resolved to same object", TestIn.TestObject, TestOut.TestObject)
```

<a id="sym-332773"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 601 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2102()
```

Лямбда AST · строки 601–614

```
600 Захват лямбды — [this]
602 Объявляет — TObjectPtr<UReferenceConverterTestObject> Outer = NewObject<UReferenceConverterTestObject>();
603 Объявляет — FProperty* Property = UReferenceConverterTestObject::StaticClass()->FindPropertyByName(TEXT("TestInstancedObject"));
604 Объявляет — void* PropPtr = Property->ContainerPtrToValuePtr<void>(Outer.Get());
606 Объявляет — TSharedPtr<FJsonObject> JsonRef = MakeShared<FJsonObject>();
607 Вызывает JsonRef->SetStringField(TEXT("refPath"), UReferenceConverterTestObject::StaticClass()->GetPathName())
608 Вызывает TestTrue("Import", JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get()))
610 Объявляет — UObject* Created = CastField<FObjectProperty>(Property)->GetObjectPropertyValue(PropPtr);
611 Если (!TestNotNull("Instance created", Created))
611   Завершает вызов без значения
612 Вызывает TestTrue("Correct class", Created->IsA(UReferenceConverterTestObject::StaticClass()))
613 Вызывает TestTrue("Outer is correct", Created->GetOuter() == Outer.Get())
```

<a id="sym-332774"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 617 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2202()
```

Лямбда AST · строки 617–630

```
616 Захват лямбды — [this]
618 Объявляет — TObjectPtr<UReferenceConverterTestObject> Outer = NewObject<UReferenceConverterTestObject>();
619 Объявляет — FProperty* Property = UReferenceConverterTestObject::StaticClass()->FindPropertyByName(TEXT("TestInstancedObject"));
620 Объявляет — void* PropPtr = Property->ContainerPtrToValuePtr<void>(Outer.Get());
622 Объявляет — TSharedPtr<FJsonObject> JsonRef = MakeShared<FJsonObject>();
623 Вызывает JsonRef->SetStringField(TEXT("refPath"), UReferenceConverterTestObject::StaticClass()->GetPathName())
625 Вызывает TestTrue("First import", JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get()))
626 Объявляет — UObject* First = CastField<FObjectProperty>(Property)->GetObjectPropertyValue(PropPtr);
627 Вызывает TestTrue("Second import", JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get()))
628 Объявляет — UObject* Second = CastField<FObjectProperty>(Property)->GetObjectPropertyValue(PropPtr);
629 Вызывает TestEqual("Same instance reused", First, Second)
```

<a id="sym-332775"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 633 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2302()
```

Лямбда AST · строки 633–653

```
632 Захват лямбды — [this]
634 Объявляет — TObjectPtr<UReferenceConverterTestObject> Outer = NewObject<UReferenceConverterTestObject>();
635 Объявляет — FProperty* Property = UReferenceConverterTestObject::StaticClass()->FindPropertyByName(TEXT("TestInstancedObject"));
636 Объявляет — void* PropPtr = Property->ContainerPtrToValuePtr<void>(Outer.Get());
638 Объявляет — TSharedPtr<FJsonObject> JsonRef = MakeShared<FJsonObject>();
639 Вызывает JsonRef->SetStringField(TEXT("refPath"), TEXT("/Invalid/Path/DoesNotExist"))
642 Объявляет — UE::ToolsetRegistry::FToolCallExceptionHandler Handler;
643 Объявляет — bool ImportResult = true;
644 Вызывает Handler.CaptureErrorsIn([&]() { ImportResult = JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get()); })
648 Вызывает TestFalse("Import reports failure", ImportResult)
649 Вызывает TestNull("No instance created", CastField<FObjectProperty>(Property)->GetObjectPropertyValue(PropPtr))
650 Вызывает TestTrue("Raises a validation error", Handler.GetException().Contains(TEXT("is not a valid object path")) || Handler.GetException().Contains(TEXT("is not a valid subclass of")))
```

<a id="sym-332776"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2302::__anon972dc79b2402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 645 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2302::__anon972dc79b2402()
```

Лямбда AST · строки 645–647

```
644 Захват лямбды — [&]
646 Записывает в ImportResult значение JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get())
```

<a id="sym-332777"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 656 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2502()
```

Лямбда AST · строки 656–674

```
655 Захват лямбды — [this]
657 Объявляет — TObjectPtr<UReferenceConverterTestObject> Outer = NewObject<UReferenceConverterTestObject>();
658 Объявляет — FProperty* Property = UReferenceConverterTestObject::StaticClass()->FindPropertyByName(TEXT("TestInstancedObject"));
659 Объявляет — void* PropPtr = Property->ContainerPtrToValuePtr<void>(Outer.Get());
662 Объявляет — TSharedPtr<FJsonObject> JsonRef = MakeShared<FJsonObject>();
663 Вызывает JsonRef->SetStringField(TEXT("refPath"), UObject::StaticClass()->GetPathName())
664 Объявляет — UE::ToolsetRegistry::FToolCallExceptionHandler Handler;
665 Объявляет — bool ImportResult = true;
666 Вызывает Handler.CaptureErrorsIn([&]() { ImportResult = JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get()); })
670 Вызывает TestFalse("Import reports failure", ImportResult)
671 Вызывает TestNull("No instance created", CastField<FObjectProperty>(Property)->GetObjectPropertyValue(PropPtr))
672 Вызывает TestTrue("Raises subclass validation error", Handler.GetException().Contains(TEXT("is not a valid subclass of")))
```

<a id="sym-332778"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2502::__anon972dc79b2602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 667 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2502::__anon972dc79b2602()
```

Лямбда AST · строки 667–669

```
666 Захват лямбды — [&]
668 Записывает в ImportResult значение JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get())
```

<a id="sym-332779"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 677 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2702()
```

Лямбда AST · строки 677–697

```
676 Захват лямбды — [this]
678 Объявляет — TObjectPtr<UReferenceConverterTestObject> Outer = NewObject<UReferenceConverterTestObject>();
680 Объявляет — TObjectPtr<UReferenceConverterTestObject> Foreign = NewObject<UReferenceConverterTestObject>();
682 Объявляет — FProperty* Property = UReferenceConverterTestObject::StaticClass()->FindPropertyByName(TEXT("TestInstancedObject"));
683 Объявляет — void* PropPtr = Property->ContainerPtrToValuePtr<void>(Outer.Get());
685 Объявляет — TSharedPtr<FJsonObject> JsonRef = MakeShared<FJsonObject>();
686 Вызывает JsonRef->SetStringField(TEXT("refPath"), Foreign->GetPathName())
687 Объявляет — UE::ToolsetRegistry::FToolCallExceptionHandler Handler;
688 Объявляет — bool ImportResult = true;
689 Вызывает Handler.CaptureErrorsIn([&]() { ImportResult = JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get()); })
693 Вызывает TestFalse("Import reports failure", ImportResult)
694 Вызывает TestNull("Foreign object not assigned", CastField<FObjectProperty>(Property)->GetObjectPropertyValue(PropPtr))
695 Вызывает TestTrue("Raises subobject validation error", Handler.GetException().Contains(TEXT("is not a subobject of the property owner")))
```

<a id="sym-332780"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2702::__anon972dc79b2802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 690 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2702::__anon972dc79b2802()
```

Лямбда AST · строки 690–692

```
689 Захват лямбды — [&]
691 Записывает в ImportResult значение JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get())
```

<a id="sym-332781"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 700 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2902()
```

Лямбда AST · строки 700–721

```
699 Захват лямбды — [this]
701 Объявляет — TObjectPtr<UReferenceConverterTestObject> Outer = NewObject<UReferenceConverterTestObject>();
702 Объявляет — UReferenceConverterTestObject* Destroyed = NewObject<UReferenceConverterTestObject>(Outer.Get());
703 Объявляет — const FString DestroyedPath = Destroyed->GetPathName();
704 Вызывает Destroyed->MarkAsGarbage()
706 Объявляет — FProperty* Property = UReferenceConverterTestObject::StaticClass()->FindPropertyByName(TEXT("TestInstancedObject"));
707 Объявляет — void* PropPtr = Property->ContainerPtrToValuePtr<void>(Outer.Get());
709 Объявляет — TSharedPtr<FJsonObject> JsonRef = MakeShared<FJsonObject>();
710 Вызывает JsonRef->SetStringField(TEXT("refPath"), DestroyedPath)
711 Объявляет — UE::ToolsetRegistry::FToolCallExceptionHandler Handler;
712 Объявляет — bool bImportResult = true;
713 Вызывает Handler.CaptureErrorsIn([&bImportResult, JsonRef, Property, PropPtr, Outer]() { bImportResult = JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get()); })
717 Вызывает TestFalse("Import reports failure", bImportResult)
718 Вызывает TestNull("Destroyed object not assigned", CastField<FObjectProperty>(Property)->GetObjectPropertyValue(PropPtr))
719 Вызывает TestTrue("Raises destroyed-object error", Handler.GetException().Contains(TEXT("has been destroyed and cannot be used for property")))
```

<a id="sym-332782"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2902::__anon972dc79b2a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 714 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2902::__anon972dc79b2a02()
```

Лямбда AST · строки 714–716

```
713 Захват лямбды — [&bImportResult, JsonRef, Property, PropPtr, Outer]
715 Записывает в bImportResult значение JsonDataToProperty(MakeShared<FJsonValueObject>(JsonRef), Property, PropPtr, Outer.Get())
```

<a id="sym-332783"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 724 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2b02()
```

Лямбда AST · строки 724–738

```
723 Захват лямбды — [this]
725 Объявляет — TObjectPtr<UReferenceConverterTestObject> Outer = NewObject<UReferenceConverterTestObject>();
726 Объявляет — TObjectPtr<UReferenceConverterTestObject> Sub = NewObject<UReferenceConverterTestObject>(Outer.Get());
727 Записывает в Outer->TestInstancedObject значение Sub
729 Объявляет — FProperty* Property = UReferenceConverterTestObject::StaticClass()->FindPropertyByName(TEXT("TestInstancedObject"));
730 Объявляет — void* PropPtr = Property->ContainerPtrToValuePtr<void>(Outer.Get());
732 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, PropPtr);
734 Записывает в Outer->TestInstancedObject значение nullptr
735 Вызывает TestTrue("Import", JsonDataToProperty(OutJson, Property, PropPtr, Outer.Get()))
737 Вызывает TestEqual("Same object", Outer->TestInstancedObject.Get(), Sub.Get())
```

<a id="sym-332784"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 741 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2c02()
```

Лямбда AST · строки 741–756

```
740 Захват лямбды — [this]
742 Объявляет — TObjectPtr<UReferenceConverterTestObject> Outer = NewObject<UReferenceConverterTestObject>();
743 Объявляет — TObjectPtr<UReferenceConverterTestObject> Sub = NewObject<UReferenceConverterTestObject>(Outer.Get());
744 Вызывает Outer->TestInstancedArray.Add(Sub)
746 Объявляет — FProperty* Property = UReferenceConverterTestObject::StaticClass()->FindPropertyByName(TEXT("TestInstancedArray"));
747 Объявляет — void* PropPtr = Property->ContainerPtrToValuePtr<void>(Outer.Get());
749 Объявляет — TSharedPtr<FJsonValue> OutJson = PropertyToJsonData(Property, PropPtr);
751 Вызывает Outer->TestInstancedArray.Empty()
752 Вызывает TestTrue("Import", JsonDataToProperty(OutJson, Property, PropPtr, Outer.Get()))
754 Если (!TestEqual("Array size", Outer->TestInstancedArray.Num(), 1))
754   Завершает вызов без значения
755 Вызывает TestEqual("Same object", Outer->TestInstancedArray[0].Get(), Sub.Get())
```

<a id="sym-332785"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 759 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2d02()
```

Лямбда AST · строки 759–775

```
758 Захват лямбды — [this]
760 Объявляет — TObjectPtr<UReferenceConverterTestObject> Outer = NewObject<UReferenceConverterTestObject>();
761 Объявляет — FProperty* Property = UReferenceConverterTestObject::StaticClass()->FindPropertyByName(TEXT("TestInstancedArray"));
762 Объявляет — void* PropPtr = Property->ContainerPtrToValuePtr<void>(Outer.Get());
764 Объявляет — TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>();
765 Вызывает ElemJson->SetStringField(TEXT("refPath"), UReferenceConverterTestObject::StaticClass()->GetPathName())
766 Объявляет — TArray<TSharedPtr<FJsonValue>> ArrayValues;
767 Вызывает ArrayValues.Add(MakeShared<FJsonValueObject>(ElemJson))
768 Вызывает TestTrue("Import", JsonDataToProperty(MakeShared<FJsonValueArray>(ArrayValues), Property, PropPtr, Outer.Get()))
770 Если (!TestEqual("Array size", Outer->TestInstancedArray.Num(), 1))
770   Завершает вызов без значения
771 Объявляет — UReferenceConverterTestObject* Created = Outer->TestInstancedArray[0].Get();
772 Если (!TestNotNull("Element created", Created))
772   Завершает вызов без значения
773 Вызывает TestTrue("Correct class", Created->IsA(UReferenceConverterTestObject::StaticClass()))
774 Вызывает TestEqual("Correct outer", Created->GetOuter(), static_cast<UObject*>(Outer.Get()))
```

<a id="sym-332786"></a>

## FToolsetReferenceConverterSpec::Define::__anon972dc79b2e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.cpp, строка 778 · function

```
FToolsetReferenceConverterSpec::Define::__anon972dc79b2e02()
```

Лямбда AST · строки 778–806

```
777 Захват лямбды — [this]
779 Объявляет — UFunction* FunctionPtr = UReferenceConverterTestObject::StaticClass()->FindFunctionByName("TestDefault");
780 Объявляет — const TSharedPtr<FJsonObject> Schema = StructToJsonSchema(FunctionPtr);
781 Если (!TestTrue("Schema", Schema.IsValid()))
781   Завершает вызов без значения
783 Объявляет — const TSharedPtr<FJsonObject>* InputSchema = nullptr;
784 Если (!(TestTrue("Input", Schema->TryGetObjectField(TEXT("inputSchema"), InputSchema)) && InputSchema))
787   Завершает вызов без значения
790 Вызывает TestFalse("NoRequired", InputSchema->Get()->HasField(TEXT("required")))
792 Объявляет — const TSharedPtr<FJsonObject>* Properties = nullptr;
793 Если (!(TestTrue("Properties", InputSchema->Get()->TryGetObjectField(TEXT("properties"), Properties)) && Properties))
796   Завершает вызов без значения
799 Объявляет — const TSharedPtr<FJsonObject>* TestObject = nullptr;
800 Если (!(TestTrue("testObject", Properties->Get()->TryGetObjectField(TEXT("testObject"), TestObject)) && TestObject))
803   Завершает вызов без значения
805 Вызывает TestTrue("Default", TestObject->Get()->GetField(TEXT("default"), EJson::Null)->IsNull())
```

<a id="sym-332787"></a>

## UReferenceConverterTestObject::TestOptionalObject

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.h, строка 23 · function

```
void UReferenceConverterTestObject::TestOptionalObject(UObject * TestObject=nullptr)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-332788"></a>

## UReferenceConverterTestObject::TestObjectParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.h, строка 26 · function

```
void UReferenceConverterTestObject::TestObjectParam(UObject * TestObject)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-332789"></a>

## UReferenceConverterTestObject::TestSpecObjectParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.h, строка 29 · function

```
void UReferenceConverterTestObject::TestSpecObjectParam(UReferenceConverterTestObject * TestObject)
```

AST · строки 29–29

```
29 Пустое тело функции.
```

<a id="sym-332790"></a>

## UReferenceConverterTestObject::TestClassParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.h, строка 32 · function

```
void UReferenceConverterTestObject::TestClassParam(UClass * TestClass)
```

AST · строки 32–32

```
32 Пустое тело функции.
```

<a id="sym-332791"></a>

## UReferenceConverterTestObject::TestSubClassParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.h, строка 35 · function

```
void UReferenceConverterTestObject::TestSubClassParam(TSubclassOf<UReferenceConverterTestObject> TestClass)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-332792"></a>

## UReferenceConverterTestObject::TestSoftObjectParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.h, строка 38 · function

```
void UReferenceConverterTestObject::TestSoftObjectParam(TSoftObjectPtr<UReferenceConverterTestObject> TestObject)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-332793"></a>

## UReferenceConverterTestObject::TestSoftClassParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.h, строка 41 · function

```
void UReferenceConverterTestObject::TestSoftClassParam(TSoftClassPtr<UReferenceConverterTestObject> TestClass)
```

AST · строки 41–41

```
41 Пустое тело функции.
```

<a id="sym-332794"></a>

## UReferenceConverterTestObject::TestSoftClassPathParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.h, строка 44 · function

```
void UReferenceConverterTestObject::TestSoftClassPathParam(FSoftClassPath TestClassPath)
```

AST · строки 44–44

```
44 Пустое тело функции.
```

<a id="sym-332795"></a>

## UReferenceConverterTestObject::TestDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ReferenceConverterTest.h, строка 47 · function

```
void UReferenceConverterTestObject::TestDefault(UObject * TestObject=nullptr)
```

AST · строки 47–47

```
47 Пустое тело функции.
```

<a id="sym-332796"></a>

## TestEqualsGameThreadId

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/RunOnMainThreadTest.cpp, строка 23 · function

```
BEGIN_DEFINE_SPEC (FRunOnMainThreadTest,"AI.ToolsetRegistry.RunOnMainThread",ToolsetRegistryTest::Flags)void TestEqualsGameThreadId(TOptional<uint32> & MaybeThreadId)
```

AST · строки 23–27

```
25 Если (!TestTrue(TEXT("Thread ID is set"), MaybeThreadId.IsSet()))
25   Завершает вызов без значения
26 Вызывает TestEqual(TEXT("Thread ID is game thread"), *MaybeThreadId, GameThreadId)
```

<a id="sym-332797"></a>

## TestFutureHasExpectedResult

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/RunOnMainThreadTest.cpp, строка 30 · function

```
void TestFutureHasExpectedResult(TFuture<TUniquePtr<uint32>> & Future)
```

AST · строки 30–34

```
32 Если (!TestTrue(TEXT("Future is valid"), Future.IsValid()))
32   Завершает вызов без значения
33 Вызывает TestIsExpectedResult(Future.Consume())
```

<a id="sym-332798"></a>

## TestIsExpectedResult

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/RunOnMainThreadTest.cpp, строка 37 · function

```
void TestIsExpectedResult(TUniquePtr<uint32> && Result)
```

AST · строки 37–43

```
39 Если (!TestTrue(TEXT("Result is set"), Result.IsValid()))
39   Завершает вызов без значения
40 Вызывает TestEqual( TEXT("Future value matches"), *Result, *FRunOnMainThreadTest::CreateExpectedResult())
```

<a id="sym-332799"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 18 · function

```
FSandboxLibrarySpec,"AI.ToolsetRegistry.Sandbox.Library",ToolsetRegistryTest::Flags END_DEFINE_SPEC(FSandboxLibrarySpec)
```

Границы Ctags · строки 18–98

```
24 Вызывает Describe(TEXT("When no sandbox is active"), [this] { It(TEXT("IsActive should return false"), [this] { if (FGlobalSandbox::IsActive()) return; // skip if a sandbox is unexpectedly active TestFalse(TEXT("No active sandbox"), FGlobalSandbox::IsActive()); }); It(TEXT("GetActiveName should return empty"), [this] { if (FGlobalSandbox::IsActive()) return; TestTrue(TEXT("Name is empty"), FGlobalSandbox::GetActiveName().IsEmpty()); }); It(TEXT("GetChanges should return empty array"), [this] { if (FGlobalSandbox::IsActive()) return; TestEqual(TEXT("No changes"), FGlobalSandbox::GetChanges().Num(), 0); }); It(TEXT("Leave should return true (no-op)"), [this] { if (FGlobalSandbox::IsActive()) return; TestTrue(TEXT("Leave succeeds as no-op"), FGlobalSandbox::Leave()); }); })
51 Вызывает Describe(TEXT("Sandbox lifecycle"), [this] { const FString TestSandboxName = TEXT("ToolsetRegistryTest_SandboxLibrary"); BeforeEach([this, TestSandboxName] { // Ensure no sandbox is active before each test. FGlobalSandbox::Leave(); }); AfterEach([this, TestSandboxName] { // Always clean up: discard any sandbox changes, then leave. if (FGlobalSandbox::IsActive()) { FGlobalSandbox::Discard(); } FGlobalSandbox::Leave(); }); It(TEXT("Enter creates a new sandbox and IsActive returns true"), [this, TestSandboxName] { TestTrue(TEXT("Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestTrue(TEXT("Sandbox is now active"), FGlobalSandbox::IsActive()); TestEqual(TEXT("Active sandbox has expected name"), FGlobalSandbox::GetActiveName(), TestSandboxName); }); It(TEXT("Enter with the same name is a no-op when already active"), [this, TestSandboxName] { TestTrue(TEXT("First Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestTrue(TEXT("Second Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestTrue(TEXT("Sandbox still active"), FGlobalSandbox::IsActive()); }); It(TEXT("Leave deactivates the sandbox"), [this, TestSandboxName] { TestTrue(TEXT("Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestTrue(TEXT("Leave succeeded"), FGlobalSandbox::Leave()); TestFalse(TEXT("Sandbox no longer active"), FGlobalSandbox::IsActive()); }); It(TEXT("GetChanges returns empty array for a fresh sandbox"), [this, TestSandboxName] { TestTrue(TEXT("Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestEqual(TEXT("No changes in fresh sandbox"), FGlobalSandbox::GetChanges().Num(), 0); }); })
```

<a id="sym-332800"></a>

## END_DEFINE_SPEC::__anon2d269c580102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 25 · function

```
END_DEFINE_SPEC::__anon2d269c580102
```

Лямбда AST · строки 25–49

```
24 Захват лямбды — [this]
26 Вызывает It(TEXT("IsActive should return false"), [this] { if (FGlobalSandbox::IsActive()) return; // skip if a sandbox is unexpectedly active TestFalse(TEXT("No active sandbox"), FGlobalSandbox::IsActive()); })
32 Вызывает It(TEXT("GetActiveName should return empty"), [this] { if (FGlobalSandbox::IsActive()) return; TestTrue(TEXT("Name is empty"), FGlobalSandbox::GetActiveName().IsEmpty()); })
38 Вызывает It(TEXT("GetChanges should return empty array"), [this] { if (FGlobalSandbox::IsActive()) return; TestEqual(TEXT("No changes"), FGlobalSandbox::GetChanges().Num(), 0); })
44 Вызывает It(TEXT("Leave should return true (no-op)"), [this] { if (FGlobalSandbox::IsActive()) return; TestTrue(TEXT("Leave succeeds as no-op"), FGlobalSandbox::Leave()); })
```

<a id="sym-332801"></a>

## END_DEFINE_SPEC::__anon2d269c580102::__anon2d269c580202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 27 · function

```
END_DEFINE_SPEC::__anon2d269c580102::__anon2d269c580202
```

Лямбда AST · строки 27–30

```
26 Захват лямбды — [this]
28 Если (FGlobalSandbox::IsActive())
28   Завершает вызов без значения
29 Вызывает TestFalse(TEXT("No active sandbox"), FGlobalSandbox::IsActive())
```

<a id="sym-332802"></a>

## END_DEFINE_SPEC::__anon2d269c580102::__anon2d269c580302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 33 · function

```
END_DEFINE_SPEC::__anon2d269c580102::__anon2d269c580302
```

Лямбда AST · строки 33–36

```
32 Захват лямбды — [this]
34 Если (FGlobalSandbox::IsActive())
34   Завершает вызов без значения
35 Вызывает TestTrue(TEXT("Name is empty"), FGlobalSandbox::GetActiveName().IsEmpty())
```

<a id="sym-332803"></a>

## END_DEFINE_SPEC::__anon2d269c580102::__anon2d269c580402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 39 · function

```
END_DEFINE_SPEC::__anon2d269c580102::__anon2d269c580402
```

Лямбда AST · строки 39–42

```
38 Захват лямбды — [this]
40 Если (FGlobalSandbox::IsActive())
40   Завершает вызов без значения
41 Вызывает TestEqual(TEXT("No changes"), FGlobalSandbox::GetChanges().Num(), 0)
```

<a id="sym-332804"></a>

## END_DEFINE_SPEC::__anon2d269c580102::__anon2d269c580502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 45 · function

```
END_DEFINE_SPEC::__anon2d269c580102::__anon2d269c580502
```

Лямбда AST · строки 45–48

```
44 Захват лямбды — [this]
46 Если (FGlobalSandbox::IsActive())
46   Завершает вызов без значения
47 Вызывает TestTrue(TEXT("Leave succeeds as no-op"), FGlobalSandbox::Leave())
```

<a id="sym-332805"></a>

## END_DEFINE_SPEC::__anon2d269c580602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 52 · function

```
END_DEFINE_SPEC::__anon2d269c580602
```

Лямбда AST · строки 52–97

```
51 Захват лямбды — [this]
53 Объявляет — const FString TestSandboxName = TEXT("ToolsetRegistryTest_SandboxLibrary");
55 Вызывает BeforeEach([this, TestSandboxName] { // Ensure no sandbox is active before each test. FGlobalSandbox::Leave(); })
61 Вызывает AfterEach([this, TestSandboxName] { // Always clean up: discard any sandbox changes, then leave. if (FGlobalSandbox::IsActive()) { FGlobalSandbox::Discard(); } FGlobalSandbox::Leave(); })
71 Вызывает It(TEXT("Enter creates a new sandbox and IsActive returns true"), [this, TestSandboxName] { TestTrue(TEXT("Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestTrue(TEXT("Sandbox is now active"), FGlobalSandbox::IsActive()); TestEqual(TEXT("Active sandbox has expected name"), FGlobalSandbox::GetActiveName(), TestSandboxName); })
78 Вызывает It(TEXT("Enter with the same name is a no-op when already active"), [this, TestSandboxName] { TestTrue(TEXT("First Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestTrue(TEXT("Second Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestTrue(TEXT("Sandbox still active"), FGlobalSandbox::IsActive()); })
85 Вызывает It(TEXT("Leave deactivates the sandbox"), [this, TestSandboxName] { TestTrue(TEXT("Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestTrue(TEXT("Leave succeeded"), FGlobalSandbox::Leave()); TestFalse(TEXT("Sandbox no longer active"), FGlobalSandbox::IsActive()); })
92 Вызывает It(TEXT("GetChanges returns empty array for a fresh sandbox"), [this, TestSandboxName] { TestTrue(TEXT("Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT(""))); TestEqual(TEXT("No changes in fresh sandbox"), FGlobalSandbox::GetChanges().Num(), 0); })
```

<a id="sym-332806"></a>

## END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 56 · function

```
END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580702
```

Лямбда AST · строки 56–59

```
55 Захват лямбды — [this, TestSandboxName]
58 Вызывает FGlobalSandbox::Leave()
```

<a id="sym-332807"></a>

## END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 62 · function

```
END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580802
```

Лямбда AST · строки 62–69

```
61 Захват лямбды — [this, TestSandboxName]
64 Если (FGlobalSandbox::IsActive())
66   Вызывает FGlobalSandbox::Discard()
68 Вызывает FGlobalSandbox::Leave()
```

<a id="sym-332808"></a>

## END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 72 · function

```
END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580902
```

Лямбда AST · строки 72–76

```
71 Захват лямбды — [this, TestSandboxName]
73 Вызывает TestTrue(TEXT("Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT("")))
74 Вызывает TestTrue(TEXT("Sandbox is now active"), FGlobalSandbox::IsActive())
75 Вызывает TestEqual(TEXT("Active sandbox has expected name"), FGlobalSandbox::GetActiveName(), TestSandboxName)
```

<a id="sym-332809"></a>

## END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 79 · function

```
END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580a02
```

Лямбда AST · строки 79–83

```
78 Захват лямбды — [this, TestSandboxName]
80 Вызывает TestTrue(TEXT("First Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT("")))
81 Вызывает TestTrue(TEXT("Second Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT("")))
82 Вызывает TestTrue(TEXT("Sandbox still active"), FGlobalSandbox::IsActive())
```

<a id="sym-332810"></a>

## END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 86 · function

```
END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580b02
```

Лямбда AST · строки 86–90

```
85 Захват лямбды — [this, TestSandboxName]
87 Вызывает TestTrue(TEXT("Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT("")))
88 Вызывает TestTrue(TEXT("Leave succeeded"), FGlobalSandbox::Leave())
89 Вызывает TestFalse(TEXT("Sandbox no longer active"), FGlobalSandbox::IsActive())
```

<a id="sym-332811"></a>

## END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/SandboxLibraryTest.cpp, строка 93 · function

```
END_DEFINE_SPEC::__anon2d269c580602::__anon2d269c580c02
```

Лямбда AST · строки 93–96

```
92 Захват лямбды — [this, TestSandboxName]
94 Вызывает TestTrue(TEXT("Enter succeeded"), FGlobalSandbox::Enter(TestSandboxName, TEXT("")))
95 Вызывает TestEqual(TEXT("No changes in fresh sandbox"), FGlobalSandbox::GetChanges().Num(), 0)
```

<a id="sym-332812"></a>

## __anon6dc9a38e0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultImageTest.cpp, строка 15 · function

```
FToolsetImage __anon6dc9a38e0102()
```

Лямбда AST · строки 15–20

```
14 Захват лямбды — []
16 Объявляет — FToolsetImage Image;
17 Записывает в Image.MimeType значение TEXT("image/png")
18 Записывает в Image.Data значение TEXT("abc123")
19 Возвращает Image
```

<a id="sym-332813"></a>

## __anon6dc9a38e0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultImageTest.cpp, строка 22 · function

```
TSharedPtr<FJsonValue> __anon6dc9a38e0202(const FToolsetImage& ExpectedValue)
```

Лямбда AST · строки 22–27

```
21 Захват лямбды — []
23 Объявляет — TSharedRef<FJsonObject> JsonObject = MakeShared<FJsonObject>();
24 Вызывает JsonObject->SetStringField(TEXT("mimeType"), ExpectedValue.MimeType)
25 Вызывает JsonObject->SetStringField(TEXT("data"), ExpectedValue.Data)
26 Возвращает MakeShared<FJsonValueObject>(JsonObject)
```

<a id="sym-332814"></a>

## __anond40981820102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultStringTest.cpp, строка 10 · function

```
FString __anond40981820102()
```

Лямбда AST · строки 10–10

```
10 Захват лямбды — []
10 Возвращает TEXT("Done")
```

<a id="sym-332815"></a>

## __anond40981820202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultStringTest.cpp, строка 11 · function

```
TSharedPtr<FJsonValue> __anond40981820202(const FString& ExpectedValue)
```

Лямбда AST · строки 11–13

```
11 Захват лямбды — []
12 Возвращает MakeShared<FJsonValueString>(ExpectedValue)
```

<a id="sym-332816"></a>

## FToolCallAsyncResultCompletionValidator::FToolCallAsyncResultCompletionValidator

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 39 · function

```
FToolCallAsyncResultCompletionValidator::FToolCallAsyncResultCompletionValidator(FAutomationTestBase & TestCaseIn,TObjectPtr<UToolCallAsyncResult> ResultIn,EResultHandlerMode ResultHandlerMode=EResultHandlerMode::Enabled)
```

AST · строки 39–47

```
42 Инициализирует — : TestCase(TestCaseIn), Result(ResultIn)
46 Если (ResultHandlerMode == EResultHandlerMode::Enabled)
46   Вызывает EnsureResultHandler()
```

<a id="sym-332817"></a>

## FToolCallAsyncResultCompletionValidator::~FToolCallAsyncResultCompletionValidator

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 49 · function

```
FToolCallAsyncResultCompletionValidator::~FToolCallAsyncResultCompletionValidator()
```

AST · строки 49–52

```
51 Если (!bValidated)
51   Вызывает Validate()
```

<a id="sym-332818"></a>

## FToolCallAsyncResultCompletionValidator::FToolCallAsyncResultCompletionValidator

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 55 · prototype

```
FToolCallAsyncResultCompletionValidator::FToolCallAsyncResultCompletionValidator(const FToolCallAsyncResultCompletionValidator &)
```

Явное объявление · строки 55–55

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-332819"></a>

## FToolCallAsyncResultCompletionValidator::operator =

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 57 · prototype

```
FToolCallAsyncResultCompletionValidator & FToolCallAsyncResultCompletionValidator::operator =(const FToolCallAsyncResultCompletionValidator &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-332820"></a>

## FToolCallAsyncResultCompletionValidator::Validate

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 61 · function

```
void FToolCallAsyncResultCompletionValidator::Validate()
```

AST · строки 61–82

```
63 Вызывает check(Result)
64 Если (bShouldComplete)
67   Вызывает TestCase.TestTrue(TEXT("Result is complete"), Result->bIsComplete)
68   Если (ExpectedError.IsEmpty())
70     Вызывает EnsureResultCompletedWithValue(GetExpectedJsonValueString())
72   Иначе
74     Вызывает EnsureResultCompletedWithError(ExpectedError, ExpectedError)
77 Иначе
79   Вызывает EnsureResultIsNotComplete()
81 Записывает в bValidated значение true
```

<a id="sym-332821"></a>

## FToolCallAsyncResultCompletionValidator::ExpectShouldComplete

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 84 · function

```
FToolCallAsyncResultCompletionValidator & FToolCallAsyncResultCompletionValidator::ExpectShouldComplete(bool bShouldCompleteIn)
```

Границы Ctags · строки 84–89

```
87 Записывает в bShouldComplete значение bShouldCompleteIn
88 Возвращает *this
```

<a id="sym-332822"></a>

## FToolCallAsyncResultCompletionValidator::ExpectError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 91 · function

```
FToolCallAsyncResultCompletionValidator & FToolCallAsyncResultCompletionValidator::ExpectError(const FString & Error)
```

Границы Ctags · строки 91–96

```
94 Записывает в ExpectedError значение Error
95 Возвращает *this
```

<a id="sym-332823"></a>

## FToolCallAsyncResultCompletionValidator::ExpectJsonValue

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 99 · function

```
FToolCallAsyncResultCompletionValidator & FToolCallAsyncResultCompletionValidator::ExpectJsonValue(TSharedPtr<FJsonValue> JsonValue)
```

Границы Ctags · строки 99–104

```
102 Записывает в ExpectedJsonValue значение JsonValue
103 Возвращает *this
```

<a id="sym-332824"></a>

## FToolCallAsyncResultCompletionValidator::EnsureResultHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 107 · function

```
void FToolCallAsyncResultCompletionValidator::EnsureResultHandler()
```

AST · строки 107–114

```
109 Если (!ResultHandler)
111   Записывает в ResultHandler значение UToolCallAsyncResultFutureHandler::Create(Result.Get())
112   Вызывает ResultHandlerFuture.Emplace(ResultHandler->GetValueAsJson())
```

<a id="sym-332825"></a>

## FToolCallAsyncResultCompletionValidator::GetResultHandler

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 116 · function

```
TStrongObjectPtr<UToolCallAsyncResultFutureHandler> FToolCallAsyncResultCompletionValidator::GetResultHandler()
```

AST · строки 116–120

```
118 Вызывает EnsureResultHandler()
119 Возвращает ResultHandler
```

<a id="sym-332826"></a>

## FToolCallAsyncResultCompletionValidator::GetResultHandlerFuture

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 122 · function

```
TFuture<UE::ToolsetRegistry::FJsonValueOrError> & FToolCallAsyncResultCompletionValidator::GetResultHandlerFuture()
```

Границы Ctags · строки 122–126

```
124 Вызывает EnsureResultHandler()
125 Возвращает ResultHandlerFuture.GetValue()
```

<a id="sym-332827"></a>

## FToolCallAsyncResultCompletionValidator::GetTestCase

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 128 · function

```
FAutomationTestBase & FToolCallAsyncResultCompletionValidator::GetTestCase()
```

Границы Ctags · строки 128–128

```
128 Возвращает TestCase
```

<a id="sym-332828"></a>

## FToolCallAsyncResultCompletionValidator::GetExpectedJsonValueString

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 130 · function

```
FString FToolCallAsyncResultCompletionValidator::GetExpectedJsonValueString() const
```

AST · строки 130–134

```
132 Вызывает check(ExpectedJsonValue)
133 Возвращает UE::ToolsetRegistry::Internal::JsonToString(ExpectedJsonValue.ToSharedRef())
```

<a id="sym-332829"></a>

## FToolCallAsyncResultCompletionValidator::EnsureResultCompletedWithValue

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 136 · function

```
void FToolCallAsyncResultCompletionValidator::EnsureResultCompletedWithValue(const FString & ExpectedJsonValueString)
```

AST · строки 136–163

```
139 Вызывает TestCase.TestEqual(TEXT("Result has no error"), Result->Error, TEXT(""))
141 Если (ExpectedJsonValue)
143   Вызывает TestCase.TestTrue(TEXT("Result has JSON value"), Result->GetValueAsJson().IsValid())
145   Вызывает TestCase.TestEqual( TEXT("Result matches expected JSON string"), Result->GetValueAsJsonString(), ExpectedJsonValueString)
151 Если (ResultHandlerFuture.IsSet() && TestCase.TestTrue( TEXT("Handler was signaled"), ResultHandlerFuture->IsReady()) && TestCase.TestTrue( TEXT("Handler result has value"), ResultHandlerFuture->Get().HasValue()))
157   Вызывает TestCase.TestEqual( TEXT("Handler result value"), UE::ToolsetRegistry::Internal::JsonToString( ResultHandlerFuture->Get().GetValue().ToSharedRef()), ExpectedJsonValueString)
```

<a id="sym-332830"></a>

## FToolCallAsyncResultCompletionValidator::EnsureResultCompletedWithError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 165 · function

```
void FToolCallAsyncResultCompletionValidator::EnsureResultCompletedWithError(const FString & InExpectedError,const FString ExpectedHandlerError)
```

AST · строки 165–189

```
169 Вызывает TestCase.TestEqual(TEXT("Result has an error"), Result->Error, InExpectedError)
170 Если (ExpectedJsonValue)
172   Вызывает TestCase.TestFalse( TEXT("Result has no JSON value"), Result->GetValueAsJson().IsValid())
175 Вызывает TestCase.TestEqual( TEXT("Result has no JSON string"), Result->GetValueAsJsonString(), TEXT(""))
179 Если (ResultHandlerFuture.IsSet() && TestCase.TestTrue(TEXT("Handler was signaled"), ResultHandlerFuture->IsReady()) && TestCase.TestTrue( TEXT("Handler result has error"), ResultHandlerFuture->Get().HasError()))
185   Вызывает TestCase.TestEqual( TEXT("Handler result error"), ResultHandlerFuture->Get().GetError(), ExpectedHandlerError)
```

<a id="sym-332831"></a>

## FToolCallAsyncResultCompletionValidator::EnsureResultIsNotComplete

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 191 · function

```
void FToolCallAsyncResultCompletionValidator::EnsureResultIsNotComplete()
```

AST · строки 191–207

```
194 Вызывает TestCase.TestFalse(TEXT("Result is not complete"), Result->bIsComplete)
195 Вызывает TestCase.TestEqual(TEXT("Result has no error"), Result->Error, TEXT(""))
196 Если (ExpectedJsonValue)
198   Вызывает TestCase.TestFalse(TEXT("Result has no JSON value"), Result->GetValueAsJson().IsValid())
200 Вызывает TestCase.TestEqual( TEXT("Result has no JSON string"), Result->GetValueAsJsonString(), TEXT(""))
204 Вызывает TestCase.TestFalse( TEXT("Result handler future is not complete"), ResultHandlerFuture.IsSet() && ResultHandlerFuture->IsReady())
```

<a id="sym-332832"></a>

## __anonddd4dfeb0111::FExecuteOnThreadHandle::FExecuteOnThreadHandle

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 227 · function

```
__anonddd4dfeb0111::FExecuteOnThreadHandle::FExecuteOnThreadHandle(TSharedPtr<FEventRef> InRunTaskEvent,TFuture<ReturnT> && InReturnValueFuture)
```

AST · строки 227–233

```
229 Инициализирует — : ReturnValueFuture(MoveTemp(InReturnValueFuture)), RunTaskEvent(InRunTaskEvent)
232 Пустое тело функции.
```

<a id="sym-332833"></a>

## __anonddd4dfeb0111::FExecuteOnThreadHandle::FExecuteOnThreadHandle

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 236 · prototype

```
__anonddd4dfeb0111::FExecuteOnThreadHandle::FExecuteOnThreadHandle(const FExecuteOnThreadHandle &)
```

Явное объявление · строки 236–236

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-332834"></a>

## __anonddd4dfeb0111::FExecuteOnThreadHandle::operator =

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 237 · prototype

```
FExecuteOnThreadHandle & __anonddd4dfeb0111::FExecuteOnThreadHandle::operator =(const FExecuteOnThreadHandle &)
```

Явное объявление · строки 237–237

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-332835"></a>

## __anonddd4dfeb0111::FExecuteOnThreadHandle::Start

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 240 · function

```
void __anonddd4dfeb0111::FExecuteOnThreadHandle::Start()
```

AST · строки 240–240

```
240 Вызывает RunTaskEvent->Get()->Trigger()
```

<a id="sym-332836"></a>

## __anonddd4dfeb0111::FExecuteOnThreadHandle::ReturnValue

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 243 · function

```
ReturnT __anonddd4dfeb0111::FExecuteOnThreadHandle::ReturnValue() const
```

Возвращает результат ReturnValueFuture.Get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–243

```
243 Возвращает ReturnValueFuture.Get()
```

<a id="sym-332837"></a>

## __anonddd4dfeb0111::ExecuteOnThread

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 253 · function

```
TSharedPtr<FExecuteOnThreadHandle<decltype(Forward<CallableType> (Callable)()) >> __anonddd4dfeb0111::ExecuteOnThread(CallableType && Callable)
```

AST · строки 253–266

```
256 Объявляет — TSharedPtr<FEventRef> RunTaskEvent = MakeShared<FEventRef>();
257 Объявляет — auto ReturnValueFuture = Async( EAsyncExecution::Thread, [RunTaskEvent, Callable = MoveTemp(Callable)]() -> auto { RunTaskEvent->Get()->Wait(); return Callable(); });
264 Возвращает MakeShared<FExecuteOnThreadHandle<decltype(Forward<CallableType>(Callable)())>>( RunTaskEvent, MoveTemp(ReturnValueFuture))
```

<a id="sym-332838"></a>

## __anonddd4dfeb0111::ExecuteOnThread::__anonddd4dfeb0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 260 · function

```
auto __anonddd4dfeb0111::ExecuteOnThread::__anonddd4dfeb0202()
```

Лямбда AST · строки 260–263

```
259 Захват лямбды — [RunTaskEvent, Callable = MoveTemp(Callable)]
261 Вызывает RunTaskEvent->Get()->Wait()
262 Возвращает Callable()
```

<a id="sym-332839"></a>

## __anonddd4dfeb0111::FModifyAndValidateAsyncResultCommand::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 280 · function

```
FUntilCommand * __anonddd4dfeb0111::FModifyAndValidateAsyncResultCommand::Create(TSharedPtr<FToolCallAsyncResultCompletionValidator> InValidator,TFunction<bool ()> && InModifyResult)
```

AST · строки 280–302

```
284 Объявляет — auto State = MakeShared<FState>();
285 Записывает в State->Validator значение InValidator
286 Записывает в State->ModifyResult значение InModifyResult
287 Возвращает new FUntilCommand( [State]() -> bool { if (!State->bHasModifiedResult) { if (!State->ModifyResult()) return true; State->bHasModifiedResult = true; } // Wait for the async result to complete. if (!State->Validator->GetResultHandlerFuture().IsReady()) return false; State->Validator->Validate(); return true; })
```

<a id="sym-332840"></a>

## __anonddd4dfeb0111::FModifyAndValidateAsyncResultCommand::Create::__anonddd4dfeb0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 289 · function

```
bool __anonddd4dfeb0111::FModifyAndValidateAsyncResultCommand::Create::__anonddd4dfeb0302()
```

Лямбда AST · строки 289–301

```
288 Захват лямбды — [State]
290 Если (!State->bHasModifiedResult)
292   Если (!State->ModifyResult())
292     Возвращает true
293   Записывает в State->bHasModifiedResult значение true
297 Если (!State->Validator->GetResultHandlerFuture().IsReady())
297   Возвращает false
299 Вызывает State->Validator->Validate()
300 Возвращает true
```

<a id="sym-332841"></a>

## __anonddd4dfeb0111::FModifyAndValidateAsyncResultCommand::Create

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 304 · function

```
FUntilCommand * __anonddd4dfeb0111::FModifyAndValidateAsyncResultCommand::Create(TSharedPtr<FToolCallAsyncResultCompletionValidator> Validator,TSharedPtr<FExecuteOnThreadHandle<bool>> ExecuteOnThreadHandle,FString ExecuteOnThreadTaskDescription)
```

AST · строки 304–317

```
309 Возвращает Create( Validator, [ExecuteOnThreadHandle, ExecuteOnThreadTaskDescription, Validator]() -> bool { ExecuteOnThreadHandle->Start(); return Validator->GetTestCase().TestTrue( *ExecuteOnThreadTaskDescription, ExecuteOnThreadHandle->ReturnValue()); })
```

<a id="sym-332842"></a>

## __anonddd4dfeb0111::FModifyAndValidateAsyncResultCommand::Create::__anonddd4dfeb0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 312 · function

```
bool __anonddd4dfeb0111::FModifyAndValidateAsyncResultCommand::Create::__anonddd4dfeb0402()
```

Лямбда AST · строки 312–316

```
311 Захват лямбды — [ExecuteOnThreadHandle, ExecuteOnThreadTaskDescription, Validator]
313 Вызывает ExecuteOnThreadHandle->Start()
314 Возвращает Validator->GetTestCase().TestTrue( *ExecuteOnThreadTaskDescription, ExecuteOnThreadHandle->ReturnValue())
```

<a id="sym-332843"></a>

## FToolCallAsyncResultBaseSpec::Define

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 322 · function

```
void FToolCallAsyncResultBaseSpec::Define()
```

AST · строки 322–506

```
324 Объявляет — static const FString FakeError(TEXT("Failed"));
327 Если (!CreateResult)
327   Завершает вызов без значения
329 Вызывает BeforeEach([this]() { Result = CreateResult(); })
334 Вызывает It(TEXT("Should not be complete on construction"), [this]() { FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectShouldComplete(false); })
340 Вызывает It(TEXT("Should not send completion if not complete"), [this]() { FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectShouldComplete(false); TestFalse(TEXT("Not complete"), Result->BroadcastOnCompletedIfComplete()); })
347 Вызывает It(TEXT("Should complete when an error is set"), [this]() { FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectError(FakeError); TestTrue(TEXT("Set error returns true"), Result->SetError(FakeError)); })
354 Вызывает It(TEXT("Should send completion with an error when already completed"), [this]() { Result->SetError(FakeError); FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectError(FakeError); TestTrue(TEXT("Is complete"), Result->bIsComplete); })
362 Вызывает It(TEXT("Should fail when an empty error is set"), [this]() { FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectShouldComplete(false); AddExpectedMessage( TEXT("Attempted to complete '.*' with an empty error!"), ELogVerbosity::Type::Error, EAutomationExpectedMessageFlags::Contains, 1, true); TestFalse(TEXT("Set an empty error returns false"), Result->SetError(TEXT(""))); })
372 Вызывает It(TEXT("Should fail when an error is set more than once"), [this]() { FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectError(FakeError); Result->SetError(FakeError); AddExpectedMessage( TEXT("Unable to complete '.*' more than once"), ELogVerbosity::Type::Error, EAutomationExpectedMessageFlags::Contains, 1, true); TestFalse(TEXT("Set error twice returns false"), Result->SetError(FakeError)); })
383 Вызывает It(TEXT("Should complete when an error is set from another thread"), [this]() { auto Validator = MakeShared<FToolCallAsyncResultCompletionValidator>(*this, Result); Validator->ExpectError(FakeError); AddCommand( FModifyAndValidateAsyncResultCommand::Create( Validator, ExecuteOnThread([this]() -> bool { return Result->SetError(FakeError); }), TEXT("Scheduled set error"))); })
396 Вызывает It(TEXT("Should send completion with an error on broadcast from another thread"), [this]() { Result->SetError(FakeError); auto Validator = MakeShared<FToolCallAsyncResultCompletionValidator>( *this, Result, FToolCallAsyncResultCompletionValidator::EResultHandlerMode::Deferred); Validator->ExpectError(FakeError); AddCommand( FModifyAndValidateAsyncResultCommand::Create( Validator, ExecuteOnThread( [this]() -> bool { return Result->BroadcastOnCompletedIfComplete(); }), TEXT("Schedule broadcast on completed"))); })
416 Вызывает It(TEXT("Can unsubscribe from a result"), [this]() { FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectShouldComplete(false); Validator.Validate(); Validator.GetResultHandler()->Unsubscribe(); Result->SetError(FakeError); // Should have no effect on the unsubscribed handler. Validator.EnsureResultCompletedWithError( FakeError, UToolCallAsyncResultFutureHandler::CanceledError); })
429 Если (!(SetResultValue && ExpectedJsonValue))
429   Завершает вызов без значения
431 Вызывает It(TEXT("Should complete when a value is set"), [this]() { FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectJsonValue(ExpectedJsonValue); TestTrue(TEXT("Successfully set value"), SetResultValue()); })
438 Вызывает It(TEXT("Should send completion with a value when already completed"), [this]() { SetResultValue(); FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectJsonValue(ExpectedJsonValue); })
445 Вызывает It(TEXT("Should fail when a value is set more than once"), [this]() { FToolCallAsyncResultCompletionValidator Validator(*this, Result); Validator.ExpectJsonValue(ExpectedJsonValue); SetResultValue(); AddExpectedMessage( TEXT("Unable to complete '.*' more than once"), ELogVerbosity::Type::Error, EAutomationExpectedMessageFlags::Contains, 1, true); (void)TestFalse(TEXT("Setting the value twice should fail"), SetResultValue()); })
456 Вызывает It(TEXT("Should complete when a value is set from another thread"), [this]() { auto Validator = MakeShared< FToolCallAsyncResultCompletionValidator>(*this, Result); Validator->ExpectJsonValue(ExpectedJsonValue); AddCommand( FModifyAndValidateAsyncResultCommand::Create( Validator, ExecuteOnThread([this]() -> bool { return SetResultValue(); }), TEXT("Schedule set value"))); })
469 Вызывает It(TEXT("Should send completion with a value on broadcast from another thread"), [this]() { SetResultValue(); auto Validator = MakeShared<FToolCallAsyncResultCompletionValidator>( *this, Result, FToolCallAsyncResultCompletionValidator::EResultHandlerMode::Deferred); Validator->ExpectJsonValue(ExpectedJsonValue); AddCommand( FModifyAndValidateAsyncResultCommand::Create( Validator, ExecuteOnThread( [this]() -> bool { return Result->BroadcastOnCompletedIfComplete(); }), TEXT("Schedule broadcast on completed"))); })
489 Вызывает It(TEXT("Should provide the value's JSON schema"), [this]() { using namespace UE::ToolsetRegistry::Internal; // This is a bit odd since it partially mirrors the implementation. However, the // alternative would be to force all value types to specify their expected schema. FProperty* Property = Result->GetClass()->FindPropertyByName(TEXT("Value")); if (!Property) return; // No value, ignore TSharedPtr<FJsonObject> ExpectedSchema = ToolsetJson::PropertyToJsonSchema(Property); if (!TestTrue(TEXT("Value has schema"), ExpectedSchema.IsValid())) return; TestEqual( TEXT("Value schema"), JsonToString(UToolCallAsyncResult::GetValueJsonSchema(Result->GetClass())), JsonToString(ExpectedSchema.ToSharedRef())); })
```

<a id="sym-332844"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 330 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0502()
```

Лямбда AST · строки 330–332

```
329 Захват лямбды — [this]
331 Записывает в Result значение CreateResult()
```

<a id="sym-332845"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 335 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0602()
```

Лямбда AST · строки 335–338

```
334 Захват лямбды — [this]
336 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
337 Вызывает Validator.ExpectShouldComplete(false)
```

<a id="sym-332846"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 341 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0702()
```

Лямбда AST · строки 341–345

```
340 Захват лямбды — [this]
342 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
343 Вызывает Validator.ExpectShouldComplete(false)
344 Вызывает TestFalse(TEXT("Not complete"), Result->BroadcastOnCompletedIfComplete())
```

<a id="sym-332847"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 348 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0802()
```

Лямбда AST · строки 348–352

```
347 Захват лямбды — [this]
349 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
350 Вызывает Validator.ExpectError(FakeError)
351 Вызывает TestTrue(TEXT("Set error returns true"), Result->SetError(FakeError))
```

<a id="sym-332848"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 355 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0902()
```

Лямбда AST · строки 355–360

```
354 Захват лямбды — [this]
356 Вызывает Result->SetError(FakeError)
357 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
358 Вызывает Validator.ExpectError(FakeError)
359 Вызывает TestTrue(TEXT("Is complete"), Result->bIsComplete)
```

<a id="sym-332849"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 363 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0a02()
```

Лямбда AST · строки 363–370

```
362 Захват лямбды — [this]
364 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
365 Вызывает Validator.ExpectShouldComplete(false)
366 Вызывает AddExpectedMessage( TEXT("Attempted to complete '.*' with an empty error!"), ELogVerbosity::Type::Error, EAutomationExpectedMessageFlags::Contains, 1, true)
369 Вызывает TestFalse(TEXT("Set an empty error returns false"), Result->SetError(TEXT("")))
```

<a id="sym-332850"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 373 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0b02()
```

Лямбда AST · строки 373–381

```
372 Захват лямбды — [this]
374 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
375 Вызывает Validator.ExpectError(FakeError)
376 Вызывает Result->SetError(FakeError)
377 Вызывает AddExpectedMessage( TEXT("Unable to complete '.*' more than once"), ELogVerbosity::Type::Error, EAutomationExpectedMessageFlags::Contains, 1, true)
380 Вызывает TestFalse(TEXT("Set error twice returns false"), Result->SetError(FakeError))
```

<a id="sym-332851"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 384 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0c02()
```

Лямбда AST · строки 384–394

```
383 Захват лямбды — [this]
385 Объявляет — auto Validator = MakeShared<FToolCallAsyncResultCompletionValidator>(*this, Result);
387 Вызывает Validator->ExpectError(FakeError)
389 Вызывает AddCommand( FModifyAndValidateAsyncResultCommand::Create( Validator, ExecuteOnThread([this]() -> bool { return Result->SetError(FakeError); }), TEXT("Scheduled set error")))
```

<a id="sym-332852"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0c02::__anonddd4dfeb0d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 392 · function

```
bool FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0c02::__anonddd4dfeb0d02()
```

Лямбда AST · строки 392–392

```
392 Захват лямбды — [this]
392 Возвращает Result->SetError(FakeError)
```

<a id="sym-332853"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 397 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0e02()
```

Лямбда AST · строки 397–414

```
396 Захват лямбды — [this]
398 Вызывает Result->SetError(FakeError)
399 Объявляет — auto Validator = MakeShared<FToolCallAsyncResultCompletionValidator>( *this, Result, FToolCallAsyncResultCompletionValidator::EResultHandlerMode::Deferred);
403 Вызывает Validator->ExpectError(FakeError)
405 Вызывает AddCommand( FModifyAndValidateAsyncResultCommand::Create( Validator, ExecuteOnThread( [this]() -> bool { return Result->BroadcastOnCompletedIfComplete(); }), TEXT("Schedule broadcast on completed")))
```

<a id="sym-332854"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0e02::__anonddd4dfeb0f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 410 · function

```
bool FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb0e02::__anonddd4dfeb0f02()
```

Лямбда AST · строки 410–412

```
409 Захват лямбды — [this]
411 Возвращает Result->BroadcastOnCompletedIfComplete()
```

<a id="sym-332855"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 417 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1002()
```

Лямбда AST · строки 417–426

```
416 Захват лямбды — [this]
418 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
419 Вызывает Validator.ExpectShouldComplete(false)
420 Вызывает Validator.Validate()
421 Вызывает Validator.GetResultHandler()->Unsubscribe()
422 Вызывает Result->SetError(FakeError)
424 Вызывает Validator.EnsureResultCompletedWithError( FakeError, UToolCallAsyncResultFutureHandler::CanceledError)
```

<a id="sym-332856"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 432 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1102()
```

Лямбда AST · строки 432–436

```
431 Захват лямбды — [this]
433 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
434 Вызывает Validator.ExpectJsonValue(ExpectedJsonValue)
435 Вызывает TestTrue(TEXT("Successfully set value"), SetResultValue())
```

<a id="sym-332857"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 439 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1202()
```

Лямбда AST · строки 439–443

```
438 Захват лямбды — [this]
440 Вызывает SetResultValue()
441 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
442 Вызывает Validator.ExpectJsonValue(ExpectedJsonValue)
```

<a id="sym-332858"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 446 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1302()
```

Лямбда AST · строки 446–454

```
445 Захват лямбды — [this]
447 Объявляет — FToolCallAsyncResultCompletionValidator Validator(*this, Result);
448 Вызывает Validator.ExpectJsonValue(ExpectedJsonValue)
449 Вызывает SetResultValue()
450 Вызывает AddExpectedMessage( TEXT("Unable to complete '.*' more than once"), ELogVerbosity::Type::Error, EAutomationExpectedMessageFlags::Contains, 1, true)
453 Операция — (void)TestFalse(TEXT("Setting the value twice should fail"), SetResultValue())
```

<a id="sym-332859"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 457 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1402()
```

Лямбда AST · строки 457–467

```
456 Захват лямбды — [this]
458 Объявляет — auto Validator = MakeShared< FToolCallAsyncResultCompletionValidator>(*this, Result);
460 Вызывает Validator->ExpectJsonValue(ExpectedJsonValue)
462 Вызывает AddCommand( FModifyAndValidateAsyncResultCommand::Create( Validator, ExecuteOnThread([this]() -> bool { return SetResultValue(); }), TEXT("Schedule set value")))
```

<a id="sym-332860"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1402::__anonddd4dfeb1502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 465 · function

```
bool FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1402::__anonddd4dfeb1502()
```

Лямбда AST · строки 465–465

```
465 Захват лямбды — [this]
465 Возвращает SetResultValue()
```

<a id="sym-332861"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 470 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1602()
```

Лямбда AST · строки 470–487

```
469 Захват лямбды — [this]
471 Вызывает SetResultValue()
472 Объявляет — auto Validator = MakeShared<FToolCallAsyncResultCompletionValidator>( *this, Result, FToolCallAsyncResultCompletionValidator::EResultHandlerMode::Deferred);
476 Вызывает Validator->ExpectJsonValue(ExpectedJsonValue)
478 Вызывает AddCommand( FModifyAndValidateAsyncResultCommand::Create( Validator, ExecuteOnThread( [this]() -> bool { return Result->BroadcastOnCompletedIfComplete(); }), TEXT("Schedule broadcast on completed")))
```

<a id="sym-332862"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1602::__anonddd4dfeb1702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 483 · function

```
bool FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1602::__anonddd4dfeb1702()
```

Лямбда AST · строки 483–485

```
482 Захват лямбды — [this]
484 Возвращает Result->BroadcastOnCompletedIfComplete()
```

<a id="sym-332863"></a>

## FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 490 · function

```
FToolCallAsyncResultBaseSpec::Define::__anonddd4dfeb1802()
```

Лямбда AST · строки 490–505

```
489 Захват лямбды — [this]
491 Объявляет — using namespace UE::ToolsetRegistry::Internal;
495 Объявляет — FProperty* Property = Result->GetClass()->FindPropertyByName(TEXT("Value"));
496 Если (!Property)
496   Завершает вызов без значения
498 Объявляет — TSharedPtr<FJsonObject> ExpectedSchema = ToolsetJson::PropertyToJsonSchema(Property);
499 Если (!TestTrue(TEXT("Value has schema"), ExpectedSchema.IsValid()))
499   Завершает вызов без значения
501 Вызывает TestEqual( TEXT("Value schema"), JsonToString(UToolCallAsyncResult::GetValueJsonSchema(Result->GetClass())), JsonToString(ExpectedSchema.ToSharedRef()))
```

<a id="sym-332864"></a>

## FToolCallAsyncResultNoCompletionSpec::Define

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 515 · function

```
void FToolCallAsyncResultNoCompletionSpec::Define()
```

AST · строки 515–519

```
517 Вызывает SetupCreateResult<UToolCallAsyncResult>()
518 Вызывает BaseSpec::Define()
```

<a id="sym-332865"></a>

## FToolCallAsyncResultNoCompletionSpec::GetBeautifiedTestName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 521 · function

```
FString FToolCallAsyncResultNoCompletionSpec::GetBeautifiedTestName() const
```

Возвращает результат TEXT с аргументами "AI.ToolsetRegistry.ToolCallAsyncResult.NoCompletion". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 521–524

```
523 Возвращает TEXT("AI.ToolsetRegistry.ToolCallAsyncResult.NoCompletion")
```

<a id="sym-332866"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 537 · function

```
FToolCallAsyncResultTestProperty,"AI.ToolsetRegistry.ToolCallAsyncResult.Property",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FToolCallAsyncResultTestProperty)
```

Границы Ctags · строки 537–576

```
541 Вызывает Describe(TEXT("MatchesProperty"), [this]() { It(TEXT("Should match an async result class"), [this]() { // NOTE: The additional null pointer checks in the following conditionals are to // silence false positive null pointer deferences flagged by MSVC's static analyzer. UFunction* Function = UToolCallAsyncResultReturnPropertyTest::FindTestFunction(); if (!TestTrue(TEXT("Has test function"), Function != nullptr) || !Function) return; FProperty* ReturnProperty = Function->GetReturnProperty(); if (!TestTrue(TEXT("Has return property"), ReturnProperty != nullptr) || !ReturnProperty) { return; } UClass* ReturnClass = UToolCallAsyncResult::MatchesProperty(ReturnProperty); if (!TestTrue(TEXT("Is a class"), ReturnClass != nullptr) || !ReturnClass) { return; } TestTrue( TEXT("Returns async result class"), ReturnClass->IsChildOf<UToolCallAsyncResult>()); }); It(TEXT("Should not match a non-async result class"), [this]() { UFunction* Function = UToolCallAsyncResultReturnPropertyTest::FindTestFunction(); if (!TestTrue(TEXT("Has test function"), Function != nullptr) || !Function) return; FProperty* Argument = Function->FindPropertyByName(TEXT("Subject")); if (!TestTrue(TEXT("Has argument"), Argument != nullptr) || !Argument) return; TestTrue( TEXT("Does not match non-async result property"), UToolCallAsyncResult::MatchesProperty(Argument) == nullptr); }); })
```

<a id="sym-332867"></a>

## END_DEFINE_SPEC::__anonddd4dfeb1a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 542 · function

```
END_DEFINE_SPEC::__anonddd4dfeb1a02()
```

Лямбда AST · строки 542–575

```
541 Захват лямбды — [this]
543 Вызывает It(TEXT("Should match an async result class"), [this]() { // NOTE: The additional null pointer checks in the following conditionals are to // silence false positive null pointer deferences flagged by MSVC's static analyzer. UFunction* Function = UToolCallAsyncResultReturnPropertyTest::FindTestFunction(); if (!TestTrue(TEXT("Has test function"), Function != nullptr) || !Function) return; FProperty* ReturnProperty = Function->GetReturnProperty(); if (!TestTrue(TEXT("Has return property"), ReturnProperty != nullptr) || !ReturnProperty) { return; } UClass* ReturnClass = UToolCallAsyncResult::MatchesProperty(ReturnProperty); if (!TestTrue(TEXT("Is a class"), ReturnClass != nullptr) || !ReturnClass) { return; } TestTrue( TEXT("Returns async result class"), ReturnClass->IsChildOf<UToolCallAsyncResult>()); })
565 Вызывает It(TEXT("Should not match a non-async result class"), [this]() { UFunction* Function = UToolCallAsyncResultReturnPropertyTest::FindTestFunction(); if (!TestTrue(TEXT("Has test function"), Function != nullptr) || !Function) return; FProperty* Argument = Function->FindPropertyByName(TEXT("Subject")); if (!TestTrue(TEXT("Has argument"), Argument != nullptr) || !Argument) return; TestTrue( TEXT("Does not match non-async result property"), UToolCallAsyncResult::MatchesProperty(Argument) == nullptr); })
```

<a id="sym-332868"></a>

## END_DEFINE_SPEC::__anonddd4dfeb1a02::__anonddd4dfeb1b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 544 · function

```
END_DEFINE_SPEC::__anonddd4dfeb1a02::__anonddd4dfeb1b02()
```

Лямбда AST · строки 544–563

```
543 Захват лямбды — [this]
547 Объявляет — UFunction* Function = UToolCallAsyncResultReturnPropertyTest::FindTestFunction();
548 Если (!TestTrue(TEXT("Has test function"), Function != nullptr) || !Function)
548   Завершает вызов без значения
549 Объявляет — FProperty* ReturnProperty = Function->GetReturnProperty();
550 Если (!TestTrue(TEXT("Has return property"), ReturnProperty != nullptr) || !ReturnProperty)
553   Завершает вызов без значения
555 Объявляет — UClass* ReturnClass = UToolCallAsyncResult::MatchesProperty(ReturnProperty);
556 Если (!TestTrue(TEXT("Is a class"), ReturnClass != nullptr) || !ReturnClass)
558   Завершает вызов без значения
560 Вызывает TestTrue( TEXT("Returns async result class"), ReturnClass->IsChildOf<UToolCallAsyncResult>())
```

<a id="sym-332869"></a>

## END_DEFINE_SPEC::__anonddd4dfeb1a02::__anonddd4dfeb1c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.cpp, строка 566 · function

```
END_DEFINE_SPEC::__anonddd4dfeb1a02::__anonddd4dfeb1c02()
```

Лямбда AST · строки 566–574

```
565 Захват лямбды — [this]
567 Объявляет — UFunction* Function = UToolCallAsyncResultReturnPropertyTest::FindTestFunction();
568 Если (!TestTrue(TEXT("Has test function"), Function != nullptr) || !Function)
568   Завершает вызов без значения
569 Объявляет — FProperty* Argument = Function->FindPropertyByName(TEXT("Subject"));
570 Если (!TestTrue(TEXT("Has argument"), Argument != nullptr) || !Argument)
570   Завершает вызов без значения
571 Вызывает TestTrue( TEXT("Does not match non-async result property"), UToolCallAsyncResult::MatchesProperty(Argument) == nullptr)
```

<a id="sym-332870"></a>

## SetupCreateResult

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.h, строка 45 · function

```
void SetupCreateResult()
```

AST · строки 45–51

```
47 Записывает в CreateResult значение [this]() { return TObjectPtr<UToolCallAsyncResult>(NewObject<AsyncResultT>()); }
```

<a id="sym-332871"></a>

## SetupCreateResult::__anoncfc712500302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.h, строка 48 · function

```
SetupCreateResult::__anoncfc712500302()
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [this]
49 Возвращает TObjectPtr<UToolCallAsyncResult>(NewObject<AsyncResultT>())
```

<a id="sym-332872"></a>

## Setup

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.h, строка 55 · function

```
void Setup(TFunction<TSharedPtr<FJsonValue> (const ValueT &)> & CreateExpectedJsonValue,TFunction<ValueT ()> & InCreateExpectedValue)
```

AST · строки 55–68

```
59 Вызывает SetupCreateResult<AsyncResultT>()
61 Записывает в SetResultValue значение [this, CreateExpectedValue = InCreateExpectedValue]() { return CastChecked<AsyncResultT>(Result)->SetValue(CreateExpectedValue()); }
67 Записывает в ExpectedJsonValue значение CreateExpectedJsonValue(InCreateExpectedValue())
```

<a id="sym-332873"></a>

## Setup::__anoncfc712500402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultTest.h, строка 63 · function

```
Setup::__anoncfc712500402()
```

Лямбда AST · строки 63–65

```
62 Захват лямбды — [this, CreateExpectedValue = InCreateExpectedValue]
64 Возвращает CastChecked<AsyncResultT>(Result)->SetValue(CreateExpectedValue())
```

<a id="sym-332874"></a>

## FToolCallAsyncResultVoidSpec::Define

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultVoidTest.cpp, строка 21 · function

```
void FToolCallAsyncResultVoidSpec::Define()
```

AST · строки 21–39

```
23 Вызывает SetupCreateResult<UToolCallAsyncResultVoid>()
24 Записывает в SetResultValue значение [this]() { return CastChecked<UToolCallAsyncResultVoid>(Result)->SetCompleted(); }
28 Записывает в ExpectedJsonValue значение MakeShared<FJsonValueNull>()
29 Вызывает BaseSpec::Define()
31 Вызывает It(TEXT("Should have a null JSON schema for the value"), [this]() { TestEqual( TEXT("JSON schema"), UE::ToolsetRegistry::Internal::JsonToString( UToolCallAsyncResultVoid::GetValueJsonSchema()), TEXT(R"json({"description":"Always null","type":"null"})json")); })
```

<a id="sym-332875"></a>

## FToolCallAsyncResultVoidSpec::Define::__anon563acd9d0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultVoidTest.cpp, строка 25 · function

```
FToolCallAsyncResultVoidSpec::Define::__anon563acd9d0102()
```

Лямбда AST · строки 25–27

```
24 Захват лямбды — [this]
26 Возвращает CastChecked<UToolCallAsyncResultVoid>(Result)->SetCompleted()
```

<a id="sym-332876"></a>

## FToolCallAsyncResultVoidSpec::Define::__anon563acd9d0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultVoidTest.cpp, строка 32 · function

```
FToolCallAsyncResultVoidSpec::Define::__anon563acd9d0202()
```

Лямбда AST · строки 32–38

```
31 Захват лямбды — [this]
33 Вызывает TestEqual( TEXT("JSON schema"), UE::ToolsetRegistry::Internal::JsonToString( UToolCallAsyncResultVoid::GetValueJsonSchema()), TEXT(R"json({"description":"Always null","type":"null"})json"))
```

<a id="sym-332877"></a>

## FToolCallAsyncResultVoidSpec::GetBeautifiedTestName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallAsyncResultVoidTest.cpp, строка 41 · function

```
FString FToolCallAsyncResultVoidSpec::GetBeautifiedTestName() const
```

Возвращает результат TEXT с аргументами "AI.ToolsetRegistry.ToolCallAsyncResult.Void". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–44

```
43 Возвращает TEXT("AI.ToolsetRegistry.ToolCallAsyncResult.Void")
```

<a id="sym-332878"></a>

## ThrowScriptException

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 26 · function

```
PRAGMA_DISABLE_DEPRECATION_WARNINGS BEGIN_DEFINE_SPEC (FToolCallExceptionHandlerSpec,"AI.ToolsetRegistry.ToolCallExceptionHandler",ToolsetRegistryTest::Flags)void ThrowScriptException(EBlueprintExceptionType::Type ExceptionType)
```

AST · строки 26–33

```
28 Объявляет — FFrame* TopFrame = FFrame::GetThreadLocalTopStackFrame();
29 Вызывает check(TopFrame)
30 Вызывает FBlueprintCoreDelegates::ThrowScriptException( TopFrame->Object, *TopFrame, FBlueprintExceptionInfo(ExceptionType, FText()))
```

<a id="sym-332879"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 34 · function

```
END_DEFINE_SPEC(FToolCallExceptionHandlerSpec)
```

Границы Ctags · строки 34–233

```
38 Объявляет — using namespace UE::ToolsetRegistry;
40 Вызывает Describe(TEXT("GetException"), [this]() { It(TEXT("Captures an error raised by a function"), [this]() { FString Error = TEXT("an error"); FToolCallExceptionHandler Handler; Handler.CaptureErrorsIn( [&Error]() { UKismetSystemLibrary::RaiseScriptError(Error); }); TestEqual(TEXT("Error matches"), Handler.GetException(), Error); }); It(TEXT("Accumulates multiple errors and separates them with newlines"), [this]() { FString Error1 = TEXT("an error"); FString Error2 = TEXT("another error"); FToolCallExceptionHandler Handler; Handler.CaptureErrorsIn( [&Error1, &Error2]() { UKismetSystemLibrary::RaiseScriptError(Error1); UKismetSystemLibrary::RaiseScriptError(Error2); }); TestEqual(TEXT("Error matches"), Handler.GetException(), Error1 + TEXT("\n") + Error2); }); It(TEXT("Reports errors when no error message is provided"), [this]() { for (const auto& ExceptionToErrorString : UE::ToolsetRegistry::Internal::HandledBlueprintExceptionTypeToErrorStrings) { FToolCallExceptionHandler Handler; Handler.CaptureErrorsIn( [ExceptionType = ExceptionToErrorString.Key]() { ThrowScriptException(ExceptionType); }); FString ExceptionMessage = Handler.GetException(); TestNotEqual( *FString::Printf(TEXT("Error reported for '%s'"), *ExceptionToErrorString.Value), *ExceptionMessage, TEXT("")); TestTrue( *FString::Printf(TEXT("Error contains '%s'"), *ExceptionToErrorString.Value), ExceptionMessage.Contains(*ExceptionToErrorString.Value)); } }); It(TEXT("Doesn't report errors for ignored exceptions"), [this]() { for (const auto& ExceptionType : UE::ToolsetRegistry::Internal::IgnoredBlueprintExceptionTypes) { FToolCallExceptionHandler Handler; Handler.CaptureErrorsIn( [ExceptionType]() { ThrowScriptException(ExceptionType); }); TestEqual(TEXT("No error"), *Handler.GetException(), TEXT("")); } }); It(TEXT("Doesn't catch errors outside of the object lifetime"), [this]() { auto HandlerCatchesNoErrors = [this]() { FToolCallExceptionHandler Handler; TestEqual(TEXT("No error"), *Handler.GetException(), TEXT("")); }; HandlerCatchesNoErrors(); UE::ToolsetRegistry::Internal::CallWithinBlueprintScript( []() { UKismetSystemLibrary::RaiseScriptError(); }); HandlerCatchesNoErrors(); }); })
122 Вызывает Describe(TEXT("ToolCalls"), [this]() { It(TEXT("Accumulates multiple parameter errors with newlines"), [this]() { TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>(); // Pass two invalid references to trigger multiple RaiseScriptError calls FString InvalidJson = FString::Printf( TEXT(R"({"firstObject": {"refPath": "%s"}, "secondObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName(), // Wrong type for FirstObject *UClass::StaticClass()->GetPathName()); // Wrong type for SecondObject FJsonValueOrError Result = TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestMultipleRefs"), InvalidJson); if (!TestTrue(TEXT("Should have error"), Result.HasError())) return; FString ErrorMessage = Result.GetError(); // Verify both errors are present TestTrue(TEXT("Contains first param type validation error"), ErrorMessage.Contains( TEXT("is not valid ToolCallExceptionHandlerTestObject for " "property 'FirstObject'"))); TestTrue(TEXT("Contains second param type validation error"), ErrorMessage.Contains( TEXT("is not valid ToolCallExceptionHandlerTestObject for " "property 'SecondObject'"))); // Verify errors are accumulated with newlines TestTrue(TEXT("Contains newline separator"), ErrorMessage.Contains(TEXT("\n"))); // Verify parameter error prefix TestTrue(TEXT("Contains parameter error prefix"), ErrorMessage.Contains(TEXT("Parameter error"))); }); It(TEXT("Captures single parameter error correctly"), [this]() { TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>(); // Pass one invalid reference FString InvalidJson = FString::Printf( TEXT(R"({"testObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName()); // Wrong type FJsonValueOrError Result = TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSpecObjectParam"), InvalidJson); if (!TestTrue(TEXT("Should have error"), Result.HasError())) return; FString ErrorMessage = Result.GetError(); // Verify error message format TestTrue(TEXT("Contains type validation error"), ErrorMessage.Contains( TEXT("is not valid ToolCallExceptionHandlerTestObject"))); TestTrue(TEXT("Error has parameter prefix"), ErrorMessage.Contains(TEXT("Parameter error"))); }); It(TEXT("Returns no error when all parameters are valid"), [this]() { TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>(); TObjectPtr<UToolCallExceptionHandlerTestObject> ValidObject1 = NewObject<UToolCallExceptionHandlerTestObject>(); TObjectPtr<UToolCallExceptionHandlerTestObject> ValidObject2 = NewObject<UToolCallExceptionHandlerTestObject>(); // Pass valid references FString ValidJson = FString::Printf( TEXT(R"({"firstObject": {"refPath": "%s"}, "secondObject": {"refPath": "%s"}})"), *ValidObject1->GetPathName(), *ValidObject2->GetPathName()); FJsonValueOrError Result = TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestMultipleRefs"), ValidJson); // Should succeed with no error TestFalse(TEXT("Should not have error"), Result.HasError()); }); It(TEXT("Returns a fallback message when an empty error message is raised"), [this]() { TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>(); UFunction* Function = TestObject->GetClass()->FindFunctionByName(TEXT("TestEmptyError")); if (!TestNotNull(TEXT("Function exists"), Function)) return; auto ToolCall = MakeShared<FObjectFunctionToolCall>(TestObject, Function); TSharedPtr<FToolCallExceptionHandler> ExceptionHandler = MakeShared<FToolCallExceptionHandler>(); ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson(TInPlaceType<FString>(), FString()), ExceptionHandler); FString ErrorMessage = ExceptionHandler->GetException(); if (!TestFalse(TEXT("Should have error"), ErrorMessage.IsEmpty())) return; // Verify error message format TestTrue(TEXT("Error has fallback format"), ErrorMessage.Contains(TEXT("UserRaisedError in "))); }); })
```

<a id="sym-332880"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 41 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102()
```

Лямбда AST · строки 41–120

```
40 Захват лямбды — [this]
42 Вызывает It(TEXT("Captures an error raised by a function"), [this]() { FString Error = TEXT("an error"); FToolCallExceptionHandler Handler; Handler.CaptureErrorsIn( [&Error]() { UKismetSystemLibrary::RaiseScriptError(Error); }); TestEqual(TEXT("Error matches"), Handler.GetException(), Error); })
54 Вызывает It(TEXT("Accumulates multiple errors and separates them with newlines"), [this]() { FString Error1 = TEXT("an error"); FString Error2 = TEXT("another error"); FToolCallExceptionHandler Handler; Handler.CaptureErrorsIn( [&Error1, &Error2]() { UKismetSystemLibrary::RaiseScriptError(Error1); UKismetSystemLibrary::RaiseScriptError(Error2); }); TestEqual(TEXT("Error matches"), Handler.GetException(), Error1 + TEXT("\n") + Error2); })
68 Вызывает It(TEXT("Reports errors when no error message is provided"), [this]() { for (const auto& ExceptionToErrorString : UE::ToolsetRegistry::Internal::HandledBlueprintExceptionTypeToErrorStrings) { FToolCallExceptionHandler Handler; Handler.CaptureErrorsIn( [ExceptionType = ExceptionToErrorString.Key]() { ThrowScriptException(ExceptionType); }); FString ExceptionMessage = Handler.GetException(); TestNotEqual( *FString::Printf(TEXT("Error reported for '%s'"), *ExceptionToErrorString.Value), *ExceptionMessage, TEXT("")); TestTrue( *FString::Printf(TEXT("Error contains '%s'"), *ExceptionToErrorString.Value), ExceptionMessage.Contains(*ExceptionToErrorString.Value)); } })
90 Вызывает It(TEXT("Doesn't report errors for ignored exceptions"), [this]() { for (const auto& ExceptionType : UE::ToolsetRegistry::Internal::IgnoredBlueprintExceptionTypes) { FToolCallExceptionHandler Handler; Handler.CaptureErrorsIn( [ExceptionType]() { ThrowScriptException(ExceptionType); }); TestEqual(TEXT("No error"), *Handler.GetException(), TEXT("")); } })
105 Вызывает It(TEXT("Doesn't catch errors outside of the object lifetime"), [this]() { auto HandlerCatchesNoErrors = [this]() { FToolCallExceptionHandler Handler; TestEqual(TEXT("No error"), *Handler.GetException(), TEXT("")); }; HandlerCatchesNoErrors(); UE::ToolsetRegistry::Internal::CallWithinBlueprintScript( []() { UKismetSystemLibrary::RaiseScriptError(); }); HandlerCatchesNoErrors(); })
```

<a id="sym-332881"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 43 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0202()
```

Лямбда AST · строки 43–52

```
42 Захват лямбды — [this]
44 Объявляет — FString Error = TEXT("an error");
45 Объявляет — FToolCallExceptionHandler Handler;
46 Вызывает Handler.CaptureErrorsIn( [&Error]() { UKismetSystemLibrary::RaiseScriptError(Error); })
51 Вызывает TestEqual(TEXT("Error matches"), Handler.GetException(), Error)
```

<a id="sym-332882"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0202::__anond24b0d1b0302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 48 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0202::__anond24b0d1b0302()
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [&Error]
49 Вызывает UKismetSystemLibrary::RaiseScriptError(Error)
```

<a id="sym-332883"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 55 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0402()
```

Лямбда AST · строки 55–66

```
54 Захват лямбды — [this]
56 Объявляет — FString Error1 = TEXT("an error");
57 Объявляет — FString Error2 = TEXT("another error");
58 Объявляет — FToolCallExceptionHandler Handler;
59 Вызывает Handler.CaptureErrorsIn( [&Error1, &Error2]() { UKismetSystemLibrary::RaiseScriptError(Error1); UKismetSystemLibrary::RaiseScriptError(Error2); })
65 Вызывает TestEqual(TEXT("Error matches"), Handler.GetException(), Error1 + TEXT("\n") + Error2)
```

<a id="sym-332884"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0402::__anond24b0d1b0502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 61 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0402::__anond24b0d1b0502()
```

Лямбда AST · строки 61–64

```
60 Захват лямбды — [&Error1, &Error2]
62 Вызывает UKismetSystemLibrary::RaiseScriptError(Error1)
63 Вызывает UKismetSystemLibrary::RaiseScriptError(Error2)
```

<a id="sym-332885"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 69 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0602()
```

Лямбда AST · строки 69–88

```
68 Захват лямбды — [this]
70 Перебор — for (const auto& ExceptionToErrorString : UE::ToolsetRegistry::Internal::HandledBlueprintExceptionTypeToErrorStrings)
73   Объявляет — FToolCallExceptionHandler Handler;
74   Вызывает Handler.CaptureErrorsIn( [ExceptionType = ExceptionToErrorString.Key]() { ThrowScriptException(ExceptionType); })
79   Объявляет — FString ExceptionMessage = Handler.GetException();
80   Вызывает TestNotEqual( *FString::Printf(TEXT("Error reported for '%s'"), *ExceptionToErrorString.Value), *ExceptionMessage, TEXT(""))
83   Вызывает TestTrue( *FString::Printf(TEXT("Error contains '%s'"), *ExceptionToErrorString.Value), ExceptionMessage.Contains(*ExceptionToErrorString.Value))
```

<a id="sym-332886"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0602::__anond24b0d1b0702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 76 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0602::__anond24b0d1b0702()
```

Лямбда AST · строки 76–78

```
75 Захват лямбды — [ExceptionType = ExceptionToErrorString.Key]
77 Вызывает ThrowScriptException(ExceptionType)
```

<a id="sym-332887"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 91 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0802()
```

Лямбда AST · строки 91–103

```
90 Захват лямбды — [this]
92 Перебор — for (const auto& ExceptionType : UE::ToolsetRegistry::Internal::IgnoredBlueprintExceptionTypes)
95   Объявляет — FToolCallExceptionHandler Handler;
96   Вызывает Handler.CaptureErrorsIn( [ExceptionType]() { ThrowScriptException(ExceptionType); })
101   Вызывает TestEqual(TEXT("No error"), *Handler.GetException(), TEXT(""))
```

<a id="sym-332888"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0802::__anond24b0d1b0902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 98 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0802::__anond24b0d1b0902()
```

Лямбда AST · строки 98–100

```
97 Захват лямбды — [ExceptionType]
99 Вызывает ThrowScriptException(ExceptionType)
```

<a id="sym-332889"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 106 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0a02()
```

Лямбда AST · строки 106–119

```
105 Захват лямбды — [this]
107 Объявляет — auto HandlerCatchesNoErrors = [this]() { FToolCallExceptionHandler Handler; TestEqual(TEXT("No error"), *Handler.GetException(), TEXT("")); };
112 Вызывает HandlerCatchesNoErrors()
113 Вызывает UE::ToolsetRegistry::Internal::CallWithinBlueprintScript( []() { UKismetSystemLibrary::RaiseScriptError(); })
118 Вызывает HandlerCatchesNoErrors()
```

<a id="sym-332890"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0a02::__anond24b0d1b0b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 108 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0a02::__anond24b0d1b0b02()
```

Лямбда AST · строки 108–111

```
107 Захват лямбды — [this]
109 Объявляет — FToolCallExceptionHandler Handler;
110 Вызывает TestEqual(TEXT("No error"), *Handler.GetException(), TEXT(""))
```

<a id="sym-332891"></a>

## END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0a02::__anond24b0d1b0c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 115 · function

```
END_DEFINE_SPEC::__anond24b0d1b0102::__anond24b0d1b0a02::__anond24b0d1b0c02()
```

Лямбда AST · строки 115–117

```
114 Захват лямбды — []
116 Вызывает UKismetSystemLibrary::RaiseScriptError()
```

<a id="sym-332892"></a>

## END_DEFINE_SPEC::__anond24b0d1b0d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 123 · function

```
END_DEFINE_SPEC::__anond24b0d1b0d02()
```

Лямбда AST · строки 123–232

```
122 Захват лямбды — [this]
124 Вызывает It(TEXT("Accumulates multiple parameter errors with newlines"), [this]() { TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>(); // Pass two invalid references to trigger multiple RaiseScriptError calls FString InvalidJson = FString::Printf( TEXT(R"({"firstObject": {"refPath": "%s"}, "secondObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName(), // Wrong type for FirstObject *UClass::StaticClass()->GetPathName()); // Wrong type for SecondObject FJsonValueOrError Result = TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestMultipleRefs"), InvalidJson); if (!TestTrue(TEXT("Should have error"), Result.HasError())) return; FString ErrorMessage = Result.GetError(); // Verify both errors are present TestTrue(TEXT("Contains first param type validation error"), ErrorMessage.Contains( TEXT("is not valid ToolCallExceptionHandlerTestObject for " "property 'FirstObject'"))); TestTrue(TEXT("Contains second param type validation error"), ErrorMessage.Contains( TEXT("is not valid ToolCallExceptionHandlerTestObject for " "property 'SecondObject'"))); // Verify errors are accumulated with newlines TestTrue(TEXT("Contains newline separator"), ErrorMessage.Contains(TEXT("\n"))); // Verify parameter error prefix TestTrue(TEXT("Contains parameter error prefix"), ErrorMessage.Contains(TEXT("Parameter error"))); })
161 Вызывает It(TEXT("Captures single parameter error correctly"), [this]() { TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>(); // Pass one invalid reference FString InvalidJson = FString::Printf( TEXT(R"({"testObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName()); // Wrong type FJsonValueOrError Result = TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSpecObjectParam"), InvalidJson); if (!TestTrue(TEXT("Should have error"), Result.HasError())) return; FString ErrorMessage = Result.GetError(); // Verify error message format TestTrue(TEXT("Contains type validation error"), ErrorMessage.Contains( TEXT("is not valid ToolCallExceptionHandlerTestObject"))); TestTrue(TEXT("Error has parameter prefix"), ErrorMessage.Contains(TEXT("Parameter error"))); })
186 Вызывает It(TEXT("Returns no error when all parameters are valid"), [this]() { TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>(); TObjectPtr<UToolCallExceptionHandlerTestObject> ValidObject1 = NewObject<UToolCallExceptionHandlerTestObject>(); TObjectPtr<UToolCallExceptionHandlerTestObject> ValidObject2 = NewObject<UToolCallExceptionHandlerTestObject>(); // Pass valid references FString ValidJson = FString::Printf( TEXT(R"({"firstObject": {"refPath": "%s"}, "secondObject": {"refPath": "%s"}})"), *ValidObject1->GetPathName(), *ValidObject2->GetPathName()); FJsonValueOrError Result = TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestMultipleRefs"), ValidJson); // Should succeed with no error TestFalse(TEXT("Should not have error"), Result.HasError()); })
208 Вызывает It(TEXT("Returns a fallback message when an empty error message is raised"), [this]() { TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>(); UFunction* Function = TestObject->GetClass()->FindFunctionByName(TEXT("TestEmptyError")); if (!TestNotNull(TEXT("Function exists"), Function)) return; auto ToolCall = MakeShared<FObjectFunctionToolCall>(TestObject, Function); TSharedPtr<FToolCallExceptionHandler> ExceptionHandler = MakeShared<FToolCallExceptionHandler>(); ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson(TInPlaceType<FString>(), FString()), ExceptionHandler); FString ErrorMessage = ExceptionHandler->GetException(); if (!TestFalse(TEXT("Should have error"), ErrorMessage.IsEmpty())) return; // Verify error message format TestTrue(TEXT("Error has fallback format"), ErrorMessage.Contains(TEXT("UserRaisedError in "))); })
```

<a id="sym-332893"></a>

## END_DEFINE_SPEC::__anond24b0d1b0d02::__anond24b0d1b0e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 125 · function

```
END_DEFINE_SPEC::__anond24b0d1b0d02::__anond24b0d1b0e02()
```

Лямбда AST · строки 125–159

```
124 Захват лямбды — [this]
126 Объявляет — TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>();
130 Объявляет — FString InvalidJson = FString::Printf( TEXT(R"({"firstObject": {"refPath": "%s"}, "secondObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName(), // Wrong type for FirstObject *UClass::StaticClass()->GetPathName());
135 Объявляет — FJsonValueOrError Result = TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestMultipleRefs"), InvalidJson);
138 Если (!TestTrue(TEXT("Should have error"), Result.HasError()))
138   Завершает вызов без значения
140 Объявляет — FString ErrorMessage = Result.GetError();
143 Вызывает TestTrue(TEXT("Contains first param type validation error"), ErrorMessage.Contains( TEXT("is not valid ToolCallExceptionHandlerTestObject for " "property 'FirstObject'")))
147 Вызывает TestTrue(TEXT("Contains second param type validation error"), ErrorMessage.Contains( TEXT("is not valid ToolCallExceptionHandlerTestObject for " "property 'SecondObject'")))
153 Вызывает TestTrue(TEXT("Contains newline separator"), ErrorMessage.Contains(TEXT("\n")))
157 Вызывает TestTrue(TEXT("Contains parameter error prefix"), ErrorMessage.Contains(TEXT("Parameter error")))
```

<a id="sym-332894"></a>

## END_DEFINE_SPEC::__anond24b0d1b0d02::__anond24b0d1b0f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 162 · function

```
END_DEFINE_SPEC::__anond24b0d1b0d02::__anond24b0d1b0f02()
```

Лямбда AST · строки 162–184

```
161 Захват лямбды — [this]
163 Объявляет — TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>();
167 Объявляет — FString InvalidJson = FString::Printf( TEXT(R"({"testObject": {"refPath": "%s"}})"), *UObject::StaticClass()->GetPathName());
171 Объявляет — FJsonValueOrError Result = TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestSpecObjectParam"), InvalidJson);
174 Если (!TestTrue(TEXT("Should have error"), Result.HasError()))
174   Завершает вызов без значения
176 Объявляет — FString ErrorMessage = Result.GetError();
179 Вызывает TestTrue(TEXT("Contains type validation error"), ErrorMessage.Contains( TEXT("is not valid ToolCallExceptionHandlerTestObject")))
182 Вызывает TestTrue(TEXT("Error has parameter prefix"), ErrorMessage.Contains(TEXT("Parameter error")))
```

<a id="sym-332895"></a>

## END_DEFINE_SPEC::__anond24b0d1b0d02::__anond24b0d1b1002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 187 · function

```
END_DEFINE_SPEC::__anond24b0d1b0d02::__anond24b0d1b1002()
```

Лямбда AST · строки 187–206

```
186 Захват лямбды — [this]
188 Объявляет — TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>();
190 Объявляет — TObjectPtr<UToolCallExceptionHandlerTestObject> ValidObject1 = NewObject<UToolCallExceptionHandlerTestObject>();
192 Объявляет — TObjectPtr<UToolCallExceptionHandlerTestObject> ValidObject2 = NewObject<UToolCallExceptionHandlerTestObject>();
196 Объявляет — FString ValidJson = FString::Printf( TEXT(R"({"firstObject": {"refPath": "%s"}, "secondObject": {"refPath": "%s"}})"), *ValidObject1->GetPathName(), *ValidObject2->GetPathName());
201 Объявляет — FJsonValueOrError Result = TestHelpers::ExecuteToolCallWithJson( TestObject, TEXT("TestMultipleRefs"), ValidJson);
205 Вызывает TestFalse(TEXT("Should not have error"), Result.HasError())
```

<a id="sym-332896"></a>

## END_DEFINE_SPEC::__anond24b0d1b0d02::__anond24b0d1b1102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.cpp, строка 209 · function

```
END_DEFINE_SPEC::__anond24b0d1b0d02::__anond24b0d1b1102()
```

Лямбда AST · строки 209–231

```
208 Захват лямбды — [this]
210 Объявляет — TObjectPtr<UToolCallExceptionHandlerTestObject> TestObject = NewObject<UToolCallExceptionHandlerTestObject>();
213 Объявляет — UFunction* Function = TestObject->GetClass()->FindFunctionByName(TEXT("TestEmptyError"));
214 Если (!TestNotNull(TEXT("Function exists"), Function))
214   Завершает вызов без значения
216 Объявляет — auto ToolCall = MakeShared<FObjectFunctionToolCall>(TestObject, Function);
217 Объявляет — TSharedPtr<FToolCallExceptionHandler> ExceptionHandler = MakeShared<FToolCallExceptionHandler>();
220 Вызывает ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson(TInPlaceType<FString>(), FString()), ExceptionHandler)
224 Объявляет — FString ErrorMessage = ExceptionHandler->GetException();
226 Если (!TestFalse(TEXT("Should have error"), ErrorMessage.IsEmpty()))
226   Завершает вызов без значения
229 Вызывает TestTrue(TEXT("Error has fallback format"), ErrorMessage.Contains(TEXT("UserRaisedError in ")))
```

<a id="sym-332897"></a>

## UToolCallExceptionHandlerTestObject::TestSpecObjectParam

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.h, строка 17 · function

```
void UToolCallExceptionHandlerTestObject::TestSpecObjectParam(UToolCallExceptionHandlerTestObject * TestObject)
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-332898"></a>

## UToolCallExceptionHandlerTestObject::TestMultipleRefs

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.h, строка 20 · function

```
void UToolCallExceptionHandlerTestObject::TestMultipleRefs(UToolCallExceptionHandlerTestObject * FirstObject,UToolCallExceptionHandlerTestObject * SecondObject)
```

AST · строки 20–22

```
22 Пустое тело функции.
```

<a id="sym-332899"></a>

## UToolCallExceptionHandlerTestObject::TestEmptyError

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallExceptionHandlerTest.h, строка 25 · function

```
void UToolCallExceptionHandlerTestObject::TestEmptyError()
```

AST · строки 25–29

```
28 Вызывает UKismetSystemLibrary::RaiseScriptError(FString())
```

<a id="sym-332900"></a>

## UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolCallTestHelpers.h, строка 15 · function

```
FJsonValueOrError UE::ToolsetRegistry::TestHelpers::ExecuteToolCallWithJson(UObject * TestObject,const FString & FunctionName,const FString & InputJson)
```

AST · строки 15–37

```
20 Вызывает check(TestObject)
21 Объявляет — UFunction* Function = TestObject->GetClass()->FindFunctionByName(*FunctionName);
22 Если (!Function)
24   Возвращает MakeError(FString(TEXT("Function not found")))
27 Объявляет — auto ToolCall = MakeShared<FObjectFunctionToolCall>(TestObject, Function);
28 Объявляет — TSharedPtr<FToolCallExceptionHandler> ExceptionHandler = MakeShared<FToolCallExceptionHandler>();
31 Объявляет — TFuture<FJsonValueOrError> ResultFuture = ToolCall->Execute( FObjectFunctionToolCall::FFunctionInputParamsJson( TInPlaceType<FString>(), InputJson), ExceptionHandler);
36 Возвращает ResultFuture.Get()
```

<a id="sym-332901"></a>

## __anonb23aee500111::FDelegatingConverter::GetName

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonConverterTest.cpp, строка 24 · function

```
FString __anonb23aee500111::FDelegatingConverter::GetName() const
```

Возвращает результат TEXT с аргументами "DelegatingConverter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–24

```
24 Возвращает TEXT("DelegatingConverter")
```

<a id="sym-332902"></a>

## __anonb23aee500111::FDelegatingConverter::CanConvertProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonConverterTest.cpp, строка 26 · function

```
bool __anonb23aee500111::FDelegatingConverter::CanConvertProperty(TNotNull<const FProperty * > Property)
```

AST · строки 26–31

```
28 Объявляет — const FStructProperty* StructProp = CastField<FStructProperty>(Property);
29 Возвращает StructProp && StructProp->Struct == FDelegatingConverterTestStruct::StaticStruct()
```

<a id="sym-332903"></a>

## __anonb23aee500111::FDelegatingConverter::PropertyToJsonSchema

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonConverterTest.cpp, строка 33 · function

```
TSharedPtr<FJsonObject> __anonb23aee500111::FDelegatingConverter::PropertyToJsonSchema(TNotNull<const FProperty * > Property)
```

AST · строки 33–54

```
36 Объявляет — TSharedPtr<FJsonObject> Schema = MakeShared<FJsonObject>();
37 Вызывает Schema->SetStringField(TEXT("type"), TEXT("object"))
38 Объявляет — TSharedPtr<FJsonObject> Properties = MakeShared<FJsonObject>();
40 Цикл — for (TFieldIterator<FProperty> It(FDelegatingConverterTestStruct::StaticStruct()); It; ++It)
43   Если ((*It)->GetFName() == GET_MEMBER_NAME_CHECKED( FDelegatingConverterTestStruct, HiddenField))
46     Переходит к следующей итерации — continue;
48   Объявляет — FString JsonName = FJsonObjectConverter::StandardizeCase((*It)->GetName());
49   Вызывает Properties->SetObjectField(JsonName, ToolsetPropertyToJsonSchema(*It))
52 Вызывает Schema->SetObjectField(TEXT("properties"), Properties)
53 Возвращает Schema
```

<a id="sym-332904"></a>

## __anonb23aee500111::FDelegatingConverter::PropertyToDefault

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonConverterTest.cpp, строка 57 · function

```
TSharedPtr<FJsonValue> __anonb23aee500111::FDelegatingConverter::PropertyToDefault(TNotNull<const FProperty * >,const FString &)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 57–58

```
58 Возвращает nullptr
```

<a id="sym-332905"></a>

## __anonb23aee500111::FDelegatingConverter::PropertyToJsonData

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonConverterTest.cpp, строка 60 · function

```
TSharedPtr<FJsonValue> __anonb23aee500111::FDelegatingConverter::PropertyToJsonData(TNotNull<FProperty * > Property,const void * Value)
```

AST · строки 60–85

```
63 Объявляет — const FDelegatingConverterTestStruct* Struct = static_cast<const FDelegatingConverterTestStruct*>(Value);
65 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
67 Цикл — for (TFieldIterator<FProperty> It(FDelegatingConverterTestStruct::StaticStruct()); It; ++It)
70   Если ((*It)->GetFName() == GET_MEMBER_NAME_CHECKED( FDelegatingConverterTestStruct, HiddenField))
73     Переходит к следующей итерации — continue;
75   Объявляет — FString JsonName = FJsonObjectConverter::StandardizeCase((*It)->GetName());
76   Объявляет — const uint8* SubValue = (*It)->ContainerPtrToValuePtr<uint8>(Struct);
77   Объявляет — TSharedPtr<FJsonValue> FieldJson = ToolsetPropertyToJsonData(*It, SubValue);
78   Если (FieldJson.IsValid())
80     Вызывает JsonObject->SetField(JsonName, FieldJson)
84 Возвращает MakeShared<FJsonValueObject>(JsonObject)
```

<a id="sym-332906"></a>

## __anonb23aee500111::FDelegatingConverter::JsonDataToProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonConverterTest.cpp, строка 87 · function

```
bool __anonb23aee500111::FDelegatingConverter::JsonDataToProperty(const TSharedPtr<FJsonValue> & JsonValue,TNotNull<FProperty * > Property,void * OutValue,UObject * Outer)
```

AST · строки 87–115

```
91 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonValue->AsObject();
92 Если (!JsonObject.IsValid())
92   Возвращает false
94 Объявляет — FDelegatingConverterTestStruct* Struct = static_cast<FDelegatingConverterTestStruct*>(OutValue);
97 Цикл — for (TFieldIterator<FProperty> It(FDelegatingConverterTestStruct::StaticStruct()); It; ++It)
100   Если ((*It)->GetFName() == GET_MEMBER_NAME_CHECKED( FDelegatingConverterTestStruct, HiddenField))
103     Переходит к следующей итерации — continue;
105   Объявляет — FString JsonName = FJsonObjectConverter::StandardizeCase((*It)->GetName());
106   Объявляет — TSharedPtr<FJsonValue> FieldJson = JsonObject->TryGetField(JsonName);
107   Если (FieldJson.IsValid())
109     Объявляет — uint8* SubValue = (*It)->ContainerPtrToValuePtr<uint8>(Struct);
110     Вызывает ToolsetJsonDataToProperty(FieldJson, *It, SubValue)
114 Возвращает true
```

<a id="sym-332907"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonConverterTest.cpp, строка 121 · function

```
FToolsetJsonConverterSpec,"AI.ToolsetRegistry.ToolsetJsonConverterSpec",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FToolsetJsonConverterSpec)
```

Границы Ctags · строки 121–193

```
125 Вызывает It(TEXT("Schema excludes hidden field and applies registered converter to remaining fields"), [this]() { FDelegatingConverter Converter; FProperty* StructProp = FDelegatingConverterTestContainer::StaticStruct() ->FindPropertyByName(TEXT("TestStruct")); if (!TestTrue(TEXT("Has property"), StructProp != nullptr)) return; TSharedPtr<FJsonObject> Schema = Converter.PropertyToJsonSchema(StructProp); if (!TestTrue(TEXT("Schema"), Schema.IsValid())) return; const TSharedPtr<FJsonObject>* Properties = nullptr; if (!TestTrue(TEXT("Properties"), Schema->TryGetObjectField(TEXT("properties"), Properties))) return; TestFalse(TEXT("HiddenField absent"), Properties->Get()->HasField(TEXT("hiddenField"))); // The color field should carry the FToolsetColorConverter schema (title=LinearColor // with rgba components), not the generic FColor struct schema. const TSharedPtr<FJsonObject>* ColorSchema = nullptr; if (!TestTrue(TEXT("color present"), Properties->Get()->TryGetObjectField( TEXT("color"), ColorSchema))) return; FString Title; TestTrue(TEXT("Color title"), ColorSchema->Get()->TryGetStringField(TEXT("title"), Title)); TestEqual(TEXT("Color title"), Title, FString(TEXT("LinearColor"))); const TSharedPtr<FJsonObject>* ColorProperties = nullptr; if (!TestTrue(TEXT("Color properties"), ColorSchema->Get()->TryGetObjectField( TEXT("properties"), ColorProperties))) return; for (const FString& Component : TArray<FString>{ TEXT("r"), TEXT("g"), TEXT("b"), TEXT("a") }) { const TSharedPtr<FJsonObject>* ComponentSchema = nullptr; TestTrue(*Component, ColorProperties->Get()->TryGetObjectField(Component, ComponentSchema)); } })
162 Вызывает It(TEXT("Data excludes hidden field, applies registered converter, and round-trips correctly"), [this]() { FDelegatingConverter Converter; FProperty* StructProp = FDelegatingConverterTestContainer::StaticStruct() ->FindPropertyByName(TEXT("TestStruct")); if (!TestTrue(TEXT("Has property"), StructProp != nullptr)) return; FDelegatingConverterTestStruct TestIn; TestIn.HiddenField = TEXT("secret"); TestIn.Color = FColor(10, 20, 30, 40); TSharedPtr<FJsonValue> Json = Converter.PropertyToJsonData(StructProp, &TestIn); if (!TestTrue(TEXT("Json"), Json.IsValid())) return; TSharedPtr<FJsonObject> JsonObject = Json->AsObject(); if (!TestTrue(TEXT("Json object"), JsonObject.IsValid())) return; TestFalse(TEXT("HiddenField absent from data"), JsonObject->HasField(TEXT("hiddenField"))); // The color should be serialized as RGBA by FToolsetColorConverter, not as a // generic FColor. TestTrue(TEXT("color present"), JsonObject->HasField(TEXT("color"))); FDelegatingConverterTestStruct TestOut; TestOut.HiddenField = TEXT("untouched"); TestTrue(TEXT("Converted"), Converter.JsonDataToProperty(Json, StructProp, &TestOut, nullptr)); TestEqual(TEXT("Color"), TestIn.Color, TestOut.Color); TestEqual(TEXT("HiddenField unchanged"), TestOut.HiddenField, FString(TEXT("untouched"))); })
```

<a id="sym-332908"></a>

## END_DEFINE_SPEC::__anonb23aee500202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonConverterTest.cpp, строка 127 · function

```
END_DEFINE_SPEC::__anonb23aee500202()
```

Лямбда AST · строки 127–160

```
126 Захват лямбды — [this]
128 Объявляет — FDelegatingConverter Converter;
129 Объявляет — FProperty* StructProp = FDelegatingConverterTestContainer::StaticStruct() ->FindPropertyByName(TEXT("TestStruct"));
131 Если (!TestTrue(TEXT("Has property"), StructProp != nullptr))
131   Завершает вызов без значения
133 Объявляет — TSharedPtr<FJsonObject> Schema = Converter.PropertyToJsonSchema(StructProp);
134 Если (!TestTrue(TEXT("Schema"), Schema.IsValid()))
134   Завершает вызов без значения
136 Объявляет — const TSharedPtr<FJsonObject>* Properties = nullptr;
137 Если (!TestTrue(TEXT("Properties"), Schema->TryGetObjectField(TEXT("properties"), Properties)))
138   Завершает вызов без значения
140 Вызывает TestFalse(TEXT("HiddenField absent"), Properties->Get()->HasField(TEXT("hiddenField")))
144 Объявляет — const TSharedPtr<FJsonObject>* ColorSchema = nullptr;
145 Если (!TestTrue(TEXT("color present"), Properties->Get()->TryGetObjectField( TEXT("color"), ColorSchema)))
146   Завершает вызов без значения
148 Объявляет — FString Title;
149 Вызывает TestTrue(TEXT("Color title"), ColorSchema->Get()->TryGetStringField(TEXT("title"), Title))
150 Вызывает TestEqual(TEXT("Color title"), Title, FString(TEXT("LinearColor")))
152 Объявляет — const TSharedPtr<FJsonObject>* ColorProperties = nullptr;
153 Если (!TestTrue(TEXT("Color properties"), ColorSchema->Get()->TryGetObjectField( TEXT("properties"), ColorProperties)))
154   Завершает вызов без значения
155 Перебор — for (const FString& Component : TArray<FString>{ TEXT("r"), TEXT("g"), TEXT("b"), TEXT("a") })
157   Объявляет — const TSharedPtr<FJsonObject>* ComponentSchema = nullptr;
158   Вызывает TestTrue(*Component, ColorProperties->Get()->TryGetObjectField(Component, ComponentSchema))
```

<a id="sym-332909"></a>

## END_DEFINE_SPEC::__anonb23aee500302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonConverterTest.cpp, строка 164 · function

```
END_DEFINE_SPEC::__anonb23aee500302()
```

Лямбда AST · строки 164–192

```
163 Захват лямбды — [this]
165 Объявляет — FDelegatingConverter Converter;
166 Объявляет — FProperty* StructProp = FDelegatingConverterTestContainer::StaticStruct() ->FindPropertyByName(TEXT("TestStruct"));
168 Если (!TestTrue(TEXT("Has property"), StructProp != nullptr))
168   Завершает вызов без значения
170 Объявляет — FDelegatingConverterTestStruct TestIn;
171 Записывает в TestIn.HiddenField значение TEXT("secret")
172 Записывает в TestIn.Color значение FColor(10, 20, 30, 40)
174 Объявляет — TSharedPtr<FJsonValue> Json = Converter.PropertyToJsonData(StructProp, &TestIn);
175 Если (!TestTrue(TEXT("Json"), Json.IsValid()))
175   Завершает вызов без значения
177 Объявляет — TSharedPtr<FJsonObject> JsonObject = Json->AsObject();
178 Если (!TestTrue(TEXT("Json object"), JsonObject.IsValid()))
178   Завершает вызов без значения
180 Вызывает TestFalse(TEXT("HiddenField absent from data"), JsonObject->HasField(TEXT("hiddenField")))
184 Вызывает TestTrue(TEXT("color present"), JsonObject->HasField(TEXT("color")))
186 Объявляет — FDelegatingConverterTestStruct TestOut;
187 Записывает в TestOut.HiddenField значение TEXT("untouched")
188 Вызывает TestTrue(TEXT("Converted"), Converter.JsonDataToProperty(Json, StructProp, &TestOut, nullptr))
190 Вызывает TestEqual(TEXT("Color"), TestIn.Color, TestOut.Color)
191 Вызывает TestEqual(TEXT("HiddenField unchanged"), TestOut.HiddenField, FString(TEXT("untouched")))
```

<a id="sym-332910"></a>

## UToolsetContainerTestObject::PostEditChangeChainProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonTest.cpp, строка 15 · function

```
void UToolsetContainerTestObject::PostEditChangeChainProperty(FPropertyChangedChainEvent & Event)
```

AST · строки 15–52

```
17 Вызывает Super::PostEditChangeChainProperty(Event)
19 Объявляет — FRecordedChangeEvent& Rec = RecordedNotifications.Emplace_GetRef();
20 Записывает в Rec.ChangeType значение Event.ChangeType
22 Если (const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* ActiveNode = Event.PropertyChain.GetActiveNode())
25   Если (FProperty* Prop = ActiveNode->GetValue())
27     Записывает в Rec.ActivePropertyName значение Prop->GetName()
30 Если (const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* MemberNode = Event.PropertyChain.GetActiveMemberNode())
33   Если (FProperty* Prop = MemberNode->GetValue())
35     Записывает в Rec.MemberPropertyName значение Prop->GetName()
40 Цикл — for (const TDoubleLinkedList<FProperty*>::TDoubleLinkedListNode* Node = Event.PropertyChain.GetHead(); Node != nullptr; Node = Node->GetNextNode())
43   Если (FProperty* Prop = Node->GetValue())
45     Объявляет — const int32 Idx = Event.GetArrayIndex(Prop->GetName());
46     Если (Idx != INDEX_NONE)
48       Вызывает Rec.ElementIndices.Add(Prop->GetName(), Idx)
```

<a id="sym-332911"></a>

## __anon3fd8b7780111::TestHasObjectField

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonTest.cpp, строка 58 · function

```
TSharedPtr<FJsonObject> __anon3fd8b7780111::TestHasObjectField(FAutomationTestBase & Test,const TSharedPtr<FJsonObject> & Schema,const FString & RootObjectName,const TArrayView<FString> & FieldPath)
```

AST · строки 58–84

```
62 Объявляет — const TSharedPtr<FJsonObject>* MaybeObjectField = nullptr;
63 Объявляет — TSharedPtr<FJsonObject> OutputObject;
64 Вызывает verify(FieldPath.Num() > 0)
65 Объявляет — FString FieldName = FieldPath[0];
66 Объявляет — FString ParentName = FieldPath.Num() > 1 ? FString::Printf(TEXT("%s.%s"), *RootObjectName, *FieldName) : RootObjectName;
70 Если (Schema.IsValid() && Test.TestTrue( FString::Printf(TEXT("%s has field %s"), *ParentName, *FieldName), Schema->TryGetObjectField(*FieldName, MaybeObjectField) && MaybeObjectField && MaybeObjectField->IsValid()) && MaybeObjectField)
77   Записывает в OutputObject значение FieldPath.Num() > 1 ? TestHasObjectField( Test, *MaybeObjectField, ParentName, FieldPath.Right(FieldPath.Num() - 1)) : *MaybeObjectField
83 Возвращает OutputObject
```

<a id="sym-332912"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonTest.cpp, строка 89 · function

```
FToolsetJsonSpec,"AI.ToolsetRegistry.ToolsetJsonSpec",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FToolsetJsonSpec)
```

Границы Ctags · строки 89–159

```
93 Объявляет — using namespace UE::ToolsetRegistry::Internal;
94 Объявляет — using namespace UE::ToolsetRegistry::Internal::ToolsetJson;
96 Вызывает It("Filters user visible properties schema", [this]() { TSharedPtr<FJsonObject> ClassSchema = StructToJsonSchema( UToolsetJsonTestObject::StaticClass(), true); if (!TestTrue("TestData", ClassSchema.IsValid())) return; const TSharedPtr<FJsonObject>* Properties = nullptr; if (!(TestTrue("Properties", ClassSchema->TryGetObjectField(TEXT("properties"), Properties)) && Properties)) { return; } TestTrue("Visible", Properties->Get()->HasField(TEXT("visibleProperty"))); TestFalse("Hidden", Properties->Get()->HasField(TEXT("hiddenProperty"))); })
111 Вызывает It("Filters user visible properties data", [this]() { TSharedPtr<FJsonObject> TestData = StructToJsonData( UToolsetJsonTestObject::StaticClass(), NewObject<UToolsetJsonTestObject>(), true); if (!TestTrue("TestData", TestData.IsValid())) return; TestTrue("Visible", TestData->HasField(TEXT("visibleProperty"))); TestFalse("Hidden", TestData->HasField(TEXT("hiddenProperty"))); })
120 Вызывает It(TEXT("Converts ToolCallAsyncResult return value to JSON schema"), [this]() { UFunction* Function = UToolCallAsyncResultReturnPropertyTest::FindTestFunction(); if (!TestTrue(TEXT("Has test function"), Function != nullptr)) return; const TSharedPtr<FJsonObject> Schema = StructToJsonSchema(Function); const TSharedPtr<FJsonObject> ReturnValueSchema = TestHasObjectField( *this, Schema, TEXT("Function schema"), TArray<FString>{ TEXT("outputSchema"), TEXT("properties"), TEXT("returnValue") }); if (!ReturnValueSchema) return; TestEqual( TEXT("Matches expected schema"), JsonToString(ReturnValueSchema.ToSharedRef()), JsonToString(PropertyToJsonSchema(Function->GetReturnProperty()).ToSharedRef())); })
138 Вызывает It(TEXT("Converts ToolCallAsyncResult to JSON"), [this]() { TObjectPtr<UToolCallAsyncResultString> ToolCallAsyncResult = NewObject<UToolCallAsyncResultString>(); ToolCallAsyncResult->SetValue(TEXT("hello world")); FToolsetJsonTest TestIn; TestIn.TestToolCallAsyncResult = ToolCallAsyncResult; UStruct* Struct = FToolsetJsonTest::StaticStruct(); FProperty* Property = Struct->FindPropertyByName(TEXT("TestToolCallAsyncResult")); if (!TestTrue(TEXT("Has property"), Property != nullptr)) return; TSharedPtr<FJsonValue> JsonValue = PropertyToJsonData( Property, &TestIn.TestToolCallAsyncResult); if (!TestTrue(TEXT("Converted return value to JSON"), JsonValue.IsValid())) return; TestEqual( TEXT("Matches value JSON"), JsonToString(JsonValue.ToSharedRef()), ToolCallAsyncResult->GetValueAsJsonString()); })
```

<a id="sym-332913"></a>

## END_DEFINE_SPEC::__anon3fd8b7780202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonTest.cpp, строка 97 · function

```
END_DEFINE_SPEC::__anon3fd8b7780202()
```

Лямбда AST · строки 97–109

```
96 Захват лямбды — [this]
98 Объявляет — TSharedPtr<FJsonObject> ClassSchema = StructToJsonSchema( UToolsetJsonTestObject::StaticClass(), true);
100 Если (!TestTrue("TestData", ClassSchema.IsValid()))
100   Завершает вызов без значения
101 Объявляет — const TSharedPtr<FJsonObject>* Properties = nullptr;
102 Если (!(TestTrue("Properties", ClassSchema->TryGetObjectField(TEXT("properties"), Properties)) && Properties))
105   Завершает вызов без значения
107 Вызывает TestTrue("Visible", Properties->Get()->HasField(TEXT("visibleProperty")))
108 Вызывает TestFalse("Hidden", Properties->Get()->HasField(TEXT("hiddenProperty")))
```

<a id="sym-332914"></a>

## END_DEFINE_SPEC::__anon3fd8b7780302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonTest.cpp, строка 112 · function

```
END_DEFINE_SPEC::__anon3fd8b7780302()
```

Лямбда AST · строки 112–118

```
111 Захват лямбды — [this]
113 Объявляет — TSharedPtr<FJsonObject> TestData = StructToJsonData( UToolsetJsonTestObject::StaticClass(), NewObject<UToolsetJsonTestObject>(), true);
115 Если (!TestTrue("TestData", TestData.IsValid()))
115   Завершает вызов без значения
116 Вызывает TestTrue("Visible", TestData->HasField(TEXT("visibleProperty")))
117 Вызывает TestFalse("Hidden", TestData->HasField(TEXT("hiddenProperty")))
```

<a id="sym-332915"></a>

## END_DEFINE_SPEC::__anon3fd8b7780402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonTest.cpp, строка 121 · function

```
END_DEFINE_SPEC::__anon3fd8b7780402()
```

Лямбда AST · строки 121–136

```
120 Захват лямбды — [this]
122 Объявляет — UFunction* Function = UToolCallAsyncResultReturnPropertyTest::FindTestFunction();
123 Если (!TestTrue(TEXT("Has test function"), Function != nullptr))
123   Завершает вызов без значения
125 Объявляет — const TSharedPtr<FJsonObject> Schema = StructToJsonSchema(Function);
126 Объявляет — const TSharedPtr<FJsonObject> ReturnValueSchema = TestHasObjectField( *this, Schema, TEXT("Function schema"), TArray<FString>{ TEXT("outputSchema"), TEXT("properties"), TEXT("returnValue") });
130 Если (!ReturnValueSchema)
130   Завершает вызов без значения
132 Вызывает TestEqual( TEXT("Matches expected schema"), JsonToString(ReturnValueSchema.ToSharedRef()), JsonToString(PropertyToJsonSchema(Function->GetReturnProperty()).ToSharedRef()))
```

<a id="sym-332916"></a>

## END_DEFINE_SPEC::__anon3fd8b7780502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonTest.cpp, строка 139 · function

```
END_DEFINE_SPEC::__anon3fd8b7780502()
```

Лямбда AST · строки 139–158

```
138 Захват лямбды — [this]
140 Объявляет — TObjectPtr<UToolCallAsyncResultString> ToolCallAsyncResult = NewObject<UToolCallAsyncResultString>();
142 Вызывает ToolCallAsyncResult->SetValue(TEXT("hello world"))
144 Объявляет — FToolsetJsonTest TestIn;
145 Записывает в TestIn.TestToolCallAsyncResult значение ToolCallAsyncResult
146 Объявляет — UStruct* Struct = FToolsetJsonTest::StaticStruct();
147 Объявляет — FProperty* Property = Struct->FindPropertyByName(TEXT("TestToolCallAsyncResult"));
148 Если (!TestTrue(TEXT("Has property"), Property != nullptr))
148   Завершает вызов без значения
150 Объявляет — TSharedPtr<FJsonValue> JsonValue = PropertyToJsonData( Property, &TestIn.TestToolCallAsyncResult);
152 Если (!TestTrue(TEXT("Converted return value to JSON"), JsonValue.IsValid()))
152   Завершает вызов без значения
154 Вызывает TestEqual( TEXT("Matches value JSON"), JsonToString(JsonValue.ToSharedRef()), ToolCallAsyncResult->GetValueAsJsonString())
```

<a id="sym-332917"></a>

## UToolsetContainerTestObject::ResetNotifications

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonTest.h, строка 155 · function

```
void UToolsetContainerTestObject::ResetNotifications()
```

Передаёт управление RecordedNotifications.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 155–155

```
155 Вызывает RecordedNotifications.Reset()
```

<a id="sym-332918"></a>

## UToolsetContainerTestObject::PostEditChangeChainProperty

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetJsonTest.h, строка 157 · prototype

```
void UToolsetContainerTestObject::PostEditChangeChainProperty(FPropertyChangedChainEvent & Event)
```

[Разбор связанной реализации](symbols-0333.md#sym-332910)

<a id="sym-332919"></a>

## __anon43a3d3130111::CreateTransientTestBlueprint

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 37 · function

```
UBlueprint * __anon43a3d3130111::CreateTransientTestBlueprint(const TCHAR * NamePrefix)
```

AST · строки 37–43

```
39 Объявляет — const FName UniqueName = MakeUniqueObjectName(GetTransientPackage(), UBlueprint::StaticClass(), NamePrefix);
41 Возвращает FKismetEditorUtilities::CreateBlueprint( UObject::StaticClass(), GetTransientPackage(), UniqueName, BPTYPE_Normal)
```

<a id="sym-332920"></a>

## END_DEFINE_SPEC

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 48 · function

```
FToolsetLibrarySpec,"AI.ToolsetRegistry.ToolsetLibrarySpec",EAutomationTestFlags::EditorContext|EAutomationTestFlags::EngineFilter END_DEFINE_SPEC(FToolsetLibrarySpec)
```

Границы Ctags с фрагментами · строки 48–1761

```
52 Объявляет — using namespace UE::ToolsetRegistry;
53 Объявляет — using namespace UE::ToolsetRegistry::Internal;
55 Вызывает Describe(TEXT("ListStructProperties"), [this]() { It(TEXT("generates schema from properties."), [this]() { FString PropertiesJson = UToolsetLibrary::ListStructProperties( UToolsetJsonTestObject::StaticClass()); TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson); TestTrue("Schema", JsonObject.IsValid()); if (!JsonObject.IsValid()) { return; } TestTrue("Schema", JsonObject->HasField(TEXT("visibleProperty"))); TestFalse("Schema", JsonObject->HasField(TEXT("hiddenProperty"))); }); It(TEXT("raises error with destroyed struct."), [this]() { UUserDefinedStruct* Struct = NewObject<UUserDefinedStruct>(GetTransientPackage()); const FString StructPath = Struct->GetPathName(); Struct->MarkAsGarbage(); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, Struct]() { TestTrue(TEXT("No properties"), UToolsetLibrary::ListStructProperties(Struct).IsEmpty()); }); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Reports the struct as destroyed"), Exception.Contains(TEXT("has been destroyed"))); TestTrue(TEXT("Names the struct"), Exception.Contains(StructPath)); }); })
89 Вызывает Describe(TEXT("GetObjectProperties"), [this]() { It(TEXT("gets values from properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TestObject->VisibleProperty = true; FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, TArray<FName>({ FName("visibleProperty") })); TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson); TestTrue("Schema", JsonObject.IsValid()); if (!JsonObject.IsValid()) { return; } bool IsVisible = false; TestTrue("GetProp", JsonObject->TryGetBoolField(TEXT("visibleProperty"), IsVisible)); TestTrue("GetProp", IsVisible); }); It(TEXT("raises error with null object."), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this]() { FString PropertiesJson = UToolsetLibrary::GetObjectProperties( nullptr, TArray<FName>()); TestTrue(TEXT("No properties"), PropertiesJson.IsEmpty()); }); TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT("")); }); It(TEXT("raises error with destroyed object."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); const FString ObjectPath = TestObject->GetPathName(); TestObject->MarkAsGarbage(); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, TestObject]() { FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, TArray<FName>({ FName("visibleProperty") })); TestTrue(TEXT("No properties"), PropertiesJson.IsEmpty()); }); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Reports the object as destroyed"), Exception.Contains(TEXT("has been destroyed"))); TestTrue(TEXT("Names the object"), Exception.Contains(ObjectPath)); }); It(TEXT("omits missing properties from result."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TestObject->VisibleProperty = true; FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, { FName("visibleProperty"), FName("doesNotExist") }); TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson); TestTrue("Accessible property is present", JsonObject->HasField(TEXT("visibleProperty"))); TestFalse("Missing property is absent", JsonObject->HasField(TEXT("doesNotExist"))); }); It(TEXT("omits access-protected properties from result."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TestObject->VisibleProperty = true; FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, { FName("visibleProperty"), FName("hiddenProperty") }); TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson); TestTrue("Accessible property is present", JsonObject->HasField(TEXT("visibleProperty"))); TestFalse("Protected property is absent", JsonObject->HasField(TEXT("hiddenProperty"))); }); })
162 Вызывает Describe(TEXT("SetObjectProperties"), [this]() { // Helper lambda: build a JSON string with one array field. auto ArrayJson = [](const FString& FieldName, TArray<int32> Values) -> FString { TArray<TSharedPtr<FJsonValue>> Items; for (int32 V : Values) { Items.Add(MakeShared<FJsonValueNumber>(V)); } TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(FieldName, Items); return UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()); }; // --------------------------------------------------------------------- // Basic property setting // --------------------------------------------------------------------- It(TEXT("sets values on properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TestFalse("SetProp", TestObject->VisibleProperty); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); FString PropertiesJson = JsonToString(JsonObject.ToSharedRef()); TestTrue("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, PropertiesJson)); TestTrue("SetProp", TestObject->VisibleProperty); }); It(TEXT("returns false when setting values on non-existent properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("doesNotExist"), true); FString PropertiesJson = JsonToString(JsonObject.ToSharedRef()); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, PropertiesJson)); }); It(TEXT("returns false when the object has been destroyed."), [this]() { // A destroyed object is still reachable through a pointer or an object path until it is // collected, and writing to one runs PostEditChange against it. UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); const FString ObjectPath = TestObject->GetPathName(); TestObject->MarkAsGarbage(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, TestObject, JsonObject]() { TestFalse("SetProp", UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); }); TestFalse("Property not modified", TestObject->VisibleProperty); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Reports the object as destroyed"), Exception.Contains(TEXT("has been destroyed"))); TestTrue(TEXT("Names the object"), Exception.Contains(ObjectPath)); }); It(TEXT("returns false when setting access-protected properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("hiddenProperty"), true); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef()))); TestFalse("Property not modified", TestObject->HiddenProperty); }); It(TEXT("returns false when setting read-only properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("readOnlyProperty"), true); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef()))); TestFalse("Property not modified", TestObject->ReadOnlyProperty); }); It(TEXT("returns false when setting defaults-only properties on instances."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("defaultsOnlyProperty"), true); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef()))); TestFalse("Property not modified", TestObject->DefaultsOnlyProperty); }); It(TEXT("returns false when property value cannot be deserialized."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetStringField(TEXT("structProperty"), TEXT("not-a-vector")); // ToolsetJson now wraps the FJsonObjectConverter calls in a LogJson verbosity // override, so the generic "Unable to import" log no longer fires when a // converter fails. The only user-visible signal for this case is now the // top-level "could not be set" script error and the false return value - // both are asserted below. FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse("SetProp", UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); }); TestEqual("Property not modified", TestObject->StructProperty, FVector::ZeroVector); TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT("")); TestTrue(TEXT("Error mentions the failing property"), ExceptionHandler.GetException().Contains(TEXT("structProperty"))); }); It(TEXT("returns false when setting instance-only properties on templates."), [this]() { UToolsetJsonTestObject* TestObject = UToolsetJsonTestObject::StaticClass()->GetDefaultObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("instanceOnlyProperty"), true); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef()))); TestFalse("Property not modified", TestObject->InstanceOnlyProperty); }); // --------------------------------------------------------------------- // Nested struct key validation: ImportStructFieldsWithNotify previously // `continue`d past unknown JSON keys, causing typos like "shake_class" vs // "ShakeClass" to silently succeed. The fix accumulates unmatched keys // in FPropertyImportContext::OutUnmatchedKeys and surfaces them through // the same InaccessibleProperties error path as top-level mismatches. // --------------------------------------------------------------------- It(TEXT("returns false and reports nested unknown keys when struct contains a misspelled field."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->StructProp.Name = TEXT("original"); // "name" matches FToolsetLibraryTestStruct::Name; "doesNotExist" is bogus. // At least one matching field is required for ImportStructFieldsWithNotify to // descend (otherwise the struct falls through to ValueSet as a custom-format opt-in). TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>(); Inner->SetStringField(TEXT("name"), TEXT("updated")); Inner->SetStringField(TEXT("doesNotExist"), TEXT("ignored")); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structProp"), Inner); AddExpectedErrorPlain(TEXT("structProp.doesNotExist"), EAutomationExpectedErrorFlags::Contains, 1); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); }); TestTrue(TEXT("Raised error mentions nested key"), ExceptionHandler.GetException().Contains(TEXT("structProp.doesNotExist"))); // Matching field still applied — partial-update semantics, with the // failure reported via the bool return so callers can react. TestEqual(TEXT("Matching field applied"), Obj->StructProp.Name, FString(TEXT("updated"))); }); It(TEXT("returns true when struct contains only known fields."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>(); Inner->SetStringField(TEXT("name"), TEXT("new name")); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structProp"), Inner); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Name set"), Obj->StructProp.Name, FString(TEXT("new name"))); }); It(TEXT("reports multiple unknown keys within the same nested struct."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); // "name" matches; "bogusOne" and "bogusTwo" do not. TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>(); Inner->SetStringField(TEXT("name"), TEXT("ok")); Inner->SetStringField(TEXT("bogusOne"), TEXT("nope")); Inner->SetStringField(TEXT("bogusTwo"), TEXT("nope")); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structProp"), Inner); AddExpectedErrorPlain(TEXT("StructProp.bogusOne"), EAutomationExpectedErrorFlags::Contains, 1); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); }); TestTrue(TEXT("Error mentions first unknown key"), ExceptionHandler.GetException().Contains(TEXT("StructProp.bogusOne"))); TestTrue(TEXT("Error mentions second unknown key"), ExceptionHandler.GetException().Contains(TEXT("StructProp.bogusTwo"))); TestEqual(TEXT("Matching field still applied"), Obj->StructProp.Name, FString(TEXT("ok"))); }); It(TEXT("reports unknown keys with array element index in the dotted path."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->OuterArray.AddDefaulted(); Obj->OuterArray[0].InnerItems = {1, 2, 3}; // Same array length so element-recursion path runs (no size change); element [0] // is a struct whose JSON contains both a matching key and an unknown key. TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>(); ElemJson->SetArrayField(TEXT("innerItems"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3) }); ElemJson->SetStringField(TEXT("notARealField"), TEXT("ignored")); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(TEXT("outerArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(ElemJson) }); AddExpectedErrorPlain(TEXT("OuterArray[0].notARealField"), EAutomationExpectedErrorFlags::Contains, 1); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); }); TestTrue(TEXT("Dotted path includes container index"), ExceptionHandler.GetException().Contains(TEXT("OuterArray[0].notARealField"))); }); It(TEXT("reports unknown keys inside map value structs."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); FToolsetLibraryInnerStruct Existing; Existing.InnerItems = {1, 2, 3}; Obj->StructMap.Add(TEXT("A"), Existing); // Keep key "A" with unchanged InnerItems so we go through the element-recursion // path rather than triggering an ambiguous mixed-change rejection. TSharedPtr<FJsonObject> ValueJson = MakeShared<FJsonObject>(); ValueJson->SetArrayField(TEXT("innerItems"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3) }); ValueJson->SetStringField(TEXT("misspelled"), TEXT("ignored")); TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetObjectField(TEXT("A"), ValueJson); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structMap"), MapJson); // Tightened assertion: verify the full dotted path "StructMap[A].misspelled" // — not just that StructMap and misspelled appear somewhere. The map key "A" // must surface between brackets (M1 fix); a bare logical iteration index would // have been meaningless to the caller. AddExpectedErrorPlain(TEXT("StructMap[A].misspelled"), EAutomationExpectedErrorFlags::Contains, 1); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); }); TestTrue(TEXT("Dotted path includes map key in brackets and the unmatched key"), ExceptionHandler.GetException().Contains(TEXT("StructMap[A].misspelled"))); }); It(TEXT("reports unknown keys two levels deep with full dotted path."), [this]() { // Verify the path builder accumulates correctly across two struct descents: // path should be "NestedStruct.Inner.bogusKey", not "Inner.bogusKey" or // "NestedStruct.bogusKey". Also verifies that field names appearing at multiple // levels ("name" exists on both outer and inner) don't collide in the path.
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();

			TSharedPtr<FJsonObject> InnerJson = MakeShared<FJsonObject>();
			InnerJson->SetStringField(TEXT("name"), TEXT("inner name"));
			InnerJson->SetStringField(TEXT("bogusKey"), TEXT("nope"));

			TSharedPtr<FJsonObject> OuterJson = MakeShared<FJsonObject>();
			OuterJson->SetStringField(TEXT("name"), TEXT("outer name"));
			OuterJson->SetObjectField(TEXT("inner"), InnerJson);

			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("nestedStruct"), OuterJson);

			AddExpectedErrorPlain(TEXT("NestedStruct.Inner.bogusKey"),
				EAutomationExpectedErrorFlags::Contains, 1);
			FToolCallExceptionHandler ExceptionHandler;
			ExceptionHandler.CaptureErrorsIn([&]()
			{
				TestFalse(TEXT("Set reports failure"),
					UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef())));
			});
			TestTrue(TEXT("Full dotted path"),
				ExceptionHandler.GetException().Contains(TEXT("NestedStruct.Inner.bogusKey")));
			TestEqual(TEXT("Outer name applied"),
				Obj->NestedStruct.Name, FString(TEXT("outer name")));
			TestEqual(TEXT("Inner name applied"),
				Obj->NestedStruct.Inner.Name, FString(TEXT("inner name")));
		});

		It(TEXT("does not leak the GConverterRejectedInput thread-local across calls."), [this]()
		{
			// Direct exercise of the FRejectionScope RAII guard: a call that triggers our
			// ReferenceConverter to reject (sets GConverterRejectedInput=true mid-call, which
			// the outer wrapper reads, then the RAII dtor must restore the saved prior value
			// — otherwise the next call's wrapper would observe a stale true and incorrectly // fail valid input). Sequence: reject → accept → reject. UToolsetContainerTestObject* ObjA = NewObject<UToolsetContainerTestObject>(); UToolsetContainerTestObject* ObjB = NewObject<UToolsetContainerTestObject>(); // Bad: a bare UObject reference path that doesn't resolve to anything. Goes through
			// ReferenceConverter's "Object is not valid" rejection branch, which raises a script // error and returns false — translating into GConverterRejectedInput = true inside // our CustomImport callback. TSharedPtr<FJsonObject> BadRef = MakeShared<FJsonObject>(); BadRef->SetStringField(TEXT("refPath"), TEXT("/Game/NotAValid.Class")); TSharedPtr<FJsonObject> BadRoot = MakeShared<FJsonObject>(); BadRoot->SetObjectField(TEXT("refObj"), BadRef); // Good: a path that resolves to an actual UObject (any loaded UClass works since // UClass IS-A UObject and the property has no specific subclass constraint). TSharedPtr<FJsonObject> GoodRef = MakeShared<FJsonObject>(); GoodRef->SetStringField(TEXT("refPath"), UToolsetContainerTestObject::StaticClass()->GetPathName()); TSharedPtr<FJsonObject> GoodRoot = MakeShared<FJsonObject>(); GoodRoot->SetObjectField(TEXT("refObj"), GoodRef); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("First rejecting call returns false"), UToolsetLibrary::SetObjectProperties(ObjA, JsonToString(BadRoot.ToSharedRef()))); TestTrue(TEXT("Subsequent valid call is not poisoned by prior rejection"), UToolsetLibrary::SetObjectProperties(ObjB, JsonToString(GoodRoot.ToSharedRef()))); TestNotNull(TEXT("Valid call set the property"), ObjB->RefObj.Get()); TestFalse(TEXT("Second rejecting call still rejects"), UToolsetLibrary::SetObjectProperties(ObjA, JsonToString(BadRoot.ToSharedRef()))); }); }); It(TEXT("falls through to ValueSet for struct JSON with no matching field properties."), [this]() { // Safety guard in ImportPropertyWithNotify: when a struct's JSON contains zero keys
			// that resolve to FProperty fields, we treat it as a custom-format opt-in and emit a
			// single ValueSet for the whole struct (letting FJsonObjectConverter handle it). This
			// covers IJsonObjectStructConverter-style structs and types like FInstancedStruct
			// without us having to enumerate them. The all-unknown JSON here exercises that path:
			// no FProperty matches, so no per-field events are emitted and no unmatched-key
			// errors are surfaced.
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->StructProp.Name = TEXT("original");
			Obj->StructProp.Items = {1, 2, 3};

			TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>();
			Inner->SetStringField(TEXT("nothing"), TEXT("matches"));
			Inner->SetStringField(TEXT("anywhere"), TEXT("either"));

			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("structProp"), Inner);

			// JsonObjectConverter will discard this since none of the keys map to a UPROPERTY,
			// but the call should succeed (no rejection, no unmatched-key errors).
			TestTrue(TEXT("Set succeeded (struct fell through to ValueSet)"),
				UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef())));
			TestEqual(TEXT("Name unchanged (no field matched)"),
				Obj->StructProp.Name, FString(TEXT("original")));
			TestEqual(TEXT("Items unchanged (no field matched)"),
				Obj->StructProp.Items, TArray<int32>{1, 2, 3});
		});

		// ---------------------------------------------------------------------
		// TArray container notifications
		// ---------------------------------------------------------------------

		It(TEXT("emits ArrayAdd when appending to an array."), [this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4})));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4});
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntArray")));
			TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 3);
		});

		It(TEXT("emits ArrayAdd with correct index when inserting mid-array."), [this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 3};

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3})));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3});
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 1);
		});

		It(TEXT("emits ArrayRemove with correct index."), [this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 3})));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 3});
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayRemove);
			TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 1);
		});

		It(TEXT("emits ArrayClear when array is emptied."), [this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {})));

			TestTrue(TEXT("Array empty"), Obj->IntArray.IsEmpty());
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayClear);
		});

		It(TEXT("emits ValueSet with element index when an array element changes."),
			[this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 99, 3})));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 99, 3});
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ValueSet);
			TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 1);
		});

		It(TEXT("emits no notifications when array contents are unchanged."),
			[this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3})));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3});
			TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0);
		});

		It(TEXT("emits N ArrayAdd notifications when appending multiple elements."),
			[this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1};

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3})));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3});
			if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return;

			TestEqual(TEXT("First ChangeType"), Obj->RecordedNotifications[0].ChangeType,
				EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("First index"), Obj->RecordedNotifications[0].ElementIndices.FindRef(TEXT("IntArray")), 1);
			TestEqual(TEXT("Second ChangeType"), Obj->RecordedNotifications[1].ChangeType,
				EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("Second index"), Obj->RecordedNotifications[1].ElementIndices.FindRef(TEXT("IntArray")), 2);
		});

		It(TEXT("emits N ArrayAdd notifications when inserting multiple elements mid-array."),
			[this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 4};

			// Insert 2 and 3 between 1 and 4.
			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4})));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4});
			if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return;

			TestEqual(TEXT("First ChangeType"), Obj->RecordedNotifications[0].ChangeType,
				EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("First index"), Obj->RecordedNotifications[0].ElementIndices.FindRef(TEXT("IntArray")), 1);
			TestEqual(TEXT("Second ChangeType"), Obj->RecordedNotifications[1].ChangeType,
				EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("Second index"), Obj->RecordedNotifications[1].ElementIndices.FindRef(TEXT("IntArray")), 2);
		});

		It(TEXT("emits N ArrayRemove notifications when removing multiple elements."),
			[this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3, 4};

			// Remove 2 and 3.
			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 4})));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 4});
			if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return;

			// Removes are processed right to left (highest old index first) so lower indices
			// are never shifted by earlier removals: old[2]=3 removed first, then old[1]=2.
			TestEqual(TEXT("First ChangeType"), Obj->RecordedNotifications[0].ChangeType,
				EPropertyChangeType::ArrayRemove);
			TestEqual(TEXT("First index"), Obj->RecordedNotifications[0].ElementIndices.FindRef(TEXT("IntArray")), 2);
			TestEqual(TEXT("Second ChangeType"), Obj->RecordedNotifications[1].ChangeType,
				EPropertyChangeType::ArrayRemove);
			TestEqual(TEXT("Second index"), Obj->RecordedNotifications[1].ElementIndices.FindRef(TEXT("IntArray")), 1);
		});

		It(TEXT("rejects mixed changes alongside multi-element size increase."),
			[this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			// Size increases by 2 but element 2 was also changed to 99 — old array is not a
			// subsequence of the new array, so this is not a pure add.
			FToolCallExceptionHandler ExceptionHandler;
			ExceptionHandler.CaptureErrorsIn([&]()
			{
				TestFalse(TEXT("Set rejected"),
					UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 99, 3, 4, 5})));
			});

			TestEqual(TEXT("Array unchanged"), Obj->IntArray, TArray<int32>{1, 2, 3});
			TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("insertion points are ambiguous")));
		});

		It(TEXT("rejects ambiguous array add."), [this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2};

			// Size increases by 1 but both existing elements also changed — insertion is ambiguous.
			FToolCallExceptionHandler ExceptionHandler;
			ExceptionHandler.CaptureErrorsIn([&]()
			{
				TestFalse(TEXT("Set rejected"),
					UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {9, 2, 9})));
			});

			TestEqual(TEXT("Array unchanged"), Obj->IntArray, TArray<int32>{1, 2});
			TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0);
			TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("insertion points are ambiguous")));
		});

		It(TEXT("rejects ambiguous array remove."), [this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			// Size decreases by 1 but a remaining element also changed — removed index is ambiguous.
			FToolCallExceptionHandler ExceptionHandler;
			ExceptionHandler.CaptureErrorsIn([&]()
			{
				TestFalse(TEXT("Set rejected"),
					UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {9, 3})));
			});

			TestEqual(TEXT("Array unchanged"), Obj->IntArray, TArray<int32>{1, 2, 3});
			TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0);
			TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("removed elements are ambiguous")));
		});

		// ---------------------------------------------------------------------
		// TMap container notifications
		// ---------------------------------------------------------------------

		It(TEXT("rejects mixed map change (adds and removes in same operation)."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);
			Obj->IntMap.Add(TEXT("B"), 2);

			// Remove "B" and add "C" at the same time — ambiguous mixed change.
			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetNumberField(TEXT("A"), 1);
			MapJson->SetNumberField(TEXT("C"), 3);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MapJson);

			FToolCallExceptionHandler ExceptionHandler;
			ExceptionHandler.CaptureErrorsIn([&]()
			{
				TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(
					Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));
			});

			TestEqual(TEXT("Map unchanged"), Obj->IntMap.Num(), 2);
			TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0);
			TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("ambiguous")));
		});

		It(TEXT("rejects map add when keys are also being removed (non-zero delta)."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);
			Obj->IntMap.Add(TEXT("B"), 2);

			// Delta = +1, but B removed and C+D added — mixed change.
			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetNumberField(TEXT("A"), 1);
			MapJson->SetNumberField(TEXT("C"), 3);
			MapJson->SetNumberField(TEXT("D"), 4);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MapJson);

			FToolCallExceptionHandler ExceptionHandler;
			ExceptionHandler.CaptureErrorsIn([&]()
			{
				TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(
					Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));
			});

			TestEqual(TEXT("Map unchanged"), Obj->IntMap.Num(), 2);
			TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0);
			TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("keys removed alongside")));
		});

		It(TEXT("rejects map remove when keys are also being added (non-zero delta)."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);
			Obj->IntMap.Add(TEXT("B"), 2);
			Obj->IntMap.Add(TEXT("C"), 3);

			// Delta = -1, but B+C removed and D added — mixed change.
			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetNumberField(TEXT("A"), 1);
			MapJson->SetNumberField(TEXT("D"), 4);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MapJson);

			FToolCallExceptionHandler ExceptionHandler;
			ExceptionHandler.CaptureErrorsIn([&]()
			{
				TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(
					Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));
			});

			TestEqual(TEXT("Map unchanged"), Obj->IntMap.Num(), 3);
			TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0);
			TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("keys added alongside")));
		});

		It(TEXT("emits N ArrayAdd notifications when adding multiple map entries."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);

			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetNumberField(TEXT("A"), 1);
			MapJson->SetNumberField(TEXT("B"), 2);
			MapJson->SetNumberField(TEXT("C"), 3);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MapJson);

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 3);
			TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2);
			for (const FRecordedChangeEvent& Evt : Obj->RecordedNotifications)
			{
				TestEqual(TEXT("ChangeType ArrayAdd"), Evt.ChangeType, EPropertyChangeType::ArrayAdd);
				TestTrue(TEXT("LogicalIndex present"), Evt.ElementIndices.Contains(TEXT("IntMap")));
			}
		});

		It(TEXT("emits N ArrayRemove notifications when removing multiple map entries."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);
			Obj->IntMap.Add(TEXT("B"), 2);
			Obj->IntMap.Add(TEXT("C"), 3);

			// Remove "B" and "C", keeping only "A".
			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetNumberField(TEXT("A"), 1);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MapJson);

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 1);
			TestTrue(TEXT("A kept"), Obj->IntMap.Contains(TEXT("A")));
			TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2);
			for (const FRecordedChangeEvent& Evt : Obj->RecordedNotifications)
			{
				TestEqual(TEXT("ChangeType ArrayRemove"), Evt.ChangeType, EPropertyChangeType::ArrayRemove);
				TestTrue(TEXT("LogicalIndex present"), Evt.ElementIndices.Contains(TEXT("IntMap")));
			}
		});

		It(TEXT("emits ValueSet for kept keys with changed values (same-size map)."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);
			Obj->IntMap.Add(TEXT("B"), 2);

			// Change only "A"'s value. "B" stays the same. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 99); MapJson->SetNumberField(TEXT("B"), 2); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99); TestEqual(TEXT("B unchanged"), Obj->IntMap[TEXT("B")], 2); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType ValueSet"), Evt.ChangeType, EPropertyChangeType::ValueSet); TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntMap"))); TestTrue(TEXT("LogicalIndex present"), Evt.ElementIndices.Contains(TEXT("IntMap"))); }); It(TEXT("emits ValueSet for kept keys plus ArrayAdd for new keys."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); // Change "A"'s value AND add "C" in the same call.
			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetNumberField(TEXT("A"), 99);
			MapJson->SetNumberField(TEXT("B"), 2);
			MapJson->SetNumberField(TEXT("C"), 3);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MapJson);

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99);
			TestEqual(TEXT("C added"), Obj->IntMap[TEXT("C")], 3);
			if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return;

			const FRecordedChangeEvent* ValueSetEvt = Obj->RecordedNotifications.FindByPredicate(
				[](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ValueSet; });
			const FRecordedChangeEvent* AddEvt = Obj->RecordedNotifications.FindByPredicate(
				[](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ArrayAdd; });
			TestNotNull(TEXT("ValueSet for kept-key A"), ValueSetEvt);
			TestNotNull(TEXT("ArrayAdd for new key C"), AddEvt);
		});

		It(TEXT("emits multiple ValueSets for kept keys plus multiple ArrayAdds for new keys."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);
			Obj->IntMap.Add(TEXT("B"), 2);

			// Change both A and B values AND add C and D in the same call.
			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetNumberField(TEXT("A"), 99);
			MapJson->SetNumberField(TEXT("B"), 88);
			MapJson->SetNumberField(TEXT("C"), 3);
			MapJson->SetNumberField(TEXT("D"), 4);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MapJson);

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 4);
			TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99);
			TestEqual(TEXT("B updated"), Obj->IntMap[TEXT("B")], 88);
			TestEqual(TEXT("C added"), Obj->IntMap[TEXT("C")], 3);
			TestEqual(TEXT("D added"), Obj->IntMap[TEXT("D")], 4);
			if (!TestEqual(TEXT("Four notifications"), Obj->RecordedNotifications.Num(), 4)) return;

			int32 ValueSetCount = 0;
			int32 ArrayAddCount = 0;
			for (const FRecordedChangeEvent& Evt : Obj->RecordedNotifications)
			{
				TestTrue(TEXT("Has IntMap logical index"), Evt.ElementIndices.Contains(TEXT("IntMap")));
				if (Evt.ChangeType == EPropertyChangeType::ValueSet)
				{
					++ValueSetCount;
				}
				else if (Evt.ChangeType == EPropertyChangeType::ArrayAdd)
				{
					++ArrayAddCount;
				}
			}
			TestEqual(TEXT("Two ValueSets (kept keys A,B)"), ValueSetCount, 2);
			TestEqual(TEXT("Two ArrayAdds (new keys C,D)"), ArrayAddCount, 2);
		});

		It(TEXT("emits ArrayRemove for removed keys plus ValueSet for remaining keys."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);
			Obj->IntMap.Add(TEXT("B"), 2);
			Obj->IntMap.Add(TEXT("C"), 3);

			// Remove "C" AND change "A"'s value. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 99); MapJson->SetNumberField(TEXT("B"), 2); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 2); TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99); TestFalse(TEXT("C removed"), Obj->IntMap.Contains(TEXT("C"))); if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return; const FRecordedChangeEvent* RemoveEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ArrayRemove; }); const FRecordedChangeEvent* ValueSetEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ValueSet; }); TestNotNull(TEXT("ArrayRemove for removed key C"), RemoveEvt); TestNotNull(TEXT("ValueSet for kept-key A"), ValueSetEvt); }); It(TEXT("recurses into struct-valued map entries for kept keys."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); FToolsetLibraryInnerStruct A; A.InnerItems = {1, 2, 3}; Obj->StructMap.Add(TEXT("A"), A); // Same key, but its struct's InnerItems grows: {1,2,3} → {1,2,3,4}.
			TSharedPtr<FJsonObject> StructJson = MakeShared<FJsonObject>();
			StructJson->SetArrayField(TEXT("innerItems"), TArray<TSharedPtr<FJsonValue>>{
				MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2),
				MakeShared<FJsonValueNumber>(3), MakeShared<FJsonValueNumber>(4) });
			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetObjectField(TEXT("A"), StructJson);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("structMap"), MapJson);

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestEqual(TEXT("InnerItems grew"), Obj->StructMap[TEXT("A")].InnerItems.Num(), 4);
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType ArrayAdd"), Evt.ChangeType, EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("InnerItems")));
			TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("StructMap")));
			TestTrue(TEXT("StructMap index present"), Evt.ElementIndices.Contains(TEXT("StructMap")));
			TestEqual(TEXT("InnerItems insertion idx"), Evt.ElementIndices.FindRef(TEXT("InnerItems")), 3);
		});

		It(TEXT("emits per-field events for struct sibling properties."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->StructProp.Name = TEXT("");
			Obj->StructProp.Items = {1, 2, 3};

			TArray<TSharedPtr<FJsonValue>> NewItems = {
				MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2),
				MakeShared<FJsonValueNumber>(3), MakeShared<FJsonValueNumber>(4) };
			TSharedPtr<FJsonObject> StructJson = MakeShared<FJsonObject>();
			StructJson->SetStringField(TEXT("name"), TEXT("hello"));
			StructJson->SetArrayField(TEXT("items"), NewItems);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("structProp"), StructJson);

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestEqual(TEXT("Name set"), Obj->StructProp.Name, FString(TEXT("hello")));
			TestEqual(TEXT("Items size"), Obj->StructProp.Items.Num(), 4);
			TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2);

			// Events may arrive in any order (TMap iteration is unordered); find by property name.
			const FRecordedChangeEvent* NameEvt = Obj->RecordedNotifications.FindByPredicate(
				[](const FRecordedChangeEvent& E){ return E.ActivePropertyName == TEXT("Name"); });
			const FRecordedChangeEvent* ItemsEvt = Obj->RecordedNotifications.FindByPredicate(
				[](const FRecordedChangeEvent& E){ return E.ActivePropertyName == TEXT("Items"); });

			if (TestNotNull(TEXT("Name event"), NameEvt))
			{
				TestEqual(TEXT("Name ChangeType"), NameEvt->ChangeType, EPropertyChangeType::ValueSet);
				TestEqual(TEXT("Name MemberProperty"), NameEvt->MemberPropertyName, FString(TEXT("StructProp")));
			}
			if (TestNotNull(TEXT("Items event"), ItemsEvt))
			{
				TestEqual(TEXT("Items ChangeType"), ItemsEvt->ChangeType, EPropertyChangeType::ArrayAdd);
				TestEqual(TEXT("Items MemberProperty"), ItemsEvt->MemberPropertyName, FString(TEXT("StructProp")));
				TestEqual(TEXT("Items index"), ItemsEvt->ElementIndices.FindRef(TEXT("Items")), 3);
			}
		});

		It(TEXT("emits ArrayAdd with logical index when adding a map entry."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			// Start from empty so we know the added entry will be at logical index 0.

			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetNumberField(TEXT("OnlyKey"), 42);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MapJson);

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestTrue(TEXT("Map entry present"), Obj->IntMap.Contains(TEXT("OnlyKey")));
			TestEqual(TEXT("Map value"), Obj->IntMap[TEXT("OnlyKey")], 42);
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntMap")));
			TestEqual(TEXT("LogicalIndex"), Evt.ElementIndices.FindRef(TEXT("IntMap")), 0);
		});

		It(TEXT("emits ArrayRemove with logical index when removing a map entry."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);
			Obj->IntMap.Add(TEXT("B"), 2);

			// Remove "B" by importing a map with only "A".
			TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
			MapJson->SetNumberField(TEXT("A"), 1);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MapJson);

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestFalse(TEXT("B removed"), Obj->IntMap.Contains(TEXT("B")));
			TestTrue(TEXT("A kept"), Obj->IntMap.Contains(TEXT("A")));
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayRemove);
			TestTrue(TEXT("LogicalIndex valid"), Evt.ElementIndices.Contains(TEXT("IntMap")));
		});

		It(TEXT("emits ArrayClear when a map is emptied."), [this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntMap.Add(TEXT("A"), 1);
			Obj->IntMap.Add(TEXT("B"), 2);

			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("intMap"), MakeShared<FJsonObject>());

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestTrue(TEXT("Map empty"), Obj->IntMap.IsEmpty());
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			TestEqual(TEXT("ChangeType"),
				Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayClear);
		});

		It(TEXT("emits ArrayAdd with outer and inner indices for nested containers."),
			[this]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->OuterArray.AddDefaulted();
			Obj->OuterArray[0].InnerItems = {1, 2, 3};

			TArray<TSharedPtr<FJsonValue>> InnerItems = {
				MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2),
				MakeShared<FJsonValueNumber>(3), MakeShared<FJsonValueNumber>(4) };
			TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>();
			ElemJson->SetArrayField(TEXT("innerItems"), InnerItems);
			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetArrayField(TEXT("outerArray"),
				TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(ElemJson) });

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestEqual(TEXT("InnerItems size"), Obj->OuterArray[0].InnerItems.Num(), 4);
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("InnerItems")));
			TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("OuterArray")));
			TestEqual(TEXT("OuterArray index"), Evt.ElementIndices.FindRef(TEXT("OuterArray")), 0);
			TestEqual(TEXT("InnerItems index"), Evt.ElementIndices.FindRef(TEXT("InnerItems")), 3);
		});

		// ---------------------------------------------------------------------
		// TSet container (routes through the array path)
		// ---------------------------------------------------------------------

		It(TEXT("emits ArrayAdd when appending to a TSet."), [this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntSet.Append({1, 2, 3});

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intSet"), {1, 2, 3, 4})));

			TestTrue(TEXT("Set contains 4"), Obj->IntSet.Contains(4));
			TestEqual(TEXT("Set size"), Obj->IntSet.Num(), 4);
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd);
			TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntSet")));
		});

		It(TEXT("emits ArrayRemove when removing from a TSet."), [this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntSet.Append({1, 2, 3});

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intSet"), {1, 3})));

			TestFalse(TEXT("2 removed"), Obj->IntSet.Contains(2));
			TestEqual(TEXT("Set size"), Obj->IntSet.Num(), 2);
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;

			const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
			TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayRemove);
			TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntSet")));
		});

		It(TEXT("emits ArrayClear when a TSet is emptied."), [this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntSet.Append({1, 2, 3});

			TestTrue(TEXT("Set succeeded"),
				UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intSet"), {})));

			TestTrue(TEXT("Set empty"), Obj->IntSet.IsEmpty());
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;
			TestEqual(TEXT("ChangeType"),
				Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayClear);
		});

		// ---------------------------------------------------------------------
		// EBypassContainerCheck parameter
		// ---------------------------------------------------------------------

		It(TEXT("emits a single ValueSet for an array resize when BypassContainerCheck is Yes."),
			[this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			TArray<FName> SetNames;
			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4}), SetNames, EBypassContainerCheck::Yes));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4});
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;
			TestEqual(TEXT("ChangeType"),
				Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ValueSet);
		});

		It(TEXT("emits a single ValueSet for an array shrink when BypassContainerCheck is Yes."),
			[this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			TArray<FName> SetNames;
			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, ArrayJson(TEXT("intArray"), {1}), SetNames, EBypassContainerCheck::Yes));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1});
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;
			TestEqual(TEXT("ChangeType"),
				Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ValueSet);
		});

		It(TEXT("preserves container diff behavior when BypassContainerCheck is No."),
			[this, ArrayJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
			Obj->IntArray = {1, 2, 3};

			TArray<FName> SetNames;
			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4}), SetNames, EBypassContainerCheck::No));

			TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4});
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;
			TestEqual(TEXT("ChangeType"),
				Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayAdd);
		});

		// ---------------------------------------------------------------------
		// Struct properties whose ToolsetJson serialization is owned by a
		// registered FToolsetJsonConverter. Field-by-field recursion is wrong
		// for these — the JSON keys don't map to the struct's FProperty layout,
		// so the import must be delegated to the converter via JsonDataToProperty.
		// ---------------------------------------------------------------------

		// Builds {"location": {x, y, z}} — the FToolsetTransform JSON form that
		// FToolsetTransformConverter understands for FTransform properties.
		auto TransformLocationJson = [](double X, double Y, double Z) -> TSharedPtr<FJsonObject>
		{
			TSharedPtr<FJsonObject> Loc = MakeShared<FJsonObject>();
			Loc->SetNumberField(TEXT("x"), X);
			Loc->SetNumberField(TEXT("y"), Y);
			Loc->SetNumberField(TEXT("z"), Z);
			TSharedPtr<FJsonObject> Xform = MakeShared<FJsonObject>();
			Xform->SetObjectField(TEXT("location"), Loc);
			return Xform;
		};

		It(TEXT("delegates to the registered converter for a top-level FTransform property."),
			[this, TransformLocationJson]()
		{
			UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();

			TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
			Root->SetObjectField(TEXT("transformProp"), TransformLocationJson(10.0, 20.0, 30.0));

			TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(
				Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())));

			TestEqual(TEXT("Translation"), Obj->TransformProp.GetTranslation(), FVector(10.0, 20.0, 30.0));
			if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return;
			TestEqual(TEXT("ChangeType"),
				Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ValueSet);
			TestEqual(TEXT("ActiveProperty"),
				Obj->RecordedNotifications[0].ActivePropertyName, FString(TEXT("TransformProp")));
		});

		// Regression test for the silent failure on struct arrays whose element
		// type has a registered ToolsetJson converter. Pre-fix, HandleContainerElement
		// unconditionally recursed into the element via ImportStructFieldsWithNotify,
		// which tried to FindFProperty("location") on FTransform — no match, so the
		// write silently no-op'd while SetObjectProperties still returned true. It(TEXT("delegates to the registered converter for FTransform array elements."), [this, TransformLocationJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->TransformArray.AddDefaulted(); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(TEXT("transformArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(TransformLocationJson(1.0, 2.0, 3.0)) }); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); if (!TestEqual(TEXT("Array size"), Obj->TransformArray.Num(), 1)) return; TestEqual(TEXT("Element translation"), Obj->TransformArray[0].GetTranslation(), FVector(1.0, 2.0, 3.0)); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ValueSet); TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("TransformArray"))); TestEqual(TEXT("TransformArray index"), Evt.ElementIndices.FindRef(TEXT("TransformArray")), 0); }); // Regression test for the field-name fall-through guard. When a struct // element's JSON has no key matching any FProperty on the element type
		// (e.g. UUserDefinedStruct members whose FNames are auto-suffixed), the
		// container handler must fall through to the ValueSet path so that
		// FJsonObjectConverter — which matches by GetAuthoredName — gets a chance
		// rather than ImportStructFieldsWithNotify silently no-op'ing. It(TEXT("falls through to ValueSet when struct array element JSON has no matching field."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->OuterArray.AddDefaulted(); Obj->OuterArray[0].InnerItems = {1, 2, 3}; // JSON key "unknownField" matches no FProperty on FToolsetLibraryInnerStruct. TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>(); ElemJson->SetNumberField(TEXT("unknownField"), 42); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(TEXT("outerArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(ElemJson) }); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); // The element is reset by the ValueSet path (no per-field recursion), // so a single OuterArray-scoped ValueSet notification must be emitted — // not zero (silent failure) and not a recursed-into-InnerItems event. if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ValueSet); TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("OuterArray"))); TestTrue(TEXT("OuterArray index present"), Evt.ElementIndices.Contains(TEXT("OuterArray"))); }); })
1390 Вызывает Describe(TEXT("SetObjectProperties block list"), [this]() { // RAII helper: swaps the configured block lists for the duration of a test // and restores them on scope exit so individual tests can't leak into each other.
		struct FScopedBlockLists
		{
			TArray<FString> SavedClasses;
			TArray<FString> SavedProperties;

			FScopedBlockLists(TArray<FString> Classes, TArray<FString> Properties)
			{
				UToolsetRegistrySettings* Mutable = GetMutableDefault<UToolsetRegistrySettings>();
				SavedClasses = MoveTemp(Mutable->SetObjectPropertiesBlockedClasses);
				SavedProperties = MoveTemp(Mutable->SetObjectPropertiesBlockedProperties);
				Mutable->SetObjectPropertiesBlockedClasses = MoveTemp(Classes);
				Mutable->SetObjectPropertiesBlockedProperties = MoveTemp(Properties);
			}

			~FScopedBlockLists()
			{
				UToolsetRegistrySettings* Mutable = GetMutableDefault<UToolsetRegistrySettings>();
				Mutable->SetObjectPropertiesBlockedClasses = MoveTemp(SavedClasses);
				Mutable->SetObjectPropertiesBlockedProperties = MoveTemp(SavedProperties);
			}
		};

		It(TEXT("rejects the call when the leaf class is on the block list."), [this]()
		{
			FScopedBlockLists Guard({TEXT("ToolsetJsonTestObject")}, {});

			UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
			TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
			JsonObject->SetBoolField(TEXT("visibleProperty"), true);

			FToolCallExceptionHandler ExceptionHandler;
			ExceptionHandler.CaptureErrorsIn(
				[&]()
				{
					TestFalse(TEXT("SetProp returns false"),
						UToolsetLibrary::SetObjectProperties(
							TestObject, JsonToString(JsonObject.ToSharedRef())));
				});
			TestFalse(TEXT("Property not modified"), TestObject->VisibleProperty);
			TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT(""));
		});

		It(TEXT("rejects the call when a parent class is on the block list."), [this]()
		{
			// Anchored regex matches UObject's GetName() ("Object") but not the leaf // class name "ToolsetJsonTestObject" — proves the inheritance walk runs. FScopedBlockLists Guard({TEXT("/^Object$/")}, {}); UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); }); TestFalse(TEXT("Property not modified"), TestObject->VisibleProperty); }); It(TEXT("skips a single property when ClassName.PropertyName is blocked."), [this]() { FScopedBlockLists Guard({}, {TEXT("ToolsetContainerTestObject.IntArray")}); UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; Obj->IntMap = {}; TArray<TSharedPtr<FJsonValue>> ArrayItems; ArrayItems.Add(MakeShared<FJsonValueNumber>(9)); TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("a"), 1); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(TEXT("intArray"), ArrayItems); Root->SetObjectField(TEXT("intMap"), MapJson); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false (partial failure)"), UToolsetLibrary::SetObjectProperties( Obj, JsonToString(Root.ToSharedRef()))); }); TestEqual(TEXT("Blocked property unchanged"), Obj->IntArray, TArray<int32>{1, 2, 3}); TestEqual(TEXT("Unblocked property written"), Obj->IntMap.FindRef(TEXT("a")), 1); }); It(TEXT("matches property patterns as case-insensitive substrings."), [this]() { // Bare pattern is matched as a case-insensitive substring against // "ClassName.PropertyName" — confirms the composed-string match path. FScopedBlockLists Guard({}, {TEXT(".visibleproperty")}); UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); }); TestFalse(TEXT("Property not modified"), TestObject->VisibleProperty); }); It(TEXT("allows writes when block lists are empty."), [this]() { FScopedBlockLists Guard({}, {}); UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); TestTrue(TEXT("SetProp"), UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); TestTrue(TEXT("Property written"), TestObject->VisibleProperty); }); })
1521 Вызывает Describe(TEXT("SetObjectProperties child actor policy"), [this]() { // RAII helper: drives cac.ExperimentalAllowPerInstanceChildActorProperties for the // duration of a test and restores it on scope exit so tests can't leak into each other. struct FScopedPerInstanceChildActorCVar { IConsoleVariable* Variable = nullptr; int32 SavedValue = 0; explicit FScopedPerInstanceChildActorCVar(int32 NewValue) { Variable = IConsoleManager::Get().FindConsoleVariable( TEXT("cac.ExperimentalAllowPerInstanceChildActorProperties")); if (Variable) { SavedValue = Variable->GetInt(); Variable->Set(NewValue, ECVF_SetByCode); } } ~FScopedPerInstanceChildActorCVar() { if (Variable) { Variable->Set(SavedValue, ECVF_SetByCode); } } }; // Sets ParentComponent through OverrideParentComponent rather than driving the real child // actor spawn, which has early-outs a fixture should not depend on. The component is // added as an instance component because ParentComponent is weak. struct FChildActorFixture { UWorld* World = nullptr; AActor* Holder = nullptr; UChildActorComponent* ParentComponent = nullptr; AActor* ChildActor = nullptr; FChildActorFixture() { World = UWorld::CreateWorld(EWorldType::Editor, false); Holder = World->SpawnActor<AActor>(); ParentComponent = NewObject<UChildActorComponent>(Holder); Holder->AddInstanceComponent(ParentComponent); FActorSpawnParameters SpawnParameters; SpawnParameters.OverrideParentComponent = ParentComponent; ChildActor = World->SpawnActor<AActor>( AActor::StaticClass(), FTransform::Identity, SpawnParameters); } ~FChildActorFixture() { World->DestroyWorld(false); World->RemoveFromRoot(); } }; It(TEXT("blocks a child actor instance when per-instance editing is disabled."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); FChildActorFixture Fixture; TestTrue(TEXT("Child actor recognised"), Fixture.ChildActor->IsChildActor()); TestTrue(TEXT("Blocked"), IsPerInstanceChildActorEditingBlocked(Fixture.ChildActor)); }); It(TEXT("allows a child actor instance when per-instance editing is enabled."), [this]() { const FScopedPerInstanceChildActorCVar CVar(1); FChildActorFixture Fixture; TestFalse(TEXT("Not blocked"), IsPerInstanceChildActorEditingBlocked(Fixture.ChildActor)); }); It(TEXT("blocks a component owned by a child actor when per-instance editing is disabled."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); FChildActorFixture Fixture; // USceneComponent rather than UActorComponent, which is abstract. USceneComponent* OwnedComponent = NewObject<USceneComponent>(Fixture.ChildActor); Fixture.ChildActor->AddInstanceComponent(OwnedComponent); TestTrue(TEXT("Blocked through the owning actor"), IsPerInstanceChildActorEditingBlocked(OwnedComponent)); }); It(TEXT("allows an actor that is not a child actor."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); FChildActorFixture Fixture; TestFalse(TEXT("Holder is not a child actor"), Fixture.Holder->IsChildActor()); TestFalse(TEXT("Not blocked"), IsPerInstanceChildActorEditingBlocked(Fixture.Holder)); }); It(TEXT("allows an object that is not an actor or component."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); TestFalse(TEXT("Not blocked"), IsPerInstanceChildActorEditingBlocked(NewObject<UToolsetJsonTestObject>())); }); // No end-to-end counterpart with the CVar enabled: that write crashes the editor, which // is the bug being fixed. The enabled case is covered against the predicate above. It(TEXT("rejects SetObjectProperties on a child actor instance and writes nothing."), [this]() { const FScopedPerInstanceChildActorCVar CVar(0); FChildActorFixture Fixture; const FString ChildActorPath = Fixture.ChildActor->GetPathName(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("bCanBeDamaged"), false); const FString PropertiesJson = JsonToString(JsonObject.ToSharedRef()); // Same payload on the non-child Holder first: without it, the unchanged-value check // below would also pass for a payload that never writes anything. TestTrue(TEXT("Payload writes on a non-child actor"), UToolsetLibrary::SetObjectProperties(Fixture.Holder, PropertiesJson)); TestFalse(TEXT("Holder was written"), Fixture.Holder->CanBeDamaged()); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, &Fixture, &PropertiesJson]() { TestFalse(TEXT("SetProp returns false"), UToolsetLibrary::SetObjectProperties(Fixture.ChildActor, PropertiesJson)); }); TestTrue(TEXT("Child actor was not written"), Fixture.ChildActor->CanBeDamaged()); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Names the CVar that gates the write"), Exception.Contains(TEXT("cac.ExperimentalAllowPerInstanceChildActorProperties"))); TestTrue(TEXT("Points at the ChildActorTemplate"), Exception.Contains(TEXT("ChildActorTemplate"))); TestTrue(TEXT("Names the object"), Exception.Contains(ChildActorPath)); }); })
1667 Вызывает Describe(TEXT("GetDerivedClasses"), [this]() { It(TEXT("gets subclasses of a class."), [this]() { TArray<FSoftClassPath> Subclasses = UToolsetLibrary::GetDerivedClasses( UToolsetDefinition::StaticClass()); TestTrue("Subclass", Subclasses.Contains(FSoftClassPath(UFakeToolset::StaticClass()))); }); It(TEXT("raises error with null object."), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this]() { TArray<FSoftClassPath> DerivedClasses = UToolsetLibrary::GetDerivedClasses(nullptr); TestTrue(TEXT("No classes"), DerivedClasses.IsEmpty()); }); TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT("")); }); It(TEXT("raises error with destroyed class."), [this]() { UBlueprint* Blueprint = CreateTransientTestBlueprint(TEXT("ToolsetLibraryDestroyedClass")); UClass* GeneratedClass = Blueprint ? Blueprint->GeneratedClass.Get() : nullptr; if (!TestNotNull(TEXT("GeneratedClass"), GeneratedClass) || !GeneratedClass) { return; } const FString ClassPath = GeneratedClass->GetPathName(); // The Blueprint still references the class, so leaving it garbage would let the next // collection reclaim a class a live object points at. Clearing RF_Standalone lets both go. ON_SCOPE_EXIT { GeneratedClass->ClearGarbage(); Blueprint->ClearFlags(RF_Standalone); }; GeneratedClass->MarkAsGarbage(); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, GeneratedClass]() { TArray<FSoftClassPath> DerivedClasses = UToolsetLibrary::GetDerivedClasses(GeneratedClass); TestTrue(TEXT("No classes"), DerivedClasses.IsEmpty()); }); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Reports the class as destroyed"), Exception.Contains(TEXT("has been destroyed"))); TestTrue(TEXT("Names the class"), Exception.Contains(ClassPath)); })
```

<a id="sym-332921"></a>

## END_DEFINE_SPEC::__anon43a3d3130202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 56 · function

```
END_DEFINE_SPEC::__anon43a3d3130202()
```

Лямбда AST · строки 56–87

```
55 Захват лямбды — [this]
57 Вызывает It(TEXT("generates schema from properties."), [this]() { FString PropertiesJson = UToolsetLibrary::ListStructProperties( UToolsetJsonTestObject::StaticClass()); TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson); TestTrue("Schema", JsonObject.IsValid()); if (!JsonObject.IsValid()) { return; } TestTrue("Schema", JsonObject->HasField(TEXT("visibleProperty"))); TestFalse("Schema", JsonObject->HasField(TEXT("hiddenProperty"))); })
71 Вызывает It(TEXT("raises error with destroyed struct."), [this]() { UUserDefinedStruct* Struct = NewObject<UUserDefinedStruct>(GetTransientPackage()); const FString StructPath = Struct->GetPathName(); Struct->MarkAsGarbage(); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, Struct]() { TestTrue(TEXT("No properties"), UToolsetLibrary::ListStructProperties(Struct).IsEmpty()); }); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Reports the struct as destroyed"), Exception.Contains(TEXT("has been destroyed"))); TestTrue(TEXT("Names the struct"), Exception.Contains(StructPath)); })
```

<a id="sym-332922"></a>

## END_DEFINE_SPEC::__anon43a3d3130202::__anon43a3d3130302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 58 · function

```
END_DEFINE_SPEC::__anon43a3d3130202::__anon43a3d3130302()
```

Лямбда AST · строки 58–69

```
57 Захват лямбды — [this]
59 Объявляет — FString PropertiesJson = UToolsetLibrary::ListStructProperties( UToolsetJsonTestObject::StaticClass());
61 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson);
62 Вызывает TestTrue("Schema", JsonObject.IsValid())
63 Если (!JsonObject.IsValid())
65   Завершает вызов без значения
67 Вызывает TestTrue("Schema", JsonObject->HasField(TEXT("visibleProperty")))
68 Вызывает TestFalse("Schema", JsonObject->HasField(TEXT("hiddenProperty")))
```

<a id="sym-332923"></a>

## END_DEFINE_SPEC::__anon43a3d3130202::__anon43a3d3130402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 72 · function

```
END_DEFINE_SPEC::__anon43a3d3130202::__anon43a3d3130402()
```

Лямбда AST · строки 72–86

```
71 Захват лямбды — [this]
73 Объявляет — UUserDefinedStruct* Struct = NewObject<UUserDefinedStruct>(GetTransientPackage());
74 Объявляет — const FString StructPath = Struct->GetPathName();
75 Вызывает Struct->MarkAsGarbage()
76 Объявляет — FToolCallExceptionHandler ExceptionHandler;
77 Вызывает ExceptionHandler.CaptureErrorsIn( [this, Struct]() { TestTrue(TEXT("No properties"), UToolsetLibrary::ListStructProperties(Struct).IsEmpty()); })
83 Объявляет — const FString Exception = ExceptionHandler.GetException();
84 Вызывает TestTrue(TEXT("Reports the struct as destroyed"), Exception.Contains(TEXT("has been destroyed")))
85 Вызывает TestTrue(TEXT("Names the struct"), Exception.Contains(StructPath))
```

<a id="sym-332924"></a>

## END_DEFINE_SPEC::__anon43a3d3130202::__anon43a3d3130402::__anon43a3d3130502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 79 · function

```
END_DEFINE_SPEC::__anon43a3d3130202::__anon43a3d3130402::__anon43a3d3130502()
```

Лямбда AST · строки 79–82

```
78 Захват лямбды — [this, Struct]
80 Вызывает TestTrue(TEXT("No properties"), UToolsetLibrary::ListStructProperties(Struct).IsEmpty())
```

<a id="sym-332925"></a>

## END_DEFINE_SPEC::__anon43a3d3130602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 90 · function

```
END_DEFINE_SPEC::__anon43a3d3130602()
```

Лямбда AST · строки 90–160

```
89 Захват лямбды — [this]
91 Вызывает It(TEXT("gets values from properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TestObject->VisibleProperty = true; FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, TArray<FName>({ FName("visibleProperty") })); TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson); TestTrue("Schema", JsonObject.IsValid()); if (!JsonObject.IsValid()) { return; } bool IsVisible = false; TestTrue("GetProp", JsonObject->TryGetBoolField(TEXT("visibleProperty"), IsVisible)); TestTrue("GetProp", IsVisible); })
108 Вызывает It(TEXT("raises error with null object."), [this]() { FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this]() { FString PropertiesJson = UToolsetLibrary::GetObjectProperties( nullptr, TArray<FName>()); TestTrue(TEXT("No properties"), PropertiesJson.IsEmpty()); }); TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT("")); })
121 Вызывает It(TEXT("raises error with destroyed object."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); const FString ObjectPath = TestObject->GetPathName(); TestObject->MarkAsGarbage(); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, TestObject]() { FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, TArray<FName>({ FName("visibleProperty") })); TestTrue(TEXT("No properties"), PropertiesJson.IsEmpty()); }); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Reports the object as destroyed"), Exception.Contains(TEXT("has been destroyed"))); TestTrue(TEXT("Names the object"), Exception.Contains(ObjectPath)); })
139 Вызывает It(TEXT("omits missing properties from result."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TestObject->VisibleProperty = true; FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, { FName("visibleProperty"), FName("doesNotExist") }); TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson); TestTrue("Accessible property is present", JsonObject->HasField(TEXT("visibleProperty"))); TestFalse("Missing property is absent", JsonObject->HasField(TEXT("doesNotExist"))); })
150 Вызывает It(TEXT("omits access-protected properties from result."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TestObject->VisibleProperty = true; FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, { FName("visibleProperty"), FName("hiddenProperty") }); TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson); TestTrue("Accessible property is present", JsonObject->HasField(TEXT("visibleProperty"))); TestFalse("Protected property is absent", JsonObject->HasField(TEXT("hiddenProperty"))); })
```

<a id="sym-332926"></a>

## END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 92 · function

```
END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130702()
```

Лямбда AST · строки 92–106

```
91 Захват лямбды — [this]
93 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
94 Записывает в TestObject->VisibleProperty значение true
95 Объявляет — FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, TArray<FName>({ FName("visibleProperty") }));
97 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson);
98 Вызывает TestTrue("Schema", JsonObject.IsValid())
99 Если (!JsonObject.IsValid())
101   Завершает вызов без значения
103 Объявляет — bool IsVisible = false;
104 Вызывает TestTrue("GetProp", JsonObject->TryGetBoolField(TEXT("visibleProperty"), IsVisible))
105 Вызывает TestTrue("GetProp", IsVisible)
```

<a id="sym-332927"></a>

## END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 109 · function

```
END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130802()
```

Лямбда AST · строки 109–119

```
108 Захват лямбды — [this]
110 Объявляет — FToolCallExceptionHandler ExceptionHandler;
111 Вызывает ExceptionHandler.CaptureErrorsIn( [this]() { FString PropertiesJson = UToolsetLibrary::GetObjectProperties( nullptr, TArray<FName>()); TestTrue(TEXT("No properties"), PropertiesJson.IsEmpty()); })
118 Вызывает TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT(""))
```

<a id="sym-332928"></a>

## END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130802::__anon43a3d3130902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 113 · function

```
END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130802::__anon43a3d3130902()
```

Лямбда AST · строки 113–117

```
112 Захват лямбды — [this]
114 Объявляет — FString PropertiesJson = UToolsetLibrary::GetObjectProperties( nullptr, TArray<FName>());
116 Вызывает TestTrue(TEXT("No properties"), PropertiesJson.IsEmpty())
```

<a id="sym-332929"></a>

## END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 122 · function

```
END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130a02()
```

Лямбда AST · строки 122–137

```
121 Захват лямбды — [this]
123 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
124 Объявляет — const FString ObjectPath = TestObject->GetPathName();
125 Вызывает TestObject->MarkAsGarbage()
126 Объявляет — FToolCallExceptionHandler ExceptionHandler;
127 Вызывает ExceptionHandler.CaptureErrorsIn( [this, TestObject]() { FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, TArray<FName>({ FName("visibleProperty") })); TestTrue(TEXT("No properties"), PropertiesJson.IsEmpty()); })
134 Объявляет — const FString Exception = ExceptionHandler.GetException();
135 Вызывает TestTrue(TEXT("Reports the object as destroyed"), Exception.Contains(TEXT("has been destroyed")))
136 Вызывает TestTrue(TEXT("Names the object"), Exception.Contains(ObjectPath))
```

<a id="sym-332930"></a>

## END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130a02::__anon43a3d3130b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 129 · function

```
END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130a02::__anon43a3d3130b02()
```

Лямбда AST · строки 129–133

```
128 Захват лямбды — [this, TestObject]
130 Объявляет — FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, TArray<FName>({ FName("visibleProperty") }));
132 Вызывает TestTrue(TEXT("No properties"), PropertiesJson.IsEmpty())
```

<a id="sym-332931"></a>

## END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 140 · function

```
END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130c02()
```

Лямбда AST · строки 140–148

```
139 Захват лямбды — [this]
141 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
142 Записывает в TestObject->VisibleProperty значение true
143 Объявляет — FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, { FName("visibleProperty"), FName("doesNotExist") });
145 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson);
146 Вызывает TestTrue("Accessible property is present", JsonObject->HasField(TEXT("visibleProperty")))
147 Вызывает TestFalse("Missing property is absent", JsonObject->HasField(TEXT("doesNotExist")))
```

<a id="sym-332932"></a>

## END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 151 · function

```
END_DEFINE_SPEC::__anon43a3d3130602::__anon43a3d3130d02()
```

Лямбда AST · строки 151–159

```
150 Захват лямбды — [this]
152 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
153 Записывает в TestObject->VisibleProperty значение true
154 Объявляет — FString PropertiesJson = UToolsetLibrary::GetObjectProperties( TestObject, { FName("visibleProperty"), FName("hiddenProperty") });
156 Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonStringToJsonObject(PropertiesJson);
157 Вызывает TestTrue("Accessible property is present", JsonObject->HasField(TEXT("visibleProperty")))
158 Вызывает TestFalse("Protected property is absent", JsonObject->HasField(TEXT("hiddenProperty")))
```

<a id="sym-332933"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 163 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02()
```

Лямбда AST · строки 163–1388

```
162 Захват лямбды — [this]
165 Объявляет — auto ArrayJson = [](const FString& FieldName, TArray<int32> Values) -> FString { TArray<TSharedPtr<FJsonValue>> Items; for (int32 V : Values) { Items.Add(MakeShared<FJsonValueNumber>(V)); } TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(FieldName, Items); return UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()); };
181 Вызывает It(TEXT("sets values on properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TestFalse("SetProp", TestObject->VisibleProperty); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); FString PropertiesJson = JsonToString(JsonObject.ToSharedRef()); TestTrue("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, PropertiesJson)); TestTrue("SetProp", TestObject->VisibleProperty); })
192 Вызывает It(TEXT("returns false when setting values on non-existent properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("doesNotExist"), true); FString PropertiesJson = JsonToString(JsonObject.ToSharedRef()); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, PropertiesJson)); })
201 Вызывает It(TEXT("returns false when the object has been destroyed."), [this]() { // A destroyed object is still reachable through a pointer or an object path until it is // collected, and writing to one runs PostEditChange against it. UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); const FString ObjectPath = TestObject->GetPathName(); TestObject->MarkAsGarbage(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("visibleProperty"), true); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [this, TestObject, JsonObject]() { TestFalse("SetProp", UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); }); TestFalse("Property not modified", TestObject->VisibleProperty); const FString Exception = ExceptionHandler.GetException(); TestTrue(TEXT("Reports the object as destroyed"), Exception.Contains(TEXT("has been destroyed"))); TestTrue(TEXT("Names the object"), Exception.Contains(ObjectPath)); })
223 Вызывает It(TEXT("returns false when setting access-protected properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("hiddenProperty"), true); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef()))); TestFalse("Property not modified", TestObject->HiddenProperty); })
232 Вызывает It(TEXT("returns false when setting read-only properties."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("readOnlyProperty"), true); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef()))); TestFalse("Property not modified", TestObject->ReadOnlyProperty); })
241 Вызывает It(TEXT("returns false when setting defaults-only properties on instances."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("defaultsOnlyProperty"), true); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef()))); TestFalse("Property not modified", TestObject->DefaultsOnlyProperty); })
250 Вызывает It(TEXT("returns false when property value cannot be deserialized."), [this]() { UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetStringField(TEXT("structProperty"), TEXT("not-a-vector")); // ToolsetJson now wraps the FJsonObjectConverter calls in a LogJson verbosity // override, so the generic "Unable to import" log no longer fires when a // converter fails. The only user-visible signal for this case is now the // top-level "could not be set" script error and the false return value - // both are asserted below. FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse("SetProp", UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); }); TestEqual("Property not modified", TestObject->StructProperty, FVector::ZeroVector); TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT("")); TestTrue(TEXT("Error mentions the failing property"), ExceptionHandler.GetException().Contains(TEXT("structProperty"))); })
273 Вызывает It(TEXT("returns false when setting instance-only properties on templates."), [this]() { UToolsetJsonTestObject* TestObject = UToolsetJsonTestObject::StaticClass()->GetDefaultObject<UToolsetJsonTestObject>(); TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>(); JsonObject->SetBoolField(TEXT("instanceOnlyProperty"), true); TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef()))); TestFalse("Property not modified", TestObject->InstanceOnlyProperty); })
291 Вызывает It(TEXT("returns false and reports nested unknown keys when struct contains a misspelled field."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->StructProp.Name = TEXT("original"); // "name" matches FToolsetLibraryTestStruct::Name; "doesNotExist" is bogus. // At least one matching field is required for ImportStructFieldsWithNotify to // descend (otherwise the struct falls through to ValueSet as a custom-format opt-in). TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>(); Inner->SetStringField(TEXT("name"), TEXT("updated")); Inner->SetStringField(TEXT("doesNotExist"), TEXT("ignored")); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structProp"), Inner); AddExpectedErrorPlain(TEXT("structProp.doesNotExist"), EAutomationExpectedErrorFlags::Contains, 1); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); }); TestTrue(TEXT("Raised error mentions nested key"), ExceptionHandler.GetException().Contains(TEXT("structProp.doesNotExist"))); // Matching field still applied — partial-update semantics, with the // failure reported via the bool return so callers can react. TestEqual(TEXT("Matching field applied"), Obj->StructProp.Name, FString(TEXT("updated"))); })
321 Вызывает It(TEXT("returns true when struct contains only known fields."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>(); Inner->SetStringField(TEXT("name"), TEXT("new name")); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structProp"), Inner); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Name set"), Obj->StructProp.Name, FString(TEXT("new name"))); })
336 Вызывает It(TEXT("reports multiple unknown keys within the same nested struct."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); // "name" matches; "bogusOne" and "bogusTwo" do not. TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>(); Inner->SetStringField(TEXT("name"), TEXT("ok")); Inner->SetStringField(TEXT("bogusOne"), TEXT("nope")); Inner->SetStringField(TEXT("bogusTwo"), TEXT("nope")); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structProp"), Inner); AddExpectedErrorPlain(TEXT("StructProp.bogusOne"), EAutomationExpectedErrorFlags::Contains, 1); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); }); TestTrue(TEXT("Error mentions first unknown key"), ExceptionHandler.GetException().Contains(TEXT("StructProp.bogusOne"))); TestTrue(TEXT("Error mentions second unknown key"), ExceptionHandler.GetException().Contains(TEXT("StructProp.bogusTwo"))); TestEqual(TEXT("Matching field still applied"), Obj->StructProp.Name, FString(TEXT("ok"))); })
365 Вызывает It(TEXT("reports unknown keys with array element index in the dotted path."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->OuterArray.AddDefaulted(); Obj->OuterArray[0].InnerItems = {1, 2, 3}; // Same array length so element-recursion path runs (no size change); element [0] // is a struct whose JSON contains both a matching key and an unknown key. TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>(); ElemJson->SetArrayField(TEXT("innerItems"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3) }); ElemJson->SetStringField(TEXT("notARealField"), TEXT("ignored")); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(TEXT("outerArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(ElemJson) }); AddExpectedErrorPlain(TEXT("OuterArray[0].notARealField"), EAutomationExpectedErrorFlags::Contains, 1); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); }); TestTrue(TEXT("Dotted path includes container index"), ExceptionHandler.GetException().Contains(TEXT("OuterArray[0].notARealField"))); })
395 Вызывает It(TEXT("reports unknown keys inside map value structs."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); FToolsetLibraryInnerStruct Existing; Existing.InnerItems = {1, 2, 3}; Obj->StructMap.Add(TEXT("A"), Existing); // Keep key "A" with unchanged InnerItems so we go through the element-recursion // path rather than triggering an ambiguous mixed-change rejection. TSharedPtr<FJsonObject> ValueJson = MakeShared<FJsonObject>(); ValueJson->SetArrayField(TEXT("innerItems"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3) }); ValueJson->SetStringField(TEXT("misspelled"), TEXT("ignored")); TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetObjectField(TEXT("A"), ValueJson); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structMap"), MapJson); // Tightened assertion: verify the full dotted path "StructMap[A].misspelled" // — not just that StructMap and misspelled appear somewhere. The map key "A" // must surface between brackets (M1 fix); a bare logical iteration index would // have been meaningless to the caller. AddExpectedErrorPlain(TEXT("StructMap[A].misspelled"), EAutomationExpectedErrorFlags::Contains, 1); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); }); TestTrue(TEXT("Dotted path includes map key in brackets and the unmatched key"), ExceptionHandler.GetException().Contains(TEXT("StructMap[A].misspelled"))); })
431 Вызывает It(TEXT("reports unknown keys two levels deep with full dotted path."), [this]() { // Verify the path builder accumulates correctly across two struct descents: // path should be "NestedStruct.Inner.bogusKey", not "Inner.bogusKey" or // "NestedStruct.bogusKey". Also verifies that field names appearing at multiple // levels ("name" exists on both outer and inner) don't collide in the path. UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); TSharedPtr<FJsonObject> InnerJson = MakeShared<FJsonObject>(); InnerJson->SetStringField(TEXT("name"), TEXT("inner name")); InnerJson->SetStringField(TEXT("bogusKey"), TEXT("nope")); TSharedPtr<FJsonObject> OuterJson = MakeShared<FJsonObject>(); OuterJson->SetStringField(TEXT("name"), TEXT("outer name")); OuterJson->SetObjectField(TEXT("inner"), InnerJson); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("nestedStruct"), OuterJson); AddExpectedErrorPlain(TEXT("NestedStruct.Inner.bogusKey"), EAutomationExpectedErrorFlags::Contains, 1); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); }); TestTrue(TEXT("Full dotted path"), ExceptionHandler.GetException().Contains(TEXT("NestedStruct.Inner.bogusKey"))); TestEqual(TEXT("Outer name applied"), Obj->NestedStruct.Name, FString(TEXT("outer name"))); TestEqual(TEXT("Inner name applied"), Obj->NestedStruct.Inner.Name, FString(TEXT("inner name"))); })
466 Вызывает It(TEXT("does not leak the GConverterRejectedInput thread-local across calls."), [this]() { // Direct exercise of the FRejectionScope RAII guard: a call that triggers our // ReferenceConverter to reject (sets GConverterRejectedInput=true mid-call, which // the outer wrapper reads, then the RAII dtor must restore the saved prior value // — otherwise the next call's wrapper would observe a stale true and incorrectly
			// fail valid input). Sequence: reject → accept → reject.
			UToolsetContainerTestObject* ObjA = NewObject<UToolsetContainerTestObject>();
			UToolsetContainerTestObject* ObjB = NewObject<UToolsetContainerTestObject>();

			// Bad: a bare UObject reference path that doesn't resolve to anything. Goes through // ReferenceConverter's "Object is not valid" rejection branch, which raises a script // error and returns false — translating into GConverterRejectedInput = true inside // our CustomImport callback. TSharedPtr<FJsonObject> BadRef = MakeShared<FJsonObject>(); BadRef->SetStringField(TEXT("refPath"), TEXT("/Game/NotAValid.Class")); TSharedPtr<FJsonObject> BadRoot = MakeShared<FJsonObject>(); BadRoot->SetObjectField(TEXT("refObj"), BadRef); // Good: a path that resolves to an actual UObject (any loaded UClass works since // UClass IS-A UObject and the property has no specific subclass constraint). TSharedPtr<FJsonObject> GoodRef = MakeShared<FJsonObject>(); GoodRef->SetStringField(TEXT("refPath"), UToolsetContainerTestObject::StaticClass()->GetPathName()); TSharedPtr<FJsonObject> GoodRoot = MakeShared<FJsonObject>(); GoodRoot->SetObjectField(TEXT("refObj"), GoodRef); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("First rejecting call returns false"), UToolsetLibrary::SetObjectProperties(ObjA, JsonToString(BadRoot.ToSharedRef()))); TestTrue(TEXT("Subsequent valid call is not poisoned by prior rejection"), UToolsetLibrary::SetObjectProperties(ObjB, JsonToString(GoodRoot.ToSharedRef()))); TestNotNull(TEXT("Valid call set the property"), ObjB->RefObj.Get()); TestFalse(TEXT("Second rejecting call still rejects"), UToolsetLibrary::SetObjectProperties(ObjA, JsonToString(BadRoot.ToSharedRef()))); }); })
506 Вызывает It(TEXT("falls through to ValueSet for struct JSON with no matching field properties."), [this]() { // Safety guard in ImportPropertyWithNotify: when a struct's JSON contains zero keys // that resolve to FProperty fields, we treat it as a custom-format opt-in and emit a // single ValueSet for the whole struct (letting FJsonObjectConverter handle it). This // covers IJsonObjectStructConverter-style structs and types like FInstancedStruct // without us having to enumerate them. The all-unknown JSON here exercises that path: // no FProperty matches, so no per-field events are emitted and no unmatched-key // errors are surfaced. UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->StructProp.Name = TEXT("original"); Obj->StructProp.Items = {1, 2, 3}; TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>(); Inner->SetStringField(TEXT("nothing"), TEXT("matches")); Inner->SetStringField(TEXT("anywhere"), TEXT("either")); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structProp"), Inner); // JsonObjectConverter will discard this since none of the keys map to a UPROPERTY, // but the call should succeed (no rejection, no unmatched-key errors). TestTrue(TEXT("Set succeeded (struct fell through to ValueSet)"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Name unchanged (no field matched)"), Obj->StructProp.Name, FString(TEXT("original"))); TestEqual(TEXT("Items unchanged (no field matched)"), Obj->StructProp.Items, TArray<int32>{1, 2, 3}); })
541 Вызывает It(TEXT("emits ArrayAdd when appending to an array."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4}))); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4}); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntArray"))); TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 3); })
558 Вызывает It(TEXT("emits ArrayAdd with correct index when inserting mid-array."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 3}; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3}))); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3}); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 1); })
574 Вызывает It(TEXT("emits ArrayRemove with correct index."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 3}))); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 3}); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayRemove); TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 1); })
590 Вызывает It(TEXT("emits ArrayClear when array is emptied."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {}))); TestTrue(TEXT("Array empty"), Obj->IntArray.IsEmpty()); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayClear); })
605 Вызывает It(TEXT("emits ValueSet with element index when an array element changes."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 99, 3}))); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 99, 3}); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ValueSet); TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 1); })
622 Вызывает It(TEXT("emits no notifications when array contents are unchanged."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3}))); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3}); TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0); })
635 Вызывает It(TEXT("emits N ArrayAdd notifications when appending multiple elements."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1}; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3}))); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3}); if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return; TestEqual(TEXT("First ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("First index"), Obj->RecordedNotifications[0].ElementIndices.FindRef(TEXT("IntArray")), 1); TestEqual(TEXT("Second ChangeType"), Obj->RecordedNotifications[1].ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("Second index"), Obj->RecordedNotifications[1].ElementIndices.FindRef(TEXT("IntArray")), 2); })
655 Вызывает It(TEXT("emits N ArrayAdd notifications when inserting multiple elements mid-array."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 4}; // Insert 2 and 3 between 1 and 4. TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4}))); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4}); if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return; TestEqual(TEXT("First ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("First index"), Obj->RecordedNotifications[0].ElementIndices.FindRef(TEXT("IntArray")), 1); TestEqual(TEXT("Second ChangeType"), Obj->RecordedNotifications[1].ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("Second index"), Obj->RecordedNotifications[1].ElementIndices.FindRef(TEXT("IntArray")), 2); })
676 Вызывает It(TEXT("emits N ArrayRemove notifications when removing multiple elements."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3, 4}; // Remove 2 and 3. TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 4}))); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 4}); if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return; // Removes are processed right to left (highest old index first) so lower indices // are never shifted by earlier removals: old[2]=3 removed first, then old[1]=2. TestEqual(TEXT("First ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayRemove); TestEqual(TEXT("First index"), Obj->RecordedNotifications[0].ElementIndices.FindRef(TEXT("IntArray")), 2); TestEqual(TEXT("Second ChangeType"), Obj->RecordedNotifications[1].ChangeType, EPropertyChangeType::ArrayRemove); TestEqual(TEXT("Second index"), Obj->RecordedNotifications[1].ElementIndices.FindRef(TEXT("IntArray")), 1); })
699 Вызывает It(TEXT("rejects mixed changes alongside multi-element size increase."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; // Size increases by 2 but element 2 was also changed to 99 — old array is not a // subsequence of the new array, so this is not a pure add. FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 99, 3, 4, 5}))); }); TestEqual(TEXT("Array unchanged"), Obj->IntArray, TArray<int32>{1, 2, 3}); TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("insertion points are ambiguous"))); })
718 Вызывает It(TEXT("rejects ambiguous array add."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2}; // Size increases by 1 but both existing elements also changed — insertion is ambiguous. FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {9, 2, 9}))); }); TestEqual(TEXT("Array unchanged"), Obj->IntArray, TArray<int32>{1, 2}); TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0); TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("insertion points are ambiguous"))); })
736 Вызывает It(TEXT("rejects ambiguous array remove."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; // Size decreases by 1 but a remaining element also changed — removed index is ambiguous. FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {9, 3}))); }); TestEqual(TEXT("Array unchanged"), Obj->IntArray, TArray<int32>{1, 2, 3}); TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0); TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("removed elements are ambiguous"))); })
758 Вызывает It(TEXT("rejects mixed map change (adds and removes in same operation)."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); // Remove "B" and add "C" at the same time — ambiguous mixed change. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 1); MapJson->SetNumberField(TEXT("C"), 3); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); }); TestEqual(TEXT("Map unchanged"), Obj->IntMap.Num(), 2); TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0); TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("ambiguous"))); })
783 Вызывает It(TEXT("rejects map add when keys are also being removed (non-zero delta)."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); // Delta = +1, but B removed and C+D added — mixed change. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 1); MapJson->SetNumberField(TEXT("C"), 3); MapJson->SetNumberField(TEXT("D"), 4); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); }); TestEqual(TEXT("Map unchanged"), Obj->IntMap.Num(), 2); TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0); TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("keys removed alongside"))); })
809 Вызывает It(TEXT("rejects map remove when keys are also being added (non-zero delta)."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); Obj->IntMap.Add(TEXT("C"), 3); // Delta = -1, but B+C removed and D added — mixed change. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 1); MapJson->SetNumberField(TEXT("D"), 4); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); FToolCallExceptionHandler ExceptionHandler; ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); }); TestEqual(TEXT("Map unchanged"), Obj->IntMap.Num(), 3); TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0); TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("keys added alongside"))); })
835 Вызывает It(TEXT("emits N ArrayAdd notifications when adding multiple map entries."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 1); MapJson->SetNumberField(TEXT("B"), 2); MapJson->SetNumberField(TEXT("C"), 3); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 3); TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2); for (const FRecordedChangeEvent& Evt : Obj->RecordedNotifications) { TestEqual(TEXT("ChangeType ArrayAdd"), Evt.ChangeType, EPropertyChangeType::ArrayAdd); TestTrue(TEXT("LogicalIndex present"), Evt.ElementIndices.Contains(TEXT("IntMap"))); } })
859 Вызывает It(TEXT("emits N ArrayRemove notifications when removing multiple map entries."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); Obj->IntMap.Add(TEXT("C"), 3); // Remove "B" and "C", keeping only "A". TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 1); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 1); TestTrue(TEXT("A kept"), Obj->IntMap.Contains(TEXT("A"))); TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2); for (const FRecordedChangeEvent& Evt : Obj->RecordedNotifications) { TestEqual(TEXT("ChangeType ArrayRemove"), Evt.ChangeType, EPropertyChangeType::ArrayRemove); TestTrue(TEXT("LogicalIndex present"), Evt.ElementIndices.Contains(TEXT("IntMap"))); } })
885 Вызывает It(TEXT("emits ValueSet for kept keys with changed values (same-size map)."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); // Change only "A"'s value. "B" stays the same. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 99); MapJson->SetNumberField(TEXT("B"), 2); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99); TestEqual(TEXT("B unchanged"), Obj->IntMap[TEXT("B")], 2); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType ValueSet"), Evt.ChangeType, EPropertyChangeType::ValueSet); TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntMap"))); TestTrue(TEXT("LogicalIndex present"), Evt.ElementIndices.Contains(TEXT("IntMap"))); })
911 Вызывает It(TEXT("emits ValueSet for kept keys plus ArrayAdd for new keys."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); // Change "A"'s value AND add "C" in the same call. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 99); MapJson->SetNumberField(TEXT("B"), 2); MapJson->SetNumberField(TEXT("C"), 3); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99); TestEqual(TEXT("C added"), Obj->IntMap[TEXT("C")], 3); if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return; const FRecordedChangeEvent* ValueSetEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ValueSet; }); const FRecordedChangeEvent* AddEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ArrayAdd; }); TestNotNull(TEXT("ValueSet for kept-key A"), ValueSetEvt); TestNotNull(TEXT("ArrayAdd for new key C"), AddEvt); })
940 Вызывает It(TEXT("emits multiple ValueSets for kept keys plus multiple ArrayAdds for new keys."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); // Change both A and B values AND add C and D in the same call. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 99); MapJson->SetNumberField(TEXT("B"), 88); MapJson->SetNumberField(TEXT("C"), 3); MapJson->SetNumberField(TEXT("D"), 4); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 4); TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99); TestEqual(TEXT("B updated"), Obj->IntMap[TEXT("B")], 88); TestEqual(TEXT("C added"), Obj->IntMap[TEXT("C")], 3); TestEqual(TEXT("D added"), Obj->IntMap[TEXT("D")], 4); if (!TestEqual(TEXT("Four notifications"), Obj->RecordedNotifications.Num(), 4)) return; int32 ValueSetCount = 0; int32 ArrayAddCount = 0; for (const FRecordedChangeEvent& Evt : Obj->RecordedNotifications) { TestTrue(TEXT("Has IntMap logical index"), Evt.ElementIndices.Contains(TEXT("IntMap"))); if (Evt.ChangeType == EPropertyChangeType::ValueSet) { ++ValueSetCount; } else if (Evt.ChangeType == EPropertyChangeType::ArrayAdd) { ++ArrayAddCount; } } TestEqual(TEXT("Two ValueSets (kept keys A,B)"), ValueSetCount, 2); TestEqual(TEXT("Two ArrayAdds (new keys C,D)"), ArrayAddCount, 2); })
983 Вызывает It(TEXT("emits ArrayRemove for removed keys plus ValueSet for remaining keys."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); Obj->IntMap.Add(TEXT("C"), 3); // Remove "C" AND change "A"'s value. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 99); MapJson->SetNumberField(TEXT("B"), 2); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 2); TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99); TestFalse(TEXT("C removed"), Obj->IntMap.Contains(TEXT("C"))); if (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)) return; const FRecordedChangeEvent* RemoveEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ArrayRemove; }); const FRecordedChangeEvent* ValueSetEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ValueSet; }); TestNotNull(TEXT("ArrayRemove for removed key C"), RemoveEvt); TestNotNull(TEXT("ValueSet for kept-key A"), ValueSetEvt); })
1013 Вызывает It(TEXT("recurses into struct-valued map entries for kept keys."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); FToolsetLibraryInnerStruct A; A.InnerItems = {1, 2, 3}; Obj->StructMap.Add(TEXT("A"), A); // Same key, but its struct's InnerItems grows: {1,2,3} → {1,2,3,4}. TSharedPtr<FJsonObject> StructJson = MakeShared<FJsonObject>(); StructJson->SetArrayField(TEXT("innerItems"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3), MakeShared<FJsonValueNumber>(4) }); TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetObjectField(TEXT("A"), StructJson); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("InnerItems grew"), Obj->StructMap[TEXT("A")].InnerItems.Num(), 4); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType ArrayAdd"), Evt.ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("InnerItems"))); TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("StructMap"))); TestTrue(TEXT("StructMap index present"), Evt.ElementIndices.Contains(TEXT("StructMap"))); TestEqual(TEXT("InnerItems insertion idx"), Evt.ElementIndices.FindRef(TEXT("InnerItems")), 3); })
1044 Вызывает It(TEXT("emits per-field events for struct sibling properties."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->StructProp.Name = TEXT(""); Obj->StructProp.Items = {1, 2, 3}; TArray<TSharedPtr<FJsonValue>> NewItems = { MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3), MakeShared<FJsonValueNumber>(4) }; TSharedPtr<FJsonObject> StructJson = MakeShared<FJsonObject>(); StructJson->SetStringField(TEXT("name"), TEXT("hello")); StructJson->SetArrayField(TEXT("items"), NewItems); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("structProp"), StructJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Name set"), Obj->StructProp.Name, FString(TEXT("hello"))); TestEqual(TEXT("Items size"), Obj->StructProp.Items.Num(), 4); TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2); // Events may arrive in any order (TMap iteration is unordered); find by property name. const FRecordedChangeEvent* NameEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E){ return E.ActivePropertyName == TEXT("Name"); }); const FRecordedChangeEvent* ItemsEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E){ return E.ActivePropertyName == TEXT("Items"); }); if (TestNotNull(TEXT("Name event"), NameEvt)) { TestEqual(TEXT("Name ChangeType"), NameEvt->ChangeType, EPropertyChangeType::ValueSet); TestEqual(TEXT("Name MemberProperty"), NameEvt->MemberPropertyName, FString(TEXT("StructProp"))); } if (TestNotNull(TEXT("Items event"), ItemsEvt)) { TestEqual(TEXT("Items ChangeType"), ItemsEvt->ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("Items MemberProperty"), ItemsEvt->MemberPropertyName, FString(TEXT("StructProp"))); TestEqual(TEXT("Items index"), ItemsEvt->ElementIndices.FindRef(TEXT("Items")), 3); } })
1085 Вызывает It(TEXT("emits ArrayAdd with logical index when adding a map entry."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); // Start from empty so we know the added entry will be at logical index 0. TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("OnlyKey"), 42); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestTrue(TEXT("Map entry present"), Obj->IntMap.Contains(TEXT("OnlyKey"))); TestEqual(TEXT("Map value"), Obj->IntMap[TEXT("OnlyKey")], 42); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntMap"))); TestEqual(TEXT("LogicalIndex"), Evt.ElementIndices.FindRef(TEXT("IntMap")), 0); })
1108 Вызывает It(TEXT("emits ArrayRemove with logical index when removing a map entry."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); // Remove "B" by importing a map with only "A". TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>(); MapJson->SetNumberField(TEXT("A"), 1); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MapJson); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestFalse(TEXT("B removed"), Obj->IntMap.Contains(TEXT("B"))); TestTrue(TEXT("A kept"), Obj->IntMap.Contains(TEXT("A"))); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayRemove); TestTrue(TEXT("LogicalIndex valid"), Evt.ElementIndices.Contains(TEXT("IntMap"))); })
1132 Вызывает It(TEXT("emits ArrayClear when a map is emptied."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntMap.Add(TEXT("A"), 1); Obj->IntMap.Add(TEXT("B"), 2); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("intMap"), MakeShared<FJsonObject>()); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestTrue(TEXT("Map empty"), Obj->IntMap.IsEmpty()); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayClear); })
1151 Вызывает It(TEXT("emits ArrayAdd with outer and inner indices for nested containers."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->OuterArray.AddDefaulted(); Obj->OuterArray[0].InnerItems = {1, 2, 3}; TArray<TSharedPtr<FJsonValue>> InnerItems = { MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3), MakeShared<FJsonValueNumber>(4) }; TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>(); ElemJson->SetArrayField(TEXT("innerItems"), InnerItems); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(TEXT("outerArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(ElemJson) }); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("InnerItems size"), Obj->OuterArray[0].InnerItems.Num(), 4); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("InnerItems"))); TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("OuterArray"))); TestEqual(TEXT("OuterArray index"), Evt.ElementIndices.FindRef(TEXT("OuterArray")), 0); TestEqual(TEXT("InnerItems index"), Evt.ElementIndices.FindRef(TEXT("InnerItems")), 3); })
1185 Вызывает It(TEXT("emits ArrayAdd when appending to a TSet."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntSet.Append({1, 2, 3}); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intSet"), {1, 2, 3, 4}))); TestTrue(TEXT("Set contains 4"), Obj->IntSet.Contains(4)); TestEqual(TEXT("Set size"), Obj->IntSet.Num(), 4); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd); TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntSet"))); })
1202 Вызывает It(TEXT("emits ArrayRemove when removing from a TSet."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntSet.Append({1, 2, 3}); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intSet"), {1, 3}))); TestFalse(TEXT("2 removed"), Obj->IntSet.Contains(2)); TestEqual(TEXT("Set size"), Obj->IntSet.Num(), 2); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayRemove); TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntSet"))); })
1219 Вызывает It(TEXT("emits ArrayClear when a TSet is emptied."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntSet.Append({1, 2, 3}); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intSet"), {}))); TestTrue(TEXT("Set empty"), Obj->IntSet.IsEmpty()); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayClear); })
1237 Вызывает It(TEXT("emits a single ValueSet for an array resize when BypassContainerCheck is Yes."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; TArray<FName> SetNames; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4}), SetNames, EBypassContainerCheck::Yes)); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4}); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ValueSet); })
1253 Вызывает It(TEXT("emits a single ValueSet for an array shrink when BypassContainerCheck is Yes."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; TArray<FName> SetNames; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, ArrayJson(TEXT("intArray"), {1}), SetNames, EBypassContainerCheck::Yes)); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1}); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ValueSet); })
1269 Вызывает It(TEXT("preserves container diff behavior when BypassContainerCheck is No."), [this, ArrayJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->IntArray = {1, 2, 3}; TArray<FName> SetNames; TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4}), SetNames, EBypassContainerCheck::No)); TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4}); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayAdd); })
1294 Объявляет — auto TransformLocationJson = [](double X, double Y, double Z) -> TSharedPtr<FJsonObject> { TSharedPtr<FJsonObject> Loc = MakeShared<FJsonObject>(); Loc->SetNumberField(TEXT("x"), X); Loc->SetNumberField(TEXT("y"), Y); Loc->SetNumberField(TEXT("z"), Z); TSharedPtr<FJsonObject> Xform = MakeShared<FJsonObject>(); Xform->SetObjectField(TEXT("location"), Loc); return Xform; };
1305 Вызывает It(TEXT("delegates to the registered converter for a top-level FTransform property."), [this, TransformLocationJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetObjectField(TEXT("transformProp"), TransformLocationJson(10.0, 20.0, 30.0)); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); TestEqual(TEXT("Translation"), Obj->TransformProp.GetTranslation(), FVector(10.0, 20.0, 30.0)); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ValueSet); TestEqual(TEXT("ActiveProperty"), Obj->RecordedNotifications[0].ActivePropertyName, FString(TEXT("TransformProp"))); })
1329 Вызывает It(TEXT("delegates to the registered converter for FTransform array elements."), [this, TransformLocationJson]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->TransformArray.AddDefaulted(); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(TEXT("transformArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(TransformLocationJson(1.0, 2.0, 3.0)) }); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); if (!TestEqual(TEXT("Array size"), Obj->TransformArray.Num(), 1)) return; TestEqual(TEXT("Element translation"), Obj->TransformArray[0].GetTranslation(), FVector(1.0, 2.0, 3.0)); if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ValueSet); TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("TransformArray"))); TestEqual(TEXT("TransformArray index"), Evt.ElementIndices.FindRef(TEXT("TransformArray")), 0); })
1361 Вызывает It(TEXT("falls through to ValueSet when struct array element JSON has no matching field."), [this]() { UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>(); Obj->OuterArray.AddDefaulted(); Obj->OuterArray[0].InnerItems = {1, 2, 3}; // JSON key "unknownField" matches no FProperty on FToolsetLibraryInnerStruct. TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>(); ElemJson->SetNumberField(TEXT("unknownField"), 42); TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>(); Root->SetArrayField(TEXT("outerArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(ElemJson) }); TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); // The element is reset by the ValueSet path (no per-field recursion), // so a single OuterArray-scoped ValueSet notification must be emitted — // not zero (silent failure) and not a recursed-into-InnerItems event. if (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1)) return; const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0]; TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ValueSet); TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("OuterArray"))); TestTrue(TEXT("OuterArray index present"), Evt.ElementIndices.Contains(TEXT("OuterArray"))); })
```

<a id="sym-332934"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3130f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 166 · function

```
FString END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3130f02(const FString& FieldName, TArray<int32> Values)
```

Лямбда AST · строки 166–175

```
165 Захват лямбды — []
167 Объявляет — TArray<TSharedPtr<FJsonValue>> Items;
168 Перебор — for (int32 V : Values)
170   Вызывает Items.Add(MakeShared<FJsonValueNumber>(V))
172 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
173 Вызывает Root->SetArrayField(FieldName, Items)
174 Возвращает UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())
```

<a id="sym-332935"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 182 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131002()
```

Лямбда AST · строки 182–190

```
181 Захват лямбды — [this]
183 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
184 Вызывает TestFalse("SetProp", TestObject->VisibleProperty)
185 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
186 Вызывает JsonObject->SetBoolField(TEXT("visibleProperty"), true)
187 Объявляет — FString PropertiesJson = JsonToString(JsonObject.ToSharedRef());
188 Вызывает TestTrue("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, PropertiesJson))
189 Вызывает TestTrue("SetProp", TestObject->VisibleProperty)
```

<a id="sym-332936"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 193 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131102()
```

Лямбда AST · строки 193–199

```
192 Захват лямбды — [this]
194 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
195 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
196 Вызывает JsonObject->SetBoolField(TEXT("doesNotExist"), true)
197 Объявляет — FString PropertiesJson = JsonToString(JsonObject.ToSharedRef());
198 Вызывает TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, PropertiesJson))
```

<a id="sym-332937"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 202 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131202()
```

Лямбда AST · строки 202–221

```
201 Захват лямбды — [this]
205 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
206 Объявляет — const FString ObjectPath = TestObject->GetPathName();
207 Вызывает TestObject->MarkAsGarbage()
208 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
209 Вызывает JsonObject->SetBoolField(TEXT("visibleProperty"), true)
210 Объявляет — FToolCallExceptionHandler ExceptionHandler;
211 Вызывает ExceptionHandler.CaptureErrorsIn( [this, TestObject, JsonObject]() { TestFalse("SetProp", UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); })
217 Вызывает TestFalse("Property not modified", TestObject->VisibleProperty)
218 Объявляет — const FString Exception = ExceptionHandler.GetException();
219 Вызывает TestTrue(TEXT("Reports the object as destroyed"), Exception.Contains(TEXT("has been destroyed")))
220 Вызывает TestTrue(TEXT("Names the object"), Exception.Contains(ObjectPath))
```

<a id="sym-332938"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131202::__anon43a3d3131302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 213 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131202::__anon43a3d3131302()
```

Лямбда AST · строки 213–216

```
212 Захват лямбды — [this, TestObject, JsonObject]
214 Вызывает TestFalse("SetProp", UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef())))
```

<a id="sym-332939"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 224 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131402()
```

Лямбда AST · строки 224–230

```
223 Захват лямбды — [this]
225 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
226 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
227 Вызывает JsonObject->SetBoolField(TEXT("hiddenProperty"), true)
228 Вызывает TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef())))
229 Вызывает TestFalse("Property not modified", TestObject->HiddenProperty)
```

<a id="sym-332940"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 233 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131502()
```

Лямбда AST · строки 233–239

```
232 Захват лямбды — [this]
234 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
235 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
236 Вызывает JsonObject->SetBoolField(TEXT("readOnlyProperty"), true)
237 Вызывает TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef())))
238 Вызывает TestFalse("Property not modified", TestObject->ReadOnlyProperty)
```

<a id="sym-332941"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 242 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131602()
```

Лямбда AST · строки 242–248

```
241 Захват лямбды — [this]
243 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
244 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
245 Вызывает JsonObject->SetBoolField(TEXT("defaultsOnlyProperty"), true)
246 Вызывает TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef())))
247 Вызывает TestFalse("Property not modified", TestObject->DefaultsOnlyProperty)
```

<a id="sym-332942"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 251 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131702()
```

Лямбда AST · строки 251–271

```
250 Захват лямбды — [this]
252 Объявляет — UToolsetJsonTestObject* TestObject = NewObject<UToolsetJsonTestObject>();
253 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
254 Вызывает JsonObject->SetStringField(TEXT("structProperty"), TEXT("not-a-vector"))
260 Объявляет — FToolCallExceptionHandler ExceptionHandler;
261 Вызывает ExceptionHandler.CaptureErrorsIn( [&]() { TestFalse("SetProp", UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef()))); })
267 Вызывает TestEqual("Property not modified", TestObject->StructProperty, FVector::ZeroVector)
268 Вызывает TestNotEqual(TEXT("Raised error"), *ExceptionHandler.GetException(), TEXT(""))
269 Вызывает TestTrue(TEXT("Error mentions the failing property"), ExceptionHandler.GetException().Contains(TEXT("structProperty")))
```

<a id="sym-332943"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131702::__anon43a3d3131802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 263 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131702::__anon43a3d3131802()
```

Лямбда AST · строки 263–266

```
262 Захват лямбды — [&]
264 Вызывает TestFalse("SetProp", UToolsetLibrary::SetObjectProperties( TestObject, JsonToString(JsonObject.ToSharedRef())))
```

<a id="sym-332944"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 274 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131902()
```

Лямбда AST · строки 274–281

```
273 Захват лямбды — [this]
275 Объявляет — UToolsetJsonTestObject* TestObject = UToolsetJsonTestObject::StaticClass()->GetDefaultObject<UToolsetJsonTestObject>();
277 Объявляет — TSharedPtr<FJsonObject> JsonObject = MakeShared<FJsonObject>();
278 Вызывает JsonObject->SetBoolField(TEXT("instanceOnlyProperty"), true)
279 Вызывает TestFalse("SetProp", UToolsetLibrary::SetObjectProperties(TestObject, JsonToString(JsonObject.ToSharedRef())))
280 Вызывает TestFalse("Property not modified", TestObject->InstanceOnlyProperty)
```

<a id="sym-332945"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 292 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131a02()
```

Лямбда AST · строки 292–319

```
291 Захват лямбды — [this]
293 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
294 Записывает в Obj->StructProp.Name значение TEXT("original")
299 Объявляет — TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>();
300 Вызывает Inner->SetStringField(TEXT("name"), TEXT("updated"))
301 Вызывает Inner->SetStringField(TEXT("doesNotExist"), TEXT("ignored"))
303 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
304 Вызывает Root->SetObjectField(TEXT("structProp"), Inner)
306 Вызывает AddExpectedErrorPlain(TEXT("structProp.doesNotExist"), EAutomationExpectedErrorFlags::Contains, 1)
308 Объявляет — FToolCallExceptionHandler ExceptionHandler;
309 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); })
314 Вызывает TestTrue(TEXT("Raised error mentions nested key"), ExceptionHandler.GetException().Contains(TEXT("structProp.doesNotExist")))
318 Вызывает TestEqual(TEXT("Matching field applied"), Obj->StructProp.Name, FString(TEXT("updated")))
```

<a id="sym-332946"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131a02::__anon43a3d3131b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 310 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131a02::__anon43a3d3131b02()
```

Лямбда AST · строки 310–313

```
309 Захват лямбды — [&]
311 Вызывает TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef())))
```

<a id="sym-332947"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 322 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131c02()
```

Лямбда AST · строки 322–334

```
321 Захват лямбды — [this]
323 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
325 Объявляет — TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>();
326 Вызывает Inner->SetStringField(TEXT("name"), TEXT("new name"))
328 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
329 Вызывает Root->SetObjectField(TEXT("structProp"), Inner)
331 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef())))
333 Вызывает TestEqual(TEXT("Name set"), Obj->StructProp.Name, FString(TEXT("new name")))
```

<a id="sym-332948"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 337 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131d02()
```

Лямбда AST · строки 337–363

```
336 Захват лямбды — [this]
338 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
341 Объявляет — TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>();
342 Вызывает Inner->SetStringField(TEXT("name"), TEXT("ok"))
343 Вызывает Inner->SetStringField(TEXT("bogusOne"), TEXT("nope"))
344 Вызывает Inner->SetStringField(TEXT("bogusTwo"), TEXT("nope"))
346 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
347 Вызывает Root->SetObjectField(TEXT("structProp"), Inner)
349 Вызывает AddExpectedErrorPlain(TEXT("StructProp.bogusOne"), EAutomationExpectedErrorFlags::Contains, 1)
351 Объявляет — FToolCallExceptionHandler ExceptionHandler;
352 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); })
357 Вызывает TestTrue(TEXT("Error mentions first unknown key"), ExceptionHandler.GetException().Contains(TEXT("StructProp.bogusOne")))
359 Вызывает TestTrue(TEXT("Error mentions second unknown key"), ExceptionHandler.GetException().Contains(TEXT("StructProp.bogusTwo")))
361 Вызывает TestEqual(TEXT("Matching field still applied"), Obj->StructProp.Name, FString(TEXT("ok")))
```

<a id="sym-332949"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131d02::__anon43a3d3131e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 353 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131d02::__anon43a3d3131e02()
```

Лямбда AST · строки 353–356

```
352 Захват лямбды — [&]
354 Вызывает TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef())))
```

<a id="sym-332950"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 366 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131f02()
```

Лямбда AST · строки 366–393

```
365 Захват лямбды — [this]
367 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
368 Вызывает Obj->OuterArray.AddDefaulted()
369 Записывает в Obj->OuterArray[0].InnerItems значение {1, 2, 3}
373 Объявляет — TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>();
374 Вызывает ElemJson->SetArrayField(TEXT("innerItems"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3) })
377 Вызывает ElemJson->SetStringField(TEXT("notARealField"), TEXT("ignored"))
379 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
380 Вызывает Root->SetArrayField(TEXT("outerArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(ElemJson) })
383 Вызывает AddExpectedErrorPlain(TEXT("OuterArray[0].notARealField"), EAutomationExpectedErrorFlags::Contains, 1)
385 Объявляет — FToolCallExceptionHandler ExceptionHandler;
386 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); })
391 Вызывает TestTrue(TEXT("Dotted path includes container index"), ExceptionHandler.GetException().Contains(TEXT("OuterArray[0].notARealField")))
```

<a id="sym-332951"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131f02::__anon43a3d3132002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 387 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3131f02::__anon43a3d3132002()
```

Лямбда AST · строки 387–390

```
386 Захват лямбды — [&]
388 Вызывает TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef())))
```

<a id="sym-332952"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 396 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132102()
```

Лямбда AST · строки 396–429

```
395 Захват лямбды — [this]
397 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
398 Объявляет — FToolsetLibraryInnerStruct Existing;
399 Записывает в Existing.InnerItems значение {1, 2, 3}
400 Вызывает Obj->StructMap.Add(TEXT("A"), Existing)
404 Объявляет — TSharedPtr<FJsonObject> ValueJson = MakeShared<FJsonObject>();
405 Вызывает ValueJson->SetArrayField(TEXT("innerItems"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3) })
408 Вызывает ValueJson->SetStringField(TEXT("misspelled"), TEXT("ignored"))
410 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
411 Вызывает MapJson->SetObjectField(TEXT("A"), ValueJson)
412 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
413 Вызывает Root->SetObjectField(TEXT("structMap"), MapJson)
419 Вызывает AddExpectedErrorPlain(TEXT("StructMap[A].misspelled"), EAutomationExpectedErrorFlags::Contains, 1)
421 Объявляет — FToolCallExceptionHandler ExceptionHandler;
422 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); })
427 Вызывает TestTrue(TEXT("Dotted path includes map key in brackets and the unmatched key"), ExceptionHandler.GetException().Contains(TEXT("StructMap[A].misspelled")))
```

<a id="sym-332953"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132102::__anon43a3d3132202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 423 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132102::__anon43a3d3132202()
```

Лямбда AST · строки 423–426

```
422 Захват лямбды — [&]
424 Вызывает TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef())))
```

<a id="sym-332954"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 432 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132302()
```

Лямбда AST · строки 432–464

```
431 Захват лямбды — [this]
437 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
439 Объявляет — TSharedPtr<FJsonObject> InnerJson = MakeShared<FJsonObject>();
440 Вызывает InnerJson->SetStringField(TEXT("name"), TEXT("inner name"))
441 Вызывает InnerJson->SetStringField(TEXT("bogusKey"), TEXT("nope"))
443 Объявляет — TSharedPtr<FJsonObject> OuterJson = MakeShared<FJsonObject>();
444 Вызывает OuterJson->SetStringField(TEXT("name"), TEXT("outer name"))
445 Вызывает OuterJson->SetObjectField(TEXT("inner"), InnerJson)
447 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
448 Вызывает Root->SetObjectField(TEXT("nestedStruct"), OuterJson)
450 Вызывает AddExpectedErrorPlain(TEXT("NestedStruct.Inner.bogusKey"), EAutomationExpectedErrorFlags::Contains, 1)
452 Объявляет — FToolCallExceptionHandler ExceptionHandler;
453 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef()))); })
458 Вызывает TestTrue(TEXT("Full dotted path"), ExceptionHandler.GetException().Contains(TEXT("NestedStruct.Inner.bogusKey")))
460 Вызывает TestEqual(TEXT("Outer name applied"), Obj->NestedStruct.Name, FString(TEXT("outer name")))
462 Вызывает TestEqual(TEXT("Inner name applied"), Obj->NestedStruct.Inner.Name, FString(TEXT("inner name")))
```

<a id="sym-332955"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132302::__anon43a3d3132402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 454 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132302::__anon43a3d3132402()
```

Лямбда AST · строки 454–457

```
453 Захват лямбды — [&]
455 Вызывает TestFalse(TEXT("Set reports failure"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef())))
```

<a id="sym-332956"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 467 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132502()
```

Лямбда AST · строки 467–504

```
466 Захват лямбды — [this]
473 Объявляет — UToolsetContainerTestObject* ObjA = NewObject<UToolsetContainerTestObject>();
474 Объявляет — UToolsetContainerTestObject* ObjB = NewObject<UToolsetContainerTestObject>();
480 Объявляет — TSharedPtr<FJsonObject> BadRef = MakeShared<FJsonObject>();
481 Вызывает BadRef->SetStringField(TEXT("refPath"), TEXT("/Game/NotAValid.Class"))
482 Объявляет — TSharedPtr<FJsonObject> BadRoot = MakeShared<FJsonObject>();
483 Вызывает BadRoot->SetObjectField(TEXT("refObj"), BadRef)
487 Объявляет — TSharedPtr<FJsonObject> GoodRef = MakeShared<FJsonObject>();
488 Вызывает GoodRef->SetStringField(TEXT("refPath"), UToolsetContainerTestObject::StaticClass()->GetPathName())
490 Объявляет — TSharedPtr<FJsonObject> GoodRoot = MakeShared<FJsonObject>();
491 Вызывает GoodRoot->SetObjectField(TEXT("refObj"), GoodRef)
493 Объявляет — FToolCallExceptionHandler ExceptionHandler;
494 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("First rejecting call returns false"), UToolsetLibrary::SetObjectProperties(ObjA, JsonToString(BadRoot.ToSharedRef()))); TestTrue(TEXT("Subsequent valid call is not poisoned by prior rejection"), UToolsetLibrary::SetObjectProperties(ObjB, JsonToString(GoodRoot.ToSharedRef()))); TestNotNull(TEXT("Valid call set the property"), ObjB->RefObj.Get()); TestFalse(TEXT("Second rejecting call still rejects"), UToolsetLibrary::SetObjectProperties(ObjA, JsonToString(BadRoot.ToSharedRef()))); })
```

<a id="sym-332957"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132502::__anon43a3d3132602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 495 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132502::__anon43a3d3132602()
```

Лямбда AST · строки 495–503

```
494 Захват лямбды — [&]
496 Вызывает TestFalse(TEXT("First rejecting call returns false"), UToolsetLibrary::SetObjectProperties(ObjA, JsonToString(BadRoot.ToSharedRef())))
498 Вызывает TestTrue(TEXT("Subsequent valid call is not poisoned by prior rejection"), UToolsetLibrary::SetObjectProperties(ObjB, JsonToString(GoodRoot.ToSharedRef())))
500 Вызывает TestNotNull(TEXT("Valid call set the property"), ObjB->RefObj.Get())
501 Вызывает TestFalse(TEXT("Second rejecting call still rejects"), UToolsetLibrary::SetObjectProperties(ObjA, JsonToString(BadRoot.ToSharedRef())))
```

<a id="sym-332958"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 508 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132702()
```

Лямбда AST · строки 508–535

```
507 Захват лямбды — [this]
516 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
517 Записывает в Obj->StructProp.Name значение TEXT("original")
518 Записывает в Obj->StructProp.Items значение {1, 2, 3}
520 Объявляет — TSharedPtr<FJsonObject> Inner = MakeShared<FJsonObject>();
521 Вызывает Inner->SetStringField(TEXT("nothing"), TEXT("matches"))
522 Вызывает Inner->SetStringField(TEXT("anywhere"), TEXT("either"))
524 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
525 Вызывает Root->SetObjectField(TEXT("structProp"), Inner)
529 Вызывает TestTrue(TEXT("Set succeeded (struct fell through to ValueSet)"), UToolsetLibrary::SetObjectProperties(Obj, JsonToString(Root.ToSharedRef())))
531 Вызывает TestEqual(TEXT("Name unchanged (no field matched)"), Obj->StructProp.Name, FString(TEXT("original")))
533 Вызывает TestEqual(TEXT("Items unchanged (no field matched)"), Obj->StructProp.Items, TArray<int32>{1, 2, 3})
```

<a id="sym-332959"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 542 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132802()
```

Лямбда AST · строки 542–556

```
541 Захват лямбды — [this, ArrayJson]
543 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
544 Записывает в Obj->IntArray значение {1, 2, 3}
546 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4})))
549 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4})
550 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
550   Завершает вызов без значения
552 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
553 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd)
554 Вызывает TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntArray")))
555 Вызывает TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 3)
```

<a id="sym-332960"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 559 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132902()
```

Лямбда AST · строки 559–572

```
558 Захват лямбды — [this, ArrayJson]
560 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
561 Записывает в Obj->IntArray значение {1, 3}
563 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3})))
566 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3})
567 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
567   Завершает вызов без значения
569 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
570 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd)
571 Вызывает TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 1)
```

<a id="sym-332961"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 575 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132a02()
```

Лямбда AST · строки 575–588

```
574 Захват лямбды — [this, ArrayJson]
576 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
577 Записывает в Obj->IntArray значение {1, 2, 3}
579 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 3})))
582 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 3})
583 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
583   Завершает вызов без значения
585 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
586 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayRemove)
587 Вызывает TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 1)
```

<a id="sym-332962"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 591 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132b02()
```

Лямбда AST · строки 591–603

```
590 Захват лямбды — [this, ArrayJson]
592 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
593 Записывает в Obj->IntArray значение {1, 2, 3}
595 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {})))
598 Вызывает TestTrue(TEXT("Array empty"), Obj->IntArray.IsEmpty())
599 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
599   Завершает вызов без значения
601 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
602 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayClear)
```

<a id="sym-332963"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 607 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132c02()
```

Лямбда AST · строки 607–620

```
606 Захват лямбды — [this, ArrayJson]
608 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
609 Записывает в Obj->IntArray значение {1, 2, 3}
611 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 99, 3})))
614 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 99, 3})
615 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
615   Завершает вызов без значения
617 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
618 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ValueSet)
619 Вызывает TestEqual(TEXT("ElementIndex"), Evt.ElementIndices.FindRef(TEXT("IntArray")), 1)
```

<a id="sym-332964"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 624 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132d02()
```

Лямбда AST · строки 624–633

```
623 Захват лямбды — [this, ArrayJson]
625 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
626 Записывает в Obj->IntArray значение {1, 2, 3}
628 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3})))
631 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3})
632 Вызывает TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0)
```

<a id="sym-332965"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 637 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132e02()
```

Лямбда AST · строки 637–653

```
636 Захват лямбды — [this, ArrayJson]
638 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
639 Записывает в Obj->IntArray значение {1}
641 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3})))
644 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3})
645 Если (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2))
645   Завершает вызов без значения
647 Вызывает TestEqual(TEXT("First ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayAdd)
649 Вызывает TestEqual(TEXT("First index"), Obj->RecordedNotifications[0].ElementIndices.FindRef(TEXT("IntArray")), 1)
650 Вызывает TestEqual(TEXT("Second ChangeType"), Obj->RecordedNotifications[1].ChangeType, EPropertyChangeType::ArrayAdd)
652 Вызывает TestEqual(TEXT("Second index"), Obj->RecordedNotifications[1].ElementIndices.FindRef(TEXT("IntArray")), 2)
```

<a id="sym-332966"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 657 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3132f02()
```

Лямбда AST · строки 657–674

```
656 Захват лямбды — [this, ArrayJson]
658 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
659 Записывает в Obj->IntArray значение {1, 4}
662 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 2, 3, 4})))
665 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 2, 3, 4})
666 Если (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2))
666   Завершает вызов без значения
668 Вызывает TestEqual(TEXT("First ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayAdd)
670 Вызывает TestEqual(TEXT("First index"), Obj->RecordedNotifications[0].ElementIndices.FindRef(TEXT("IntArray")), 1)
671 Вызывает TestEqual(TEXT("Second ChangeType"), Obj->RecordedNotifications[1].ChangeType, EPropertyChangeType::ArrayAdd)
673 Вызывает TestEqual(TEXT("Second index"), Obj->RecordedNotifications[1].ElementIndices.FindRef(TEXT("IntArray")), 2)
```

<a id="sym-332967"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 678 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133002()
```

Лямбда AST · строки 678–697

```
677 Захват лямбды — [this, ArrayJson]
679 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
680 Записывает в Obj->IntArray значение {1, 2, 3, 4}
683 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 4})))
686 Вызывает TestEqual(TEXT("Array value"), Obj->IntArray, TArray<int32>{1, 4})
687 Если (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2))
687   Завершает вызов без значения
691 Вызывает TestEqual(TEXT("First ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayRemove)
693 Вызывает TestEqual(TEXT("First index"), Obj->RecordedNotifications[0].ElementIndices.FindRef(TEXT("IntArray")), 2)
694 Вызывает TestEqual(TEXT("Second ChangeType"), Obj->RecordedNotifications[1].ChangeType, EPropertyChangeType::ArrayRemove)
696 Вызывает TestEqual(TEXT("Second index"), Obj->RecordedNotifications[1].ElementIndices.FindRef(TEXT("IntArray")), 1)
```

<a id="sym-332968"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 701 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133102()
```

Лямбда AST · строки 701–716

```
700 Захват лямбды — [this, ArrayJson]
702 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
703 Записывает в Obj->IntArray значение {1, 2, 3}
707 Объявляет — FToolCallExceptionHandler ExceptionHandler;
708 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 99, 3, 4, 5}))); })
714 Вызывает TestEqual(TEXT("Array unchanged"), Obj->IntArray, TArray<int32>{1, 2, 3})
715 Вызывает TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("insertion points are ambiguous")))
```

<a id="sym-332969"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133102::__anon43a3d3133202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 709 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133102::__anon43a3d3133202()
```

Лямбда AST · строки 709–712

```
708 Захват лямбды — [&]
710 Вызывает TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {1, 99, 3, 4, 5})))
```

<a id="sym-332970"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 719 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133302()
```

Лямбда AST · строки 719–734

```
718 Захват лямбды — [this, ArrayJson]
720 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
721 Записывает в Obj->IntArray значение {1, 2}
724 Объявляет — FToolCallExceptionHandler ExceptionHandler;
725 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {9, 2, 9}))); })
731 Вызывает TestEqual(TEXT("Array unchanged"), Obj->IntArray, TArray<int32>{1, 2})
732 Вызывает TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0)
733 Вызывает TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("insertion points are ambiguous")))
```

<a id="sym-332971"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133302::__anon43a3d3133402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 726 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133302::__anon43a3d3133402()
```

Лямбда AST · строки 726–729

```
725 Захват лямбды — [&]
727 Вызывает TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {9, 2, 9})))
```

<a id="sym-332972"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 737 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133502()
```

Лямбда AST · строки 737–752

```
736 Захват лямбды — [this, ArrayJson]
738 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
739 Записывает в Obj->IntArray значение {1, 2, 3}
742 Объявляет — FToolCallExceptionHandler ExceptionHandler;
743 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {9, 3}))); })
749 Вызывает TestEqual(TEXT("Array unchanged"), Obj->IntArray, TArray<int32>{1, 2, 3})
750 Вызывает TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0)
751 Вызывает TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("removed elements are ambiguous")))
```

<a id="sym-332973"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133502::__anon43a3d3133602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 744 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133502::__anon43a3d3133602()
```

Лямбда AST · строки 744–747

```
743 Захват лямбды — [&]
745 Вызывает TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intArray"), {9, 3})))
```

<a id="sym-332974"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 759 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133702()
```

Лямбда AST · строки 759–781

```
758 Захват лямбды — [this]
760 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
761 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
762 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
765 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
766 Вызывает MapJson->SetNumberField(TEXT("A"), 1)
767 Вызывает MapJson->SetNumberField(TEXT("C"), 3)
768 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
769 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
771 Объявляет — FToolCallExceptionHandler ExceptionHandler;
772 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); })
778 Вызывает TestEqual(TEXT("Map unchanged"), Obj->IntMap.Num(), 2)
779 Вызывает TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0)
780 Вызывает TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("ambiguous")))
```

<a id="sym-332975"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133702::__anon43a3d3133802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 773 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133702::__anon43a3d3133802()
```

Лямбда AST · строки 773–776

```
772 Захват лямбды — [&]
774 Вызывает TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
```

<a id="sym-332976"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 784 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133902()
```

Лямбда AST · строки 784–807

```
783 Захват лямбды — [this]
785 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
786 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
787 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
790 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
791 Вызывает MapJson->SetNumberField(TEXT("A"), 1)
792 Вызывает MapJson->SetNumberField(TEXT("C"), 3)
793 Вызывает MapJson->SetNumberField(TEXT("D"), 4)
794 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
795 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
797 Объявляет — FToolCallExceptionHandler ExceptionHandler;
798 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); })
804 Вызывает TestEqual(TEXT("Map unchanged"), Obj->IntMap.Num(), 2)
805 Вызывает TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0)
806 Вызывает TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("keys removed alongside")))
```

<a id="sym-332977"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133902::__anon43a3d3133a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 799 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133902::__anon43a3d3133a02()
```

Лямбда AST · строки 799–802

```
798 Захват лямбды — [&]
800 Вызывает TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
```

<a id="sym-332978"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 810 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133b02()
```

Лямбда AST · строки 810–833

```
809 Захват лямбды — [this]
811 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
812 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
813 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
814 Вызывает Obj->IntMap.Add(TEXT("C"), 3)
817 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
818 Вызывает MapJson->SetNumberField(TEXT("A"), 1)
819 Вызывает MapJson->SetNumberField(TEXT("D"), 4)
820 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
821 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
823 Объявляет — FToolCallExceptionHandler ExceptionHandler;
824 Вызывает ExceptionHandler.CaptureErrorsIn([&]() { TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef()))); })
830 Вызывает TestEqual(TEXT("Map unchanged"), Obj->IntMap.Num(), 3)
831 Вызывает TestEqual(TEXT("No notifications"), Obj->RecordedNotifications.Num(), 0)
832 Вызывает TestTrue(TEXT("Error message"), ExceptionHandler.GetException().Contains(TEXT("keys added alongside")))
```

<a id="sym-332979"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133b02::__anon43a3d3133c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 825 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133b02::__anon43a3d3133c02()
```

Лямбда AST · строки 825–828

```
824 Захват лямбды — [&]
826 Вызывает TestFalse(TEXT("Set rejected"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
```

<a id="sym-332980"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 836 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133d02()
```

Лямбда AST · строки 836–857

```
835 Захват лямбды — [this]
837 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
838 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
840 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
841 Вызывает MapJson->SetNumberField(TEXT("A"), 1)
842 Вызывает MapJson->SetNumberField(TEXT("B"), 2)
843 Вызывает MapJson->SetNumberField(TEXT("C"), 3)
844 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
845 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
847 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
850 Вызывает TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 3)
851 Вызывает TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)
852 Перебор — for (const FRecordedChangeEvent& Evt : Obj->RecordedNotifications)
854   Вызывает TestEqual(TEXT("ChangeType ArrayAdd"), Evt.ChangeType, EPropertyChangeType::ArrayAdd)
855   Вызывает TestTrue(TEXT("LogicalIndex present"), Evt.ElementIndices.Contains(TEXT("IntMap")))
```

<a id="sym-332981"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 860 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133e02()
```

Лямбда AST · строки 860–883

```
859 Захват лямбды — [this]
861 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
862 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
863 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
864 Вызывает Obj->IntMap.Add(TEXT("C"), 3)
867 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
868 Вызывает MapJson->SetNumberField(TEXT("A"), 1)
869 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
870 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
872 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
875 Вызывает TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 1)
876 Вызывает TestTrue(TEXT("A kept"), Obj->IntMap.Contains(TEXT("A")))
877 Вызывает TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)
878 Перебор — for (const FRecordedChangeEvent& Evt : Obj->RecordedNotifications)
880   Вызывает TestEqual(TEXT("ChangeType ArrayRemove"), Evt.ChangeType, EPropertyChangeType::ArrayRemove)
881   Вызывает TestTrue(TEXT("LogicalIndex present"), Evt.ElementIndices.Contains(TEXT("IntMap")))
```

<a id="sym-332982"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 886 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3133f02()
```

Лямбда AST · строки 886–909

```
885 Захват лямбды — [this]
887 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
888 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
889 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
892 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
893 Вызывает MapJson->SetNumberField(TEXT("A"), 99)
894 Вызывает MapJson->SetNumberField(TEXT("B"), 2)
895 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
896 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
898 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
901 Вызывает TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99)
902 Вызывает TestEqual(TEXT("B unchanged"), Obj->IntMap[TEXT("B")], 2)
903 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
903   Завершает вызов без значения
905 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
906 Вызывает TestEqual(TEXT("ChangeType ValueSet"), Evt.ChangeType, EPropertyChangeType::ValueSet)
907 Вызывает TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntMap")))
908 Вызывает TestTrue(TEXT("LogicalIndex present"), Evt.ElementIndices.Contains(TEXT("IntMap")))
```

<a id="sym-332983"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 912 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134002()
```

Лямбда AST · строки 912–938

```
911 Захват лямбды — [this]
913 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
914 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
915 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
918 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
919 Вызывает MapJson->SetNumberField(TEXT("A"), 99)
920 Вызывает MapJson->SetNumberField(TEXT("B"), 2)
921 Вызывает MapJson->SetNumberField(TEXT("C"), 3)
922 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
923 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
925 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
928 Вызывает TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99)
929 Вызывает TestEqual(TEXT("C added"), Obj->IntMap[TEXT("C")], 3)
930 Если (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2))
930   Завершает вызов без значения
932 Объявляет — const FRecordedChangeEvent* ValueSetEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ValueSet; });
934 Объявляет — const FRecordedChangeEvent* AddEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ArrayAdd; });
936 Вызывает TestNotNull(TEXT("ValueSet for kept-key A"), ValueSetEvt)
937 Вызывает TestNotNull(TEXT("ArrayAdd for new key C"), AddEvt)
```

<a id="sym-332984"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134002::__anon43a3d3134102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 933 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134002::__anon43a3d3134102(const FRecordedChangeEvent& E)
```

Лямбда AST · строки 933–933

```
933 Захват лямбды — []
933 Возвращает E.ChangeType == EPropertyChangeType::ValueSet
```

<a id="sym-332985"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134002::__anon43a3d3134202

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 935 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134002::__anon43a3d3134202(const FRecordedChangeEvent& E)
```

Лямбда AST · строки 935–935

```
935 Захват лямбды — []
935 Возвращает E.ChangeType == EPropertyChangeType::ArrayAdd
```

<a id="sym-332986"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134302

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 941 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134302()
```

Лямбда AST · строки 941–981

```
940 Захват лямбды — [this]
942 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
943 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
944 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
947 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
948 Вызывает MapJson->SetNumberField(TEXT("A"), 99)
949 Вызывает MapJson->SetNumberField(TEXT("B"), 88)
950 Вызывает MapJson->SetNumberField(TEXT("C"), 3)
951 Вызывает MapJson->SetNumberField(TEXT("D"), 4)
952 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
953 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
955 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
958 Вызывает TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 4)
959 Вызывает TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99)
960 Вызывает TestEqual(TEXT("B updated"), Obj->IntMap[TEXT("B")], 88)
961 Вызывает TestEqual(TEXT("C added"), Obj->IntMap[TEXT("C")], 3)
962 Вызывает TestEqual(TEXT("D added"), Obj->IntMap[TEXT("D")], 4)
963 Если (!TestEqual(TEXT("Four notifications"), Obj->RecordedNotifications.Num(), 4))
963   Завершает вызов без значения
965 Объявляет — int32 ValueSetCount = 0;
966 Объявляет — int32 ArrayAddCount = 0;
967 Перебор — for (const FRecordedChangeEvent& Evt : Obj->RecordedNotifications)
969   Вызывает TestTrue(TEXT("Has IntMap logical index"), Evt.ElementIndices.Contains(TEXT("IntMap")))
970   Если (Evt.ChangeType == EPropertyChangeType::ValueSet)
972     Операция — ++ValueSetCount
974   Иначе
974     Если (Evt.ChangeType == EPropertyChangeType::ArrayAdd)
976       Операция — ++ArrayAddCount
979 Вызывает TestEqual(TEXT("Two ValueSets (kept keys A,B)"), ValueSetCount, 2)
980 Вызывает TestEqual(TEXT("Two ArrayAdds (new keys C,D)"), ArrayAddCount, 2)
```

<a id="sym-332987"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134402

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 984 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134402()
```

Лямбда AST · строки 984–1011

```
983 Захват лямбды — [this]
985 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
986 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
987 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
988 Вызывает Obj->IntMap.Add(TEXT("C"), 3)
991 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
992 Вызывает MapJson->SetNumberField(TEXT("A"), 99)
993 Вызывает MapJson->SetNumberField(TEXT("B"), 2)
994 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
995 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
997 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1000 Вызывает TestEqual(TEXT("Map size"), Obj->IntMap.Num(), 2)
1001 Вызывает TestEqual(TEXT("A updated"), Obj->IntMap[TEXT("A")], 99)
1002 Вызывает TestFalse(TEXT("C removed"), Obj->IntMap.Contains(TEXT("C")))
1003 Если (!TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2))
1003   Завершает вызов без значения
1005 Объявляет — const FRecordedChangeEvent* RemoveEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ArrayRemove; });
1007 Объявляет — const FRecordedChangeEvent* ValueSetEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E) { return E.ChangeType == EPropertyChangeType::ValueSet; });
1009 Вызывает TestNotNull(TEXT("ArrayRemove for removed key C"), RemoveEvt)
1010 Вызывает TestNotNull(TEXT("ValueSet for kept-key A"), ValueSetEvt)
```

<a id="sym-332988"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134402::__anon43a3d3134502

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1006 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134402::__anon43a3d3134502(const FRecordedChangeEvent& E)
```

Лямбда AST · строки 1006–1006

```
1006 Захват лямбды — []
1006 Возвращает E.ChangeType == EPropertyChangeType::ArrayRemove
```

<a id="sym-332989"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134402::__anon43a3d3134602

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1008 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134402::__anon43a3d3134602(const FRecordedChangeEvent& E)
```

Лямбда AST · строки 1008–1008

```
1008 Захват лямбды — []
1008 Возвращает E.ChangeType == EPropertyChangeType::ValueSet
```

<a id="sym-332990"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134702

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1014 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134702()
```

Лямбда AST · строки 1014–1042

```
1013 Захват лямбды — [this]
1015 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1016 Объявляет — FToolsetLibraryInnerStruct A;
1017 Записывает в A.InnerItems значение {1, 2, 3}
1018 Вызывает Obj->StructMap.Add(TEXT("A"), A)
1021 Объявляет — TSharedPtr<FJsonObject> StructJson = MakeShared<FJsonObject>();
1022 Вызывает StructJson->SetArrayField(TEXT("innerItems"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3), MakeShared<FJsonValueNumber>(4) })
1025 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
1026 Вызывает MapJson->SetObjectField(TEXT("A"), StructJson)
1027 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1028 Вызывает Root->SetObjectField(TEXT("structMap"), MapJson)
1030 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1033 Вызывает TestEqual(TEXT("InnerItems grew"), Obj->StructMap[TEXT("A")].InnerItems.Num(), 4)
1034 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1034   Завершает вызов без значения
1036 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
1037 Вызывает TestEqual(TEXT("ChangeType ArrayAdd"), Evt.ChangeType, EPropertyChangeType::ArrayAdd)
1038 Вызывает TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("InnerItems")))
1039 Вызывает TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("StructMap")))
1040 Вызывает TestTrue(TEXT("StructMap index present"), Evt.ElementIndices.Contains(TEXT("StructMap")))
1041 Вызывает TestEqual(TEXT("InnerItems insertion idx"), Evt.ElementIndices.FindRef(TEXT("InnerItems")), 3)
```

<a id="sym-332991"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134802

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1045 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134802()
```

Лямбда AST · строки 1045–1083

```
1044 Захват лямбды — [this]
1046 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1047 Записывает в Obj->StructProp.Name значение TEXT("")
1048 Записывает в Obj->StructProp.Items значение {1, 2, 3}
1050 Объявляет — TArray<TSharedPtr<FJsonValue>> NewItems = { MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3), MakeShared<FJsonValueNumber>(4) };
1053 Объявляет — TSharedPtr<FJsonObject> StructJson = MakeShared<FJsonObject>();
1054 Вызывает StructJson->SetStringField(TEXT("name"), TEXT("hello"))
1055 Вызывает StructJson->SetArrayField(TEXT("items"), NewItems)
1056 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1057 Вызывает Root->SetObjectField(TEXT("structProp"), StructJson)
1059 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1062 Вызывает TestEqual(TEXT("Name set"), Obj->StructProp.Name, FString(TEXT("hello")))
1063 Вызывает TestEqual(TEXT("Items size"), Obj->StructProp.Items.Num(), 4)
1064 Вызывает TestEqual(TEXT("Two notifications"), Obj->RecordedNotifications.Num(), 2)
1067 Объявляет — const FRecordedChangeEvent* NameEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E){ return E.ActivePropertyName == TEXT("Name"); });
1069 Объявляет — const FRecordedChangeEvent* ItemsEvt = Obj->RecordedNotifications.FindByPredicate( [](const FRecordedChangeEvent& E){ return E.ActivePropertyName == TEXT("Items"); });
1072 Если (TestNotNull(TEXT("Name event"), NameEvt))
1074   Вызывает TestEqual(TEXT("Name ChangeType"), NameEvt->ChangeType, EPropertyChangeType::ValueSet)
1075   Вызывает TestEqual(TEXT("Name MemberProperty"), NameEvt->MemberPropertyName, FString(TEXT("StructProp")))
1077 Если (TestNotNull(TEXT("Items event"), ItemsEvt))
1079   Вызывает TestEqual(TEXT("Items ChangeType"), ItemsEvt->ChangeType, EPropertyChangeType::ArrayAdd)
1080   Вызывает TestEqual(TEXT("Items MemberProperty"), ItemsEvt->MemberPropertyName, FString(TEXT("StructProp")))
1081   Вызывает TestEqual(TEXT("Items index"), ItemsEvt->ElementIndices.FindRef(TEXT("Items")), 3)
```

<a id="sym-332992"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134802::__anon43a3d3134902

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1068 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134802::__anon43a3d3134902(const FRecordedChangeEvent& E)
```

Лямбда AST · строки 1068–1068

```
1068 Захват лямбды — []
1068 Возвращает E.ActivePropertyName == TEXT("Name")
```

<a id="sym-332993"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134802::__anon43a3d3134a02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1070 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134802::__anon43a3d3134a02(const FRecordedChangeEvent& E)
```

Лямбда AST · строки 1070–1070

```
1070 Захват лямбды — []
1070 Возвращает E.ActivePropertyName == TEXT("Items")
```

<a id="sym-332994"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134b02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1086 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134b02()
```

Лямбда AST · строки 1086–1106

```
1085 Захват лямбды — [this]
1087 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1090 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
1091 Вызывает MapJson->SetNumberField(TEXT("OnlyKey"), 42)
1092 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1093 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
1095 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1098 Вызывает TestTrue(TEXT("Map entry present"), Obj->IntMap.Contains(TEXT("OnlyKey")))
1099 Вызывает TestEqual(TEXT("Map value"), Obj->IntMap[TEXT("OnlyKey")], 42)
1100 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1100   Завершает вызов без значения
1102 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
1103 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd)
1104 Вызывает TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntMap")))
1105 Вызывает TestEqual(TEXT("LogicalIndex"), Evt.ElementIndices.FindRef(TEXT("IntMap")), 0)
```

<a id="sym-332995"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134c02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1109 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134c02()
```

Лямбда AST · строки 1109–1130

```
1108 Захват лямбды — [this]
1110 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1111 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
1112 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
1115 Объявляет — TSharedPtr<FJsonObject> MapJson = MakeShared<FJsonObject>();
1116 Вызывает MapJson->SetNumberField(TEXT("A"), 1)
1117 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1118 Вызывает Root->SetObjectField(TEXT("intMap"), MapJson)
1120 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1123 Вызывает TestFalse(TEXT("B removed"), Obj->IntMap.Contains(TEXT("B")))
1124 Вызывает TestTrue(TEXT("A kept"), Obj->IntMap.Contains(TEXT("A")))
1125 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1125   Завершает вызов без значения
1127 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
1128 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayRemove)
1129 Вызывает TestTrue(TEXT("LogicalIndex valid"), Evt.ElementIndices.Contains(TEXT("IntMap")))
```

<a id="sym-332996"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134d02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1133 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134d02()
```

Лямбда AST · строки 1133–1149

```
1132 Захват лямбды — [this]
1134 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1135 Вызывает Obj->IntMap.Add(TEXT("A"), 1)
1136 Вызывает Obj->IntMap.Add(TEXT("B"), 2)
1138 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1139 Вызывает Root->SetObjectField(TEXT("intMap"), MakeShared<FJsonObject>())
1141 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1144 Вызывает TestTrue(TEXT("Map empty"), Obj->IntMap.IsEmpty())
1145 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1145   Завершает вызов без значения
1147 Вызывает TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayClear)
```

<a id="sym-332997"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134e02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1153 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134e02()
```

Лямбда AST · строки 1153–1179

```
1152 Захват лямбды — [this]
1154 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1155 Вызывает Obj->OuterArray.AddDefaulted()
1156 Записывает в Obj->OuterArray[0].InnerItems значение {1, 2, 3}
1158 Объявляет — TArray<TSharedPtr<FJsonValue>> InnerItems = { MakeShared<FJsonValueNumber>(1), MakeShared<FJsonValueNumber>(2), MakeShared<FJsonValueNumber>(3), MakeShared<FJsonValueNumber>(4) };
1161 Объявляет — TSharedPtr<FJsonObject> ElemJson = MakeShared<FJsonObject>();
1162 Вызывает ElemJson->SetArrayField(TEXT("innerItems"), InnerItems)
1163 Объявляет — TSharedPtr<FJsonObject> Root = MakeShared<FJsonObject>();
1164 Вызывает Root->SetArrayField(TEXT("outerArray"), TArray<TSharedPtr<FJsonValue>>{ MakeShared<FJsonValueObject>(ElemJson) })
1167 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties( Obj, UE::ToolsetRegistry::Internal::JsonToString(Root.ToSharedRef())))
1170 Вызывает TestEqual(TEXT("InnerItems size"), Obj->OuterArray[0].InnerItems.Num(), 4)
1171 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1171   Завершает вызов без значения
1173 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
1174 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd)
1175 Вызывает TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("InnerItems")))
1176 Вызывает TestEqual(TEXT("MemberProperty"), Evt.MemberPropertyName, FString(TEXT("OuterArray")))
1177 Вызывает TestEqual(TEXT("OuterArray index"), Evt.ElementIndices.FindRef(TEXT("OuterArray")), 0)
1178 Вызывает TestEqual(TEXT("InnerItems index"), Evt.ElementIndices.FindRef(TEXT("InnerItems")), 3)
```

<a id="sym-332998"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134f02

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1186 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3134f02()
```

Лямбда AST · строки 1186–1200

```
1185 Захват лямбды — [this, ArrayJson]
1187 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1188 Вызывает Obj->IntSet.Append({1, 2, 3})
1190 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intSet"), {1, 2, 3, 4})))
1193 Вызывает TestTrue(TEXT("Set contains 4"), Obj->IntSet.Contains(4))
1194 Вызывает TestEqual(TEXT("Set size"), Obj->IntSet.Num(), 4)
1195 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1195   Завершает вызов без значения
1197 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
1198 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayAdd)
1199 Вызывает TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntSet")))
```

<a id="sym-332999"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135002

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1203 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135002()
```

Лямбда AST · строки 1203–1217

```
1202 Захват лямбды — [this, ArrayJson]
1204 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1205 Вызывает Obj->IntSet.Append({1, 2, 3})
1207 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intSet"), {1, 3})))
1210 Вызывает TestFalse(TEXT("2 removed"), Obj->IntSet.Contains(2))
1211 Вызывает TestEqual(TEXT("Set size"), Obj->IntSet.Num(), 2)
1212 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1212   Завершает вызов без значения
1214 Объявляет — const FRecordedChangeEvent& Evt = Obj->RecordedNotifications[0];
1215 Вызывает TestEqual(TEXT("ChangeType"), Evt.ChangeType, EPropertyChangeType::ArrayRemove)
1216 Вызывает TestEqual(TEXT("ActiveProperty"), Evt.ActivePropertyName, FString(TEXT("IntSet")))
```

<a id="sym-333000"></a>

## END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135102

Plugins/Experimental/ToolsetRegistry/Source/ToolsetRegistry/Private/Tests/ToolsetLibraryTest.cpp, строка 1220 · function

```
END_DEFINE_SPEC::__anon43a3d3130e02::__anon43a3d3135102()
```

Лямбда AST · строки 1220–1231

```
1219 Захват лямбды — [this, ArrayJson]
1221 Объявляет — UToolsetContainerTestObject* Obj = NewObject<UToolsetContainerTestObject>();
1222 Вызывает Obj->IntSet.Append({1, 2, 3})
1224 Вызывает TestTrue(TEXT("Set succeeded"), UToolsetLibrary::SetObjectProperties(Obj, ArrayJson(TEXT("intSet"), {})))
1227 Вызывает TestTrue(TEXT("Set empty"), Obj->IntSet.IsEmpty())
1228 Если (!TestEqual(TEXT("One notification"), Obj->RecordedNotifications.Num(), 1))
1228   Завершает вызов без значения
1229 Вызывает TestEqual(TEXT("ChangeType"), Obj->RecordedNotifications[0].ChangeType, EPropertyChangeType::ArrayClear)
```

