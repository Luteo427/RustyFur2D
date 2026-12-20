# Записи 1151001–1152000

[По модулям](README.md) · [Предыдущий том](symbols-1151.md) · [Следующий том](symbols-1153.md)

<a id="sym-1151001"></a>

## FClientUser::InputData

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 90 · function

```
void FClientUser::InputData(StrBuf * strbuf,Error * e)
```

AST · строки 90–100

```
92 Если (InputBuffer != nullptr)
94   Вызывает strbuf->Set(InputBuffer, InputLength)
96 Иначе
98   Вызывает ClientUser::InputData(strbuf, e)
```

<a id="sym-1151002"></a>

## FClientUser::Prompt

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 102 · function

```
void FClientUser::Prompt(Error * err,StrBuf & rsp,int noEcho,Error * e)
```

Передаёт управление rsp.Set с аргументами PromptResponse. Сам вызов записан как отдельная инструкция.

AST · строки 102–105

```
104 Вызывает rsp.Set(PromptResponse)
```

<a id="sym-1151003"></a>

## FClientUser::Prompt

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 107 · function

```
void FClientUser::Prompt(Error * err,StrBuf & rsp,int noEcho,int noOutput,Error * e)
```

Передаёт управление rsp.Set с аргументами PromptResponse. Сам вызов записан как отдельная инструкция.

AST · строки 107–110

```
109 Вызывает rsp.Set(PromptResponse)
```

<a id="sym-1151004"></a>

## FClientUser::Prompt

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 112 · function

```
void FClientUser::Prompt(const StrPtr & msg,StrBuf & rsp,int noEcho,Error * e)
```

Передаёт управление rsp.Set с аргументами PromptResponse. Сам вызов записан как отдельная инструкция.

AST · строки 112–115

```
114 Вызывает rsp.Set(PromptResponse)
```

<a id="sym-1151005"></a>

## FClientUser::Prompt

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 117 · function

```
void FClientUser::Prompt(const StrPtr & msg,StrBuf & rsp,int noEcho,int noOutput,Error * e)
```

Передаёт управление rsp.Set с аргументами PromptResponse. Сам вызов записан как отдельная инструкция.

AST · строки 117–120

```
119 Вызывает rsp.Set(PromptResponse)
```

<a id="sym-1151006"></a>

## FClientUser::SetInputBuffer

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 122 · function

```
void FClientUser::SetInputBuffer(const char * InInputBuffer,int InInputLength)
```

AST · строки 122–126

```
124 Записывает в InputBuffer значение InInputBuffer
125 Записывает в InputLength значение InInputLength
```

<a id="sym-1151007"></a>

## FClientUser::SetWriteBuffer

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 128 · function

```
void FClientUser::SetWriteBuffer(FWriteBuffer * WriteBuffer)
```

AST · строки 128–135

```
130 Записывает в this->Data значение WriteBuffer->Data
131 Записывает в this->Length значение 0
132 Записывает в this->Count значение 0
133 Записывает в this->MaxLength значение WriteBuffer->MaxLength
134 Записывает в this->MaxCount значение (size_t)WriteBuffer->MaxCount
```

<a id="sym-1151008"></a>

## FClientUser::Flush

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 137 · function

```
void FClientUser::Flush()
```

AST · строки 137–144

```
140 Если (Length > 0)
142   Вызывает FlushOrExpandBuffer()
```

<a id="sym-1151009"></a>

## FClientUser::FlushOrExpandBuffer

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 146 · function

```
void FClientUser::FlushOrExpandBuffer()
```

AST · строки 146–161

```
148 Объявляет — FReadBuffer ReadBuffer;
149 Записывает в ReadBuffer.Data значение Data
150 Записывает в ReadBuffer.Length значение Length
151 Записывает в ReadBuffer.Count значение Count
152 Записывает в ReadBuffer.MaxLength значение MaxLength
153 Записывает в ReadBuffer.MaxCount значение MaxCount
155 Объявляет — FWriteBuffer WriteBuffer;
156 Вызывает memset(&WriteBuffer, 0, sizeof(WriteBuffer))
158 Вызывает (*OnBufferReady)(&ReadBuffer, &WriteBuffer)
160 Вызывает SetWriteBuffer(&WriteBuffer)
```

<a id="sym-1151010"></a>

## FClientUser::HandleError

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 163 · function

```
void FClientUser::HandleError(Error * err)
```

AST · строки 163–169

```
165 Цикл с условием — while (!TryOutputError(err))
167   Вызывает FlushOrExpandBuffer()
```

<a id="sym-1151011"></a>

## FClientUser::Message

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 171 · function

```
void FClientUser::Message(Error * Err)
```

AST · строки 171–177

```
173 Цикл с условием — while (!TryOutputError(Err))
175   Вызывает FlushOrExpandBuffer()
```

<a id="sym-1151012"></a>

## FClientUser::TryOutputError

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 179 · function

```
bool FClientUser::TryOutputError(Error * Err)
```

AST · строки 179–230

```
181 Объявляет — static const char CodeKey[] = "code";
182 Объявляет — static const char SeverityKey[] = "severity";
183 Объявляет — static const char GenericKey[] = "generic";
184 Объявляет — static const char DataKey[] = "data";
186 Объявляет — StrBuf Message;
187 Вызывает Err->Fmt(&Message, 0)
188 Объявляет — unsigned int MessageLen = Message.Length();
190 Объявляет — unsigned int RecordLen;
191 Если (Err->GetSeverity() == E_INFO)
193   Объявляет — static const char InfoCode[] = "info";
195   Записывает в RecordLen значение 1 + MeasureStringField(CodeKey, InfoCode) + MeasureStringField(DataKey, MessageLen) + 1
196   Если (Length + RecordLen > MaxLength)
198     Возвращает false
201   Объявляет — unsigned char* Pos = Data + Length;
202   Записывает в *(Pos++) значение '{'
203   Записывает в Pos значение WriteStringField(Pos, CodeKey, InfoCode)
204   Записывает в Pos значение WriteStringField(Pos, DataKey, Message.Text(), MessageLen)
205   Записывает в *(Pos++) значение '0'
206   Вызывает assert(Pos == Data + Length + RecordLen)
208 Иначе
210   Объявляет — static const char ErrorCode[] = "error";
212   Записывает в RecordLen значение 1 + MeasureStringField(CodeKey, ErrorCode) + MeasureIntField(SeverityKey) + MeasureIntField(GenericKey) + MeasureStringField(DataKey, MessageLen) + 1
213   Если (Length + RecordLen > MaxLength)
215     Возвращает false
218   Объявляет — unsigned char* Pos = Data + Length;
219   Записывает в *(Pos++) значение '{'
220   Записывает в Pos значение WriteStringField(Pos, CodeKey, ErrorCode)
221   Записывает в Pos значение WriteIntField(Pos, SeverityKey, Err->GetSeverity())
222   Записывает в Pos значение WriteIntField(Pos, GenericKey, Err->GetGeneric())
223   Записывает в Pos значение WriteStringField(Pos, DataKey, Message.Text(), MessageLen)
224   Записывает в *(Pos++) значение '0'
225   Вызывает assert(Pos == Data + Length + RecordLen)
228 Обновляет Length операцией += с RecordLen
229 Возвращает true
```

<a id="sym-1151013"></a>

## FClientUser::OutputError

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 232 · function

```
void FClientUser::OutputError(const char * errBuf)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 232–235

```
234 Вызывает assert(false)
```

<a id="sym-1151014"></a>

## FClientUser::OutputIo

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 237 · function

```
void FClientUser::OutputIo(int FileId,const char * Command,const void * Payload,int PayloadLen)
```

AST · строки 237–243

```
239 Цикл с условием — while (!TryOutputIo(FileId, Command, Payload, PayloadLen))
241   Вызывает FlushOrExpandBuffer()
```

<a id="sym-1151015"></a>

## FClientUser::TryOutputIo

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 245 · function

```
bool FClientUser::TryOutputIo(int FileId,const char * Command,const void * Payload,int PayloadLen)
```

AST · строки 245–272

```
247 Объявляет — static const char CodeKey[] = "code";
248 Объявляет — static const char FileKey[] = "file";
249 Объявляет — static const char CommandKey[] = "command";
250 Объявляет — static const char PayloadKey[] = "payload";
252 Объявляет — static const char IoCode[] = "io";
254 Объявляет — unsigned int CommandLen = (unsigned int)strlen(Command);
255 Объявляет — unsigned int RecordLen = (unsigned int)(1 + MeasureStringField(CodeKey, IoCode) + MeasureIntField(FileKey) + MeasureStringField(CommandKey, CommandLen) + MeasureStringField(PayloadKey, PayloadLen) + 1);
256 Если (Length + RecordLen > MaxLength)
258   Возвращает false
261 Объявляет — unsigned char* Pos = Data + Length;
262 Записывает в *(Pos++) значение '{'
263 Записывает в Pos значение WriteStringField(Pos, CodeKey, IoCode)
264 Записывает в Pos значение WriteIntField(Pos, FileKey, FileId)
265 Записывает в Pos значение WriteStringField(Pos, CommandKey, Command, CommandLen)
266 Записывает в Pos значение WriteStringField(Pos, PayloadKey, (const char*)Payload, PayloadLen)
267 Записывает в *(Pos++) значение '0'
268 Вызывает assert(Pos == Data + Length + RecordLen)
270 Обновляет Length операцией += с RecordLen
271 Возвращает true
```

<a id="sym-1151016"></a>

## FClientUser::OutputInfo

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 274 · function

```
void FClientUser::OutputInfo(char InLevel,const char * InData)
```

AST · строки 274–280

```
276 Цикл с условием — while (!TryOutputInfo(InLevel, InData))
278   Вызывает FlushOrExpandBuffer()
```

<a id="sym-1151017"></a>

## FClientUser::TryOutputInfo

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 282 · function

```
bool FClientUser::TryOutputInfo(char InLevel,const char * InInfo)
```

AST · строки 282–307

```
284 Объявляет — static const char CodeKey[] = "code";
285 Объявляет — static const char LevelKey[] = "level";
286 Объявляет — static const char DataKey[] = "data";
288 Объявляет — static const char InfoCode[] = "info";
290 Объявляет — unsigned int InfoLen = (unsigned int)strlen(InInfo);
291 Объявляет — unsigned int RecordLen = 1 + MeasureStringField(CodeKey, InfoCode) + MeasureIntField(LevelKey) + MeasureStringField(DataKey, InfoLen) + 1;
292 Если (Length + RecordLen > MaxLength)
294   Возвращает false
297 Объявляет — unsigned char* Pos = Data + Length;
298 Записывает в *(Pos++) значение '{'
299 Записывает в Pos значение WriteStringField(Pos, CodeKey, InfoCode)
300 Записывает в Pos значение WriteIntField(Pos, LevelKey, InLevel)
301 Записывает в Pos значение WriteStringField(Pos, DataKey, InInfo, InfoLen)
302 Записывает в *(Pos++) значение '0'
303 Вызывает assert(Pos == Data + Length + RecordLen)
305 Обновляет Length операцией += с RecordLen
306 Возвращает true
```

<a id="sym-1151018"></a>

## FClientUser::OutputBinary

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 309 · function

```
void FClientUser::OutputBinary(const char * InData,int InLength)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 309–312

```
311 Вызывает assert(false)
```

<a id="sym-1151019"></a>

## FClientUser::OutputText

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 314 · function

```
void FClientUser::OutputText(const char * InData,int InLength)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 314–317

```
316 Вызывает assert(false)
```

<a id="sym-1151020"></a>

## FClientUser::OutputStat

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 319 · function

```
void FClientUser::OutputStat(StrDict * VarList)
```

AST · строки 319–329

```
321 Цикл с условием — while (!TryWriteRecord(VarList))
323   Вызывает FlushOrExpandBuffer()
325 Если (++Count > MaxCount)
327   Вызывает Flush()
```

<a id="sym-1151021"></a>

## FClientUser::MeasureStringField

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 332 · function

```
int FClientUser::MeasureStringField(const char (& Key)[KeyLen],int ValueLen)
```

AST · строки 332–335

```
334 Возвращает 10 + (KeyLen - 1) + ValueLen
```

<a id="sym-1151022"></a>

## FClientUser::MeasureStringField

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 338 · function

```
int FClientUser::MeasureStringField(const char (& Key)[KeyLen],const char (& Value)[ValueLen])
```

Возвращает результат MeasureStringField с аргументами Key, ValueLen - 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 338–341

```
340 Возвращает MeasureStringField(Key, ValueLen - 1)
```

<a id="sym-1151023"></a>

## FClientUser::MeasureIntField

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 344 · function

```
int FClientUser::MeasureIntField(const char (& Key)[KeyLen])
```

AST · строки 344–347

```
346 Возвращает 10 + (KeyLen - 1)
```

<a id="sym-1151024"></a>

## FClientUser::WriteStringField

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 350 · function

```
unsigned char * FClientUser::WriteStringField(unsigned char * Data,const char (& Key)[KeyLen],const char * Value,int ValueLen)
```

AST · строки 350–354

```
352 Записывает в Data значение WriteString(Data, Key)
353 Возвращает WriteString(Data, Value, ValueLen)
```

<a id="sym-1151025"></a>

## FClientUser::WriteStringField

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 357 · function

```
unsigned char * FClientUser::WriteStringField(unsigned char * Data,const char (& Key)[KeyLen],const char (& Value)[ValueLen])
```

AST · строки 357–361

```
359 Записывает в Data значение WriteString(Data, Key)
360 Возвращает WriteString(Data, Value)
```

<a id="sym-1151026"></a>

## FClientUser::WriteIntField

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 364 · function

```
unsigned char * FClientUser::WriteIntField(unsigned char * Data,const char (& Key)[KeyLen],int Value)
```

AST · строки 364–368

```
366 Записывает в Data значение WriteString(Data, Key)
367 Возвращает WriteInt(Data, Value)
```

<a id="sym-1151027"></a>

## FClientUser::WriteInt

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 370 · function

```
unsigned char * FClientUser::WriteInt(unsigned char * Data,int Value)
```

AST · строки 370–374

```
372 Записывает в *(Data++) значение 'i'
373 Возвращает WriteIntValue(Data, Value)
```

<a id="sym-1151028"></a>

## FClientUser::WriteIntValue

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 376 · function

```
unsigned char * FClientUser::WriteIntValue(unsigned char * Data,int Value)
```

AST · строки 376–383

```
378 Записывает в *(Data++) значение Value & 0xff
379 Записывает в *(Data++) значение (Value >> 8) & 0xff
380 Записывает в *(Data++) значение (Value >> 16) & 0xff
381 Записывает в *(Data++) значение (Value >> 24) & 0xff
382 Возвращает Data
```

<a id="sym-1151029"></a>

## FClientUser::WriteString

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 385 · function

```
unsigned char * FClientUser::WriteString(unsigned char * Data,const char * Text,int Length)
```

AST · строки 385–391

```
387 Записывает в *(Data++) значение 's'
388 Записывает в Data значение WriteIntValue(Data, Length)
389 Вызывает memcpy(Data, Text, Length)
390 Возвращает Data + Length
```

<a id="sym-1151030"></a>

## FClientUser::WriteString

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 394 · function

```
unsigned char * FClientUser::WriteString(unsigned char * Data,const char (& Text)[Length])
```

Возвращает результат WriteString с аргументами Data, Text, Length - 1. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 394–397

```
396 Возвращает WriteString(Data, Text, Length - 1)
```

<a id="sym-1151031"></a>

## FClientUser::TryWriteRecord

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 399 · function

```
bool FClientUser::TryWriteRecord(StrDict * VarList)
```

Возвращает результат TryWriteRecord с аргументами "stat", 4, VarList. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–402

```
401 Возвращает TryWriteRecord("stat", 4, VarList)
```

<a id="sym-1151032"></a>

## FClientUser::TryWriteRecord

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 404 · function

```
bool FClientUser::TryWriteRecord(const char * Code,unsigned int CodeLen,StrDict * VarList)
```

AST · строки 404–466

```
406 Объявляет — unsigned int Pos = Length;
409 Объявляет — unsigned char Prefix[] = { '{', 's', 4, 0, 0, 0, 'c', 'o', 'd', 'e', 's' };
410 Объявляет — unsigned int PrefixLen = sizeof(Prefix) / sizeof(Prefix[0]);
412 Если (Pos + PrefixLen + (unsigned int)sizeof(unsigned int) + CodeLen > MaxLength - 1)
414   Возвращает false
417 Вызывает memcpy(Data + Pos, Prefix, PrefixLen)
418 Обновляет Pos операцией += с PrefixLen
420 Вызывает memcpy(Data + Pos, &CodeLen, sizeof(CodeLen))
421 Обновляет Pos операцией += с sizeof(unsigned int)
423 Вызывает memcpy(Data + Pos, Code, CodeLen)
424 Обновляет Pos операцией += с CodeLen
426 Цикл — for (int Idx = 0;; Idx++)
428   Объявляет — StrRef Field;
429   Объявляет — StrRef Value;
430   Если (VarList->GetVar(Idx, Field, Value) == 0)
432     Выходит из ближайшего цикла или switch — break;
435   Объявляет — unsigned int FieldLength = Field.Length();
436   Объявляет — unsigned int ValueLength = Value.Length();
438   Если (Pos + 1 + 4 + FieldLength + 1 + 4 + ValueLength > MaxLength - 1)
440     Возвращает false
443   Записывает в Data[Pos] значение 's'
444   Операция — Pos++
446   Вызывает memcpy(Data + Pos, &FieldLength, sizeof(FieldLength))
447   Обновляет Pos операцией += с sizeof(FieldLength)
449   Вызывает memcpy(Data + Pos, Field.Text(), FieldLength)
450   Обновляет Pos операцией += с FieldLength
452   Записывает в Data[Pos] значение 's'
453   Операция — Pos++
455   Вызывает memcpy(Data + Pos, &ValueLength, sizeof(ValueLength))
456   Обновляет Pos операцией += с sizeof(ValueLength)
458   Вызывает memcpy(Data + Pos, Value.Text(), ValueLength)
459   Обновляет Pos операцией += с ValueLength
462 Записывает в Data[Pos++] значение '0'
464 Записывает в Length значение Pos
465 Возвращает true
```

<a id="sym-1151033"></a>

## FFileSys::FFileSys

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 478 · function

```
FFileSys::FFileSys(FileSysType InType,FClientUser & InUser)
```

AST · строки 478–483

```
479 Инициализирует — : Type(InType) , User(InUser)
482 Записывает в this->type значение InType
```

<a id="sym-1151034"></a>

## FFileSys::ChmodTimeHP

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 485 · function

```
void FFileSys::ChmodTimeHP(const DateTimeHighPrecision &,Error *)
```

Границы Ctags · строки 485–485

```
485 Пустое тело функции.
```

<a id="sym-1151035"></a>

## FFileSys::SetAttribute

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 486 · function

```
void FFileSys::SetAttribute(FileSysAttr,Error *)
```

Границы Ctags · строки 486–486

```
486 Пустое тело функции.
```

<a id="sym-1151036"></a>

## FFileSys::HasOnlyPerm

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 488 · function

```
bool FFileSys::HasOnlyPerm(FilePerm perms)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 488–488

```
488 Возвращает false
```

<a id="sym-1151037"></a>

## FFileSys::GetFd

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 489 · function

```
FD_PTR FFileSys::GetFd()
```

AST · строки 489–489

```
489 Возвращает FD_ERR
```

<a id="sym-1151038"></a>

## FFileSys::GetOwner

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 490 · function

```
int FFileSys::GetOwner()
```

AST · строки 490–490

```
490 Возвращает 0
```

<a id="sym-1151039"></a>

## FFileSys::GetSize

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 491 · function

```
offL_t FFileSys::GetSize()
```

AST · строки 491–491

```
491 Возвращает 0
```

<a id="sym-1151040"></a>

## FFileSys::Seek

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 492 · function

```
void FFileSys::Seek(offL_t offset,Error *)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 492–492

```
492 Вызывает assert(false)
```

<a id="sym-1151041"></a>

## FFileSys::Tell

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 493 · function

```
offL_t FFileSys::Tell()
```

AST · строки 493–493

```
493 Вызывает assert(false)
493 Возвращает 0
```

<a id="sym-1151042"></a>

## FFileSys::StatAccessTime

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 495 · function

```
int FFileSys::StatAccessTime()
```

AST · строки 495–495

```
495 Вызывает assert(false)
495 Возвращает 0
```

<a id="sym-1151043"></a>

## FFileSys::MakeLocalTemp

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 497 · function

```
void FFileSys::MakeLocalTemp(char * file)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 497–497

```
497 Вызывает assert(false)
```

<a id="sym-1151044"></a>

## FFileSys::SetDeleteOnClose

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 498 · function

```
void FFileSys::SetDeleteOnClose()
```

AST · строки 498–498

```
498 Пустое тело функции.
```

<a id="sym-1151045"></a>

## FFileSys::ClearDeleteOnClose

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 499 · function

```
void FFileSys::ClearDeleteOnClose()
```

AST · строки 499–499

```
499 Пустое тело функции.
```

<a id="sym-1151046"></a>

## FFileSys::ScanDir

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 500 · function

```
StrArray * FFileSys::ScanDir(Error * e)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 500–500

```
500 Возвращает nullptr
```

<a id="sym-1151047"></a>

## FFileSys::MkDir

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 502 · function

```
void FFileSys::MkDir(const StrPtr & p,Error * e)
```

AST · строки 502–502

```
502 Пустое тело функции.
```

<a id="sym-1151048"></a>

## FFileSys::PurgeDir

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 503 · function

```
void FFileSys::PurgeDir(const char * p,Error * e)
```

AST · строки 503–503

```
503 Пустое тело функции.
```

<a id="sym-1151049"></a>

## FFileSys::RmDir

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 504 · function

```
void FFileSys::RmDir(const StrPtr & p,Error * e)
```

AST · строки 504–504

```
504 Пустое тело функции.
```

<a id="sym-1151050"></a>

## FFileSys::ReadLine

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 505 · function

```
int FFileSys::ReadLine(StrBuf * buf,Error * e)
```

AST · строки 505–505

```
505 Возвращает 0
```

<a id="sym-1151051"></a>

## FFileSys::Open

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 507 · function

```
void FFileSys::Open(FileOpenMode mode,Error * e)
```

AST · строки 507–537

```
509 Записывает в this->mode значение mode
511 Объявляет — int PathLen = path.Length() + 1;
513 Объявляет — int BufferLen = PathLen + (sizeof(int) * 3);
515 Объявляет — char* Buffer = new char[BufferLen];
517 Объявляет — char* BufferEnd = Buffer;
518 Вызывает memcpy(BufferEnd, path.Text(), (size_t)PathLen)
519 Обновляет BufferEnd операцией += с PathLen
521 Объявляет — int TypeInt = (int)Type;
522 Вызывает memcpy(BufferEnd, &TypeInt, sizeof(int))
523 Обновляет BufferEnd операцией += с sizeof(int)
525 Объявляет — int ModeInt = (int)mode;
526 Вызывает memcpy(BufferEnd, &ModeInt, sizeof(int))
527 Обновляет BufferEnd операцией += с sizeof(int)
529 Объявляет — int PermsInt = (int)perms;
530 Вызывает memcpy(BufferEnd, &PermsInt, sizeof(int))
531 Обновляет BufferEnd операцией += с sizeof(int)
533 Записывает в FileId значение ++NextFileId
534 Вызывает User.OutputIo(FileId, "open", Buffer, BufferLen)
536 Операция — delete[] Buffer
```

<a id="sym-1151052"></a>

## FFileSys::Write

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 539 · function

```
void FFileSys::Write(const char * buf,int len,Error * e)
```

AST · строки 539–545

```
541 Вызывает User.OutputIo(FileId, "write", buf, len)
543 Если (checksum && len > 0)
544   Вызывает checksum->Update(StrRef(buf, len))
```

<a id="sym-1151053"></a>

## FFileSys::Read

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 547 · function

```
int FFileSys::Read(char * buf,int len,Error * e)
```

AST · строки 547–550

```
549 Возвращает 0
```

<a id="sym-1151054"></a>

## FFileSys::Close

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 552 · function

```
void FFileSys::Close(Error * e)
```

AST · строки 552–559

```
554 Если (FileId != -1)
556   Вызывает User.OutputIo(FileId, "close", nullptr, 0)
557   Записывает в FileId значение -1
```

<a id="sym-1151055"></a>

## FFileSys::Stat

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 561 · function

```
int FFileSys::Stat()
```

AST · строки 561–564

```
563 Возвращает 0
```

<a id="sym-1151056"></a>

## FFileSys::StatModTime

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 566 · function

```
int FFileSys::StatModTime()
```

AST · строки 566–569

```
568 Возвращает 0
```

<a id="sym-1151057"></a>

## FFileSys::StatModTimeHP

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 571 · function

```
void FFileSys::StatModTimeHP(DateTimeHighPrecision * modTime)
```

AST · строки 571–573

```
572 Пустое тело функции.
```

<a id="sym-1151058"></a>

## FFileSys::Truncate

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 575 · function

```
void FFileSys::Truncate(Error * e)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 575–578

```
577 Вызывает assert(false)
```

<a id="sym-1151059"></a>

## FFileSys::Truncate

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 580 · function

```
void FFileSys::Truncate(offL_t offset,Error * e)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 580–583

```
582 Вызывает assert(false)
```

<a id="sym-1151060"></a>

## FFileSys::Unlink

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 585 · function

```
void FFileSys::Unlink(Error * e=0)
```

AST · строки 585–588

```
587 Вызывает User.OutputIo(FileId, "unlink", path.Text(), path.Length())
```

<a id="sym-1151061"></a>

## FFileSys::Rename

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 590 · function

```
void FFileSys::Rename(FileSys * target,Error * e)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 590–593

```
592 Вызывает assert(false)
```

<a id="sym-1151062"></a>

## FFileSys::Chmod

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 595 · function

```
void FFileSys::Chmod(FilePerm perms,Error * e)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 595–598

```
597 Вызывает assert(false)
```

<a id="sym-1151063"></a>

## FFileSys::ChmodTime

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 600 · function

```
void FFileSys::ChmodTime(Error * e)
```

Передаёт управление assert с аргументами false. Сам вызов записан как отдельная инструкция.

AST · строки 600–603

```
602 Вызывает assert(false)
```

<a id="sym-1151064"></a>

## FUnzipFileSys::FUnzipFileSys

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 614 · function

```
FUnzipFileSys::FUnzipFileSys(FileSysType InType,FClientUser & InUser)
```

AST · строки 614–620

```
615 Инициализирует — : FFileSys(InType, InUser) , BufferSize(FFileSys::BufferSize())
618 Записывает в GzipInst значение nullptr
619 Записывает в Buffer значение nullptr
```

<a id="sym-1151065"></a>

## FUnzipFileSys::~FUnzipFileSys

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 622 · function

```
FUnzipFileSys::~FUnzipFileSys()
```

AST · строки 622–627

```
624 Вызывает Cleanup()
625 Операция — delete GzipInst
626 Операция — delete[] Buffer
```

<a id="sym-1151066"></a>

## FUnzipFileSys::Open

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 629 · function

```
void FUnzipFileSys::Open(FileOpenMode Mode,Error * Err)
```

AST · строки 629–640

```
631 Записывает в Buffer значение new char[BufferSize]
633 Записывает в GzipInst значение new Gzip()
634 Записывает в GzipInst->is значение Buffer
635 Записывает в GzipInst->ie значение Buffer
636 Записывает в GzipInst->os значение Buffer
637 Записывает в GzipInst->oe значение Buffer + BufferSize
639 Вызывает FFileSys::Open(Mode, Err)
```

<a id="sym-1151067"></a>

## FUnzipFileSys::Write

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 642 · function

```
void FUnzipFileSys::Write(const char * WriteBuf,int WriteLen,Error * e)
```

AST · строки 642–659

```
644 Записывает в GzipInst->is значение WriteBuf
645 Записывает в GzipInst->ie значение WriteBuf + WriteLen
647 Цикл — for (;;)
649   Если (GzipInst->OutputFull())
651     Вызывает FFileSys::Write(Buffer, (int)(GzipInst->os - Buffer), e)
652     Записывает в GzipInst->os значение Buffer
654   Если (e->Test() || !GzipInst->Uncompress(e) || GzipInst->InputEmpty())
656     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1151068"></a>

## FUnzipFileSys::Close

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 661 · function

```
void FUnzipFileSys::Close(Error * e)
```

AST · строки 661–670

```
663 Если (GzipInst && mode == FOM_WRITE && GzipInst->os > Buffer)
665   Вызывает FFileSys::Write(Buffer, (int)(GzipInst->os - Buffer), e)
666   Записывает в GzipInst->os значение Buffer
669 Вызывает FFileSys::Close(e)
```

<a id="sym-1151069"></a>

## FClientUser::File

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 675 · function

```
FileSys * FClientUser::File(FileSysType type)
```

AST · строки 675–692

```
677 Если (InterceptIo)
679   Если ((type & FST_C_MASK) == FST_C_GUNZIP)
681     Возвращает new FUnzipFileSys(type, *this)
683   Иначе
685     Возвращает new FFileSys(type, *this)
688 Иначе
690   Возвращает ClientUser::File(type)
```

<a id="sym-1151070"></a>

## FKeepAlive::IsAlive

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 699 · function

```
int FKeepAlive::IsAlive()
```

AST · строки 699–702

```
701 Возвращает Cancelled.load() ? 0 : 1
```

<a id="sym-1151071"></a>

## FClient::FClient

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 713 · function

```
FClient::FClient(FWriteBuffer * WriteBuffer,FOnBufferReadyFn * OnBufferReady)
```

AST · строки 713–717

```
714 Инициализирует — : User(WriteBuffer, OnBufferReady)
716 Записывает в AppVersion значение nullptr
```

<a id="sym-1151072"></a>

## FClient::~FClient

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 719 · function

```
FClient::~FClient()
```

AST · строки 719–725

```
721 Если (AppVersion != nullptr)
723   Вызывает free(AppVersion)
```

<a id="sym-1151073"></a>

## FClientGlobalInit::FClientGlobalInit

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 730 · function

```
FClientGlobalInit::FClientGlobalInit()
```

AST · строки 730–736

```
732 Объявляет — Error e;
733 Вызывает P4Libraries::Initialize(P4LIBRARIES_INIT_ALL, &e)
734 Вызывает signal(SIGINT, SIG_DFL)
735 Вызывает signaler.Disable()
```

<a id="sym-1151074"></a>

## Client_Create

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 739 · function

```
NATIVE_API FClient * Client_Create(const FSettings * Settings,FWriteBuffer * WriteBuffer,FOnBufferReadyFn * OnBufferReady)
```

AST · строки 739–788

```
741 Объявляет — static FClientGlobalInit GlobalInit;
743 Объявляет — FClient* Client = new FClient(WriteBuffer, OnBufferReady);
745 Если (Settings != nullptr)
747   Если (Settings->ServerAndPort != nullptr)
749     Вызывает Client->ClientApi.SetPort(Settings->ServerAndPort)
751   Если (Settings->User != nullptr)
753     Вызывает Client->ClientApi.SetUser(Settings->User)
755   Если (Settings->Password != nullptr)
757     Вызывает Client->ClientApi.SetPassword(Settings->Password)
759   Если (Settings->Host != nullptr)
761     Вызывает Client->ClientApi.SetHost(Settings->Host)
763   Если (Settings->Client != nullptr)
765     Вызывает Client->ClientApi.SetClient(Settings->Client)
767   Если (Settings->AppName != nullptr)
769     Вызывает Client->ClientApi.SetProg(Settings->AppName)
771   Если (Settings->AppVersion != nullptr)
773     Записывает в Client->AppVersion значение strdup(Settings->AppVersion)
776 Вызывает Client->ClientApi.SetProtocol("tag", "")
777 Вызывает Client->ClientApi.SetProtocol("unicode", "")
779 Объявляет — Error Err;
780 Вызывает Client->ClientApi.Init(&Err)
781 Вызывает Client->ClientApi.SetBreak(&Client->KeepAlive)
782 Вызывает Client->User.HandleError(&Err)
783 Вызывает Client->User.Flush()
785 Вызывает GlobalCharSet::Set(CharSetApi::UTF_8)
787 Возвращает Client
```

<a id="sym-1151075"></a>

## Client_Command

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 790 · function

```
NATIVE_API void Client_Command(FClient * Client,const char * Func,int ArgCount,const char ** Args,const char * InputData,int InputLength,const char * promptResponse,bool InterceptIo)
```

AST · строки 790–809

```
792 Если (Client->AppVersion != nullptr)
794   Вызывает Client->ClientApi.SetVersion(Client->AppVersion)
797 Вызывает Client->KeepAlive.Cancelled.store(false)
798 Записывает в Client->User.InterceptIo значение InterceptIo
799 Записывает в Client->User.Func значение Func
800 Вызывает Client->User.SetInputBuffer(InputData, InputLength)
801 Записывает в Client->User.PromptResponse значение promptResponse
802 Вызывает Client->ClientApi.SetArgv(ArgCount, (char* const*)Args)
803 Вызывает Client->ClientApi.Run(Func, &Client->User)
804 Вызывает Client->User.Flush()
805 Записывает в Client->User.PromptResponse значение nullptr
806 Вызывает Client->User.SetInputBuffer(nullptr, 0)
807 Записывает в Client->User.Func значение nullptr
808 Записывает в Client->User.InterceptIo значение false
```

<a id="sym-1151076"></a>

## Client_CancelCommand

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 811 · function

```
NATIVE_API void Client_CancelCommand(FClient * Client)
```

Передаёт управление Client->KeepAlive.Cancelled.store с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 811–814

```
813 Вызывает Client->KeepAlive.Cancelled.store(true)
```

<a id="sym-1151077"></a>

## Client_Destroy

Source/Programs/Shared/EpicGames.Perforce.Native/Client.cpp, строка 816 · function

```
NATIVE_API void Client_Destroy(FClient * Client)
```

AST · строки 816–822

```
818 Объявляет — Error Err;
819 Вызывает Client->ClientApi.Final(&Err)
820 Вызывает Client->User.HandleError(&Err)
821 Операция — delete Client
```

<a id="sym-1151078"></a>

## Gzip::Gzip

Source/Programs/Shared/EpicGames.Perforce.Native/ThirdParty/gzip.h, строка 42 · prototype

```
Gzip::Gzip()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151079"></a>

## Gzip::~Gzip

Source/Programs/Shared/EpicGames.Perforce.Native/ThirdParty/gzip.h, строка 43 · prototype

```
Gzip::~Gzip()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151080"></a>

## Gzip::Compress

Source/Programs/Shared/EpicGames.Perforce.Native/ThirdParty/gzip.h, строка 45 · prototype

```
int Gzip::Compress(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151081"></a>

## Gzip::Uncompress

Source/Programs/Shared/EpicGames.Perforce.Native/ThirdParty/gzip.h, строка 46 · prototype

```
int Gzip::Uncompress(Error * e)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151082"></a>

## Gzip::InputEmpty

Source/Programs/Shared/EpicGames.Perforce.Native/ThirdParty/gzip.h, строка 53 · function

```
int Gzip::InputEmpty()
```

AST · строки 53–53

```
53 Возвращает is && is == ie
```

<a id="sym-1151083"></a>

## Gzip::OutputFull

Source/Programs/Shared/EpicGames.Perforce.Native/ThirdParty/gzip.h, строка 54 · function

```
int Gzip::OutputFull()
```

Результат определяет оператор == для левого операнда os и правого операнда oe.

AST · строки 54–54

```
54 Возвращает os == oe
```

<a id="sym-1151084"></a>

## uba::HttpServer::HttpServer

Source/Programs/UnrealBuildAccelerator/CacheService/Private/UbaHttpServer.h, строка 13 · prototype

```
uba::HttpServer::HttpServer(LogWriter & logWriter,NetworkBackend & backend,const tchar * name=TC ("UbaHttpServer"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151085"></a>

## uba::HttpServer::AddCommandHandler

Source/Programs/UnrealBuildAccelerator/CacheService/Private/UbaHttpServer.h, строка 16 · prototype

```
void uba::HttpServer::AddCommandHandler(const CommandHandler & handler)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151086"></a>

## uba::HttpServer::StartListen

Source/Programs/UnrealBuildAccelerator/CacheService/Private/UbaHttpServer.h, строка 18 · prototype

```
bool uba::HttpServer::StartListen(u16 port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151087"></a>

## uba::HttpServer::ReceiveHeader

Source/Programs/UnrealBuildAccelerator/CacheService/Private/UbaHttpServer.h, строка 21 · prototype

```
bool uba::HttpServer::ReceiveHeader(void * context,const Guid & connectionUid,u8 * headerData,void * & outBodyContext,u8 * & outBodyData,u32 & outBodySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151088"></a>

## uba::HttpServer::ReceiveBody

Source/Programs/UnrealBuildAccelerator/CacheService/Private/UbaHttpServer.h, строка 22 · prototype

```
bool uba::HttpServer::ReceiveBody(void * context,bool recvError,u8 * headerData,void * bodyContext,u8 * bodyData,u32 bodySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151089"></a>

## uba::Client::Init

Source/Programs/UnrealBuildAccelerator/Cli/Private/UbaClient.h, строка 29 · function

```
bool uba::Client::Init(const ClientInitInfo & info)
```

AST · строки 29–95

```
31 Записывает в networkBackend значение &info.networkBackend
32 Записывает в networkBackendMem значение new NetworkBackendMemory(info.logWriter)
33 Объявляет — bool ctorSuccess = true;
34 Объявляет — NetworkClientCreateInfo ncci(info.logWriter);
35 Записывает в ncci.workerCount значение Min(info.maxProcessorCount, 8u)
36 Записывает в networkClient значение new NetworkClient(ctorSuccess, ncci)
37 Если (!ctorSuccess)
38   Возвращает false
40 Объявляет — StringBuffer<> clientRootDir;
41 Вызывает clientRootDir.Append(info.rootDir)
42 Если (info.addDirSuffix)
43   Вызывает clientRootDir.Append("Agent").AppendValue(info.index)
45 Объявляет — StorageClientCreateInfo storageClientInfo(*networkClient, clientRootDir.data);
46 Записывает в storageClientInfo.zone значение info.zone
47 Записывает в storageClientInfo.getProxyBackendCallback значение [](void* ud, const tchar* h) -> NetworkBackend& { return ((Client*)ud)->GetProxyBackend(h); }
48 Записывает в storageClientInfo.getProxyBackendUserData значение this
49 Записывает в storageClientInfo.startProxyCallback значение [](void* ud, u16 p, const Guid& ssu) { return ((Client*)ud)->StartProxy(p, ssu); }
50 Записывает в storageClientInfo.startProxyUserData значение this
51 Записывает в storageClient значение new StorageClient(storageClientInfo)
53 Вызывает storageClient->LoadCasTable(false)
55 Вызывает storageClient->Start()
57 Если (info.createSession)
59   Объявляет — SessionClientCreateInfo sessionClientInfo(*storageClient, *networkClient, info.logWriter);
60   Записывает в sessionClientInfo.maxProcessCount значение info.maxProcessorCount
61   Записывает в sessionClientInfo.rootDir значение clientRootDir.data
62   Записывает в sessionClientInfo.deleteSessionsOlderThanSeconds значение 1
63   Вызывает sessionClientInfo.name.Append("Agent").AppendValue(info.index)
64   Записывает в sessionClientInfo.useDependencyCrawler значение info.useDependencyCrawler
66   Записывает в sessionClient значение new SessionClient(sessionClientInfo)
67   Вызывает sessionClient->Start()
70 Записывает в m_host значение info.host
71 Записывает в m_port значение info.port
73 Если (!networkClient->Connect(*networkBackend, m_host.c_str(), m_port))
74   Возвращает false
76 Вызывает m_loopDone.Create(EventResetType_Manual)
77 Если (sessionClient)
79   Вызывает m_loop.Start([this]() { u32 timeoutMs = 0; while (!m_loopDone.IsSet(timeoutMs)) { timeoutMs = 1000; u32 desiredConnections = sessionClient->GetDesiredConnectionCount(); if (desiredConnections <= networkClient->GetConnectionCount()) continue; networkClient->Connect(*networkBackend, m_host.c_str(), m_port); timeoutMs = 0; } return 0; }, TC("UbaClLoop"))
94 Возвращает true
```

<a id="sym-1151090"></a>

## uba::Client::Init::__anonaeb864a80102

Source/Programs/UnrealBuildAccelerator/Cli/Private/UbaClient.h, строка 47 · function

```
NetworkBackend & uba::Client::Init::__anonaeb864a80102(void* ud, const tchar* h)
```

Лямбда AST · строки 47–47

```
47 Захват лямбды — []
47 Возвращает ((Client*)ud)->GetProxyBackend(h)
```

<a id="sym-1151091"></a>

## uba::Client::Init::__anonaeb864a80202

Source/Programs/UnrealBuildAccelerator/Cli/Private/UbaClient.h, строка 49 · function

```
uba::Client::Init::__anonaeb864a80202(void* ud, u16 p, const Guid& ssu)
```

Лямбда AST · строки 49–49

```
49 Захват лямбды — []
49 Возвращает ((Client*)ud)->StartProxy(p, ssu)
```

<a id="sym-1151092"></a>

## uba::Client::Init::__anonaeb864a80302

Source/Programs/UnrealBuildAccelerator/Cli/Private/UbaClient.h, строка 80 · function

```
uba::Client::Init::__anonaeb864a80302()
```

Лямбда AST · строки 80–92

```
79 Захват лямбды — [this]
81 Объявляет — u32 timeoutMs = 0;
82 Цикл с условием — while (!m_loopDone.IsSet(timeoutMs))
84   Записывает в timeoutMs значение 1000
85   Объявляет — u32 desiredConnections = sessionClient->GetDesiredConnectionCount();
86   Если (desiredConnections <= networkClient->GetConnectionCount())
87     Переходит к следующей итерации — continue;
88   Вызывает networkClient->Connect(*networkBackend, m_host.c_str(), m_port)
89   Записывает в timeoutMs значение 0
91 Возвращает 0
```

<a id="sym-1151093"></a>

## uba::Client::StartProxy

Source/Programs/UnrealBuildAccelerator/Cli/Private/UbaClient.h, строка 97 · function

```
bool uba::Client::StartProxy(u16 proxyPort,const Guid & storageServerUid)
```

AST · строки 97–118

```
99 Объявляет — NetworkServerCreateInfo nsci(networkClient->GetLogWriter());
100 Записывает в nsci.workerCount значение 192
101 Записывает в nsci.receiveTimeoutSeconds значение 60
103 Объявляет — StringBuffer<256> prefix;
104 Вызывает prefix.Append(TCV("UbaProxyServer (")).Append(GuidToString(networkClient->GetUid()).str).Append(')')
105 Записывает в serverPrefix значение prefix.data
106 Объявляет — bool ctorSuccess = true;
107 Записывает в proxyNetworkServer значение new NetworkServer(ctorSuccess, nsci, serverPrefix.c_str())
108 Если (!ctorSuccess)
110   Операция — delete proxyNetworkServer
111   Возвращает false
113 Объявляет — StorageProxyCreateInfo proxyInfo { *proxyNetworkServer, *networkClient, storageServerUid, TC("Wooohoo"), storageClient };
114 Записывает в proxyStorage значение new StorageProxy(proxyInfo)
115 Вызывает proxyNetworkServer->StartListen(*networkBackendMem, proxyPort)
116 Вызывает proxyNetworkServer->StartListen(*networkBackend, proxyPort)
117 Возвращает true
```

<a id="sym-1151094"></a>

## uba::Client::GetProxyBackend

Source/Programs/UnrealBuildAccelerator/Cli/Private/UbaClient.h, строка 120 · function

```
NetworkBackend & uba::Client::GetProxyBackend(const tchar * host)
```

Границы Ctags · строки 120–123

```
122 Возвращает Equals(host, TC("inprocess")) ? *networkBackendMem : *networkBackend
```

<a id="sym-1151095"></a>

## uba::Client::~Client

Source/Programs/UnrealBuildAccelerator/Cli/Private/UbaClient.h, строка 125 · function

```
uba::Client::~Client()
```

AST · строки 125–146

```
127 Если (m_loopDone.IsCreated())
129   Вызывает m_loopDone.Set()
130   Вызывает m_loop.Wait()
132 Если (proxyNetworkServer)
133   Вызывает proxyNetworkServer->DisconnectClients()
134 Если (storageClient)
135   Вызывает storageClient->StopProxy()
136 Если (sessionClient)
137   Вызывает sessionClient->Stop()
138 Если (networkClient)
139   Вызывает networkClient->Disconnect()
140 Операция — delete proxyStorage
141 Операция — delete proxyNetworkServer
142 Операция — delete sessionClient
143 Операция — delete storageClient
144 Операция — delete networkClient
145 Операция — delete networkBackendMem
```

<a id="sym-1151096"></a>

## uba::ObjectFileCoff::ObjectFileCoff

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileCoff.h, строка 13 · prototype

```
uba::ObjectFileCoff::ObjectFileCoff()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151097"></a>

## uba::ObjectFileCoff::Parse

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileCoff.h, строка 14 · prototype

```
bool uba::ObjectFileCoff::Parse(Logger & logger,ObjectFileParseMode parseMode,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151098"></a>

## uba::ObjectFileCoff::CreateExtraFile

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileCoff.h, строка 16 · prototype

```
bool uba::ObjectFileCoff::CreateExtraFile(Logger & logger,const StringView & platform,MemoryBlock & memoryBlock,const AllExternalImports & allExternalImports,const AllInternalImports & allInternalImports,const UnorderedExports & allSharedExports,const UnorderedExports & allExplicitExports,bool includeExportsInFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151099"></a>

## uba::ObjectFileCoff::ParseExports

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileCoff.h, строка 21 · prototype

```
bool uba::ObjectFileCoff::ParseExports(UnorderedExports & outExports)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151100"></a>

## uba::ObjectFileCoff::ParseAllSymbols

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileCoff.h, строка 22 · prototype

```
void uba::ObjectFileCoff::ParseAllSymbols()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151101"></a>

## uba::IsCoffFile

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileCoff.h, строка 41 · prototype

```
bool uba::IsCoffFile(const u8 * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151102"></a>

## uba::ObjectFileElf::ObjectFileElf

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileElf.h, строка 12 · prototype

```
uba::ObjectFileElf::ObjectFileElf()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151103"></a>

## uba::ObjectFileElf::Parse

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileElf.h, строка 13 · prototype

```
bool uba::ObjectFileElf::Parse(Logger & logger,ObjectFileParseMode parseMode,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151104"></a>

## uba::ObjectFileElf::CreateExtraFile

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileElf.h, строка 15 · prototype

```
bool uba::ObjectFileElf::CreateExtraFile(Logger & logger,const StringView & platform,MemoryBlock & memoryBlock,const AllExternalImports & allExternalImports,const AllInternalImports & allInternalImports,const AllExports & allExports,bool includeExportsInFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151105"></a>

## uba::IsElfFile

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileElf.h, строка 23 · prototype

```
bool uba::IsElfFile(const u8 * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151106"></a>

## uba::ObjectFileImportLib::Parse

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileImportLib.h, строка 12 · prototype

```
bool uba::ObjectFileImportLib::Parse(Logger & logger,ObjectFileParseMode parseMode,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151107"></a>

## uba::ObjectFileImportLib::GetLibName

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileImportLib.h, строка 13 · prototype

```
const char * uba::ObjectFileImportLib::GetLibName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151108"></a>

## uba::IsImportLib

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileImportLib.h, строка 20 · prototype

```
bool uba::IsImportLib(const u8 * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151109"></a>

## uba::ObjectFileLLVMIR::ObjectFileLLVMIR

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileLLVMIR.h, строка 13 · prototype

```
uba::ObjectFileLLVMIR::ObjectFileLLVMIR()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151110"></a>

## uba::ObjectFileLLVMIR::~ObjectFileLLVMIR

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileLLVMIR.h, строка 14 · prototype

```
uba::ObjectFileLLVMIR::~ObjectFileLLVMIR()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151111"></a>

## uba::ObjectFileLLVMIR::Parse

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileLLVMIR.h, строка 16 · prototype

```
bool uba::ObjectFileLLVMIR::Parse(Logger & logger,ObjectFileParseMode parseMode,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151112"></a>

## uba::ObjectFileLLVMIR::ParseBlock

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileLLVMIR.h, строка 30 · prototype

```
bool uba::ObjectFileLLVMIR::ParseBlock(Logger & logger,BitStreamReader & reader,BlockInfo & blockInfo,u32 blockId,u32 indent)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151113"></a>

## uba::ObjectFileLLVMIR::AddType

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileLLVMIR.h, строка 34 · prototype

```
void uba::ObjectFileLLVMIR::AddType(u32 typeCode,const Vector<u64> & ops)
```

Комментарий исходника

```
Resolves a TYPE_BLOCK record (in stream order) to its byte size, used to give GLOBALVAR exports a real
st_size. Copy relocations against a data symbol require a non-zero size, which bitcode otherwise omits.
```

<a id="sym-1151114"></a>

## uba::IsLLVMIRFile

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileLLVMIR.h, строка 61 · prototype

```
bool uba::IsLLVMIRFile(const u8 * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151115"></a>

## uba::ObjectFileMachO::ObjectFileMachO

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileMachO.h, строка 12 · prototype

```
uba::ObjectFileMachO::ObjectFileMachO()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151116"></a>

## uba::ObjectFileMachO::Parse

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileMachO.h, строка 13 · prototype

```
bool uba::ObjectFileMachO::Parse(Logger & logger,ObjectFileParseMode parseMode,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151117"></a>

## uba::IsMachOFile

Source/Programs/UnrealBuildAccelerator/Common/Private/UbaObjectFileMachO.h, строка 22 · prototype

```
bool uba::IsMachOFile(const u8 * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151118"></a>

## uba::Cloud::QueryToken

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaAWS.h, строка 65 · function

```
bool uba::Cloud::QueryToken(Logger & logger,const tchar * rootDir)
```

AST · строки 65–104

```
67 Перебор — for (auto& provider : g_providers)
69   Если (IsNotCloud(logger, rootDir, provider.name))
70     Переходит к следующей итерации — continue;
72   Объявляет — HttpConnection http;
73   Вызывает http.SetConnectTimeout(200)
75   Объявляет — u32 statusCode = 0;
79   Объявляет — StringBuffer<1024> token;
80   Вызывает token.Append(provider.tokenPrefix)
82   Если (!http.Query(logger, provider.tokenCommand, token, statusCode, g_imdsHost, provider.tokenImds, provider.tokenHeader, 250))
84     Вызывает WriteIsNotCloud(logger, rootDir, provider.name)
85     Переходит к следующей итерации — continue;
87   Вызывает token.Append("\r\n")
89   Ветка препроцессора — #if PLATFORM_WINDOWS
90     Объявляет — char tokenString[1024];
91     Объявляет — size_t tokenStringLen;
92     Вызывает wcstombs_s(&tokenStringLen, tokenString, sizeof_array(tokenString), token.data, _TRUNCATE)
93     Записывает в m_tokenString значение tokenString
94     Ветка препроцессора — #else
95       Записывает в m_tokenString значение token.data
98   Записывает в m_provider значение &provider
100   Возвращает true
103 Возвращает false
```

<a id="sym-1151119"></a>

## uba::Cloud::QueryInformation

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaAWS.h, строка 106 · function

```
bool uba::Cloud::QueryInformation(Logger & logger,StringBufferBase & outExtraInfo,const tchar * rootDir)
```

AST · строки 106–147

```
108 Если (!QueryToken(logger, rootDir))
109   Возвращает false
111 Объявляет — HttpConnection http;
112 Вызывает http.SetConnectTimeout(200)
114 Объявляет — u32 statusCode = 0;
118 Объявляет — StringBuffer<512> instanceId;
119 Если (!http.Query(logger, "GET", instanceId, statusCode, g_imdsHost, m_provider->instanceIdImds, m_tokenString.c_str()))
120   Возвращает false
122 Вызывает outExtraInfo.Append(TCV(", ")).Append(m_provider->name).Append(TCV(": ")).Append(instanceId)
124 Если (m_provider->instanceLifeCycleImds)
126   Объявляет — StringBuffer<32> instanceLifeCycle;
127   Если (http.Query(logger, "GET", instanceLifeCycle, statusCode, g_imdsHost, m_provider->instanceLifeCycleImds, m_tokenString.c_str()))
129     Вызывает outExtraInfo.Append(' ').Append(instanceLifeCycle)
130     Записывает в m_isSpot значение instanceLifeCycle.Contains(TC("spot"))
134 Если (m_provider->autoScalingLifeCycleStateImds)
136   Объявляет — StringBuffer<32> autoscaling;
137   Если (http.Query(logger, "GET", autoscaling, statusCode, g_imdsHost, m_provider->autoScalingLifeCycleStateImds, m_tokenString.c_str()) && statusCode == 200)
139     Вызывает outExtraInfo.Append(m_isSpot ? '/' : ' ').Append(TCV("autoscale"))
140     Записывает в m_isAutoscaling значение true
144 Если (!QueryAvailabilityZone(logger, nullptr))
145   Возвращает false
146 Возвращает true
```

<a id="sym-1151120"></a>

## uba::Cloud::QueryAvailabilityZone

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaAWS.h, строка 149 · function

```
bool uba::Cloud::QueryAvailabilityZone(Logger & logger,const tchar * rootDir)
```

AST · строки 149–170

```
151 Если (rootDir && !QueryToken(logger, rootDir))
152   Возвращает false
153 Если (!m_provider->availabilityZoneImds)
154   Возвращает false
156 Объявляет — HttpConnection http;
157 Вызывает http.SetConnectTimeout(200)
159 Объявляет — StringBuffer<128> availabilityZone;
160 Объявляет — u32 statusCode = 0;
161 Если (!http.Query(logger, "GET", availabilityZone, statusCode, g_imdsHost, m_provider->availabilityZoneImds, m_tokenString.c_str()))
162   Возвращает false
164 Объявляет — const tchar* zone = availabilityZone.data;
165 Если (const tchar* lastSlash = TStrrchr(zone, '/'))
166   Записывает в zone значение lastSlash + 1
168 Записывает в m_availabilityZone значение zone
169 Возвращает true
```

<a id="sym-1151121"></a>

## uba::Cloud::IsNotCloud

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaAWS.h, строка 173 · function

```
bool uba::Cloud::IsNotCloud(Logger & logger,const tchar * rootDir,const tchar * provider)
```

AST · строки 173–180

```
175 Объявляет — StringBuffer<512> file;
176 Вызывает file.Append(rootDir).EnsureEndsWithSlash().Append(TCV(".isNot")).Append(provider)
177 Если (FileExists(logger, file.data))
178   Возвращает true
179 Возвращает false
```

<a id="sym-1151122"></a>

## uba::Cloud::WriteIsNotCloud

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaAWS.h, строка 182 · function

```
bool uba::Cloud::WriteIsNotCloud(Logger & logger,const tchar * rootDir,const tchar * provider)
```

AST · строки 182–192

```
184 Объявляет — StringBuffer<512> file;
185 Вызывает file.Append(rootDir).EnsureEndsWithSlash().Append(TCV(".isNot")).Append(provider)
186 Объявляет — FileAccessor f(logger, file.data);
187 Если (!f.CreateWrite())
188   Возвращает false
189 Если (!f.Close())
190   Возвращает false
191 Возвращает false
```

<a id="sym-1151123"></a>

## uba::Cloud::GetProvider

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaAWS.h, строка 194 · function

```
const tchar * uba::Cloud::GetProvider() const
```

AST · строки 194–199

```
196 Если (!m_provider)
197   Возвращает TC("")
198 Возвращает m_provider->name
```

<a id="sym-1151124"></a>

## uba::Cloud::IsTerminating

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaAWS.h, строка 201 · function

```
bool uba::Cloud::IsTerminating(Logger & logger,StringBufferBase & outReason,u64 & outTerminationTimeMs)
```

AST · строки 201–251

```
203 Объявляет — HttpConnection http;
205 Записывает в outTerminationTimeMs значение 0
206 Если (m_isSpot)
208   Объявляет — StringBuffer<1024> content;
209   Объявляет — u32 statusCode = 0;
210   Если (http.Query(logger, "GET", content, statusCode, g_imdsHost, g_imdsSpotInstanceAction, m_tokenString.c_str()) && statusCode == 200)
212     Вызывает outReason.Append(TCV("AWS spot instance interruption"))
213     Возвращает true
217 Если (m_isAutoscaling)
219   Объявляет — StringBuffer<1024> content;
220   Объявляет — u32 statusCode = 0;
221   Если (http.Query(logger, "GET", content, statusCode, g_imdsHost, g_imdsAutoScalingLifeCycleState, m_tokenString.c_str()) && statusCode == 200)
228     Если (!content.Contains(TC("InService")))
231       Вызывает outReason.Append(TCV("AWS autoscale rebalancing"))
232       Возвращает true
237 Если (m_provider && m_provider->maintenanceEventImds)
239   Объявляет — StringBuffer<1024> content;
240   Объявляет — u32 statusCode = 0;
241   Если (http.Query(logger, "GET", content, statusCode, g_imdsHost, m_provider->maintenanceEventImds, m_tokenString.c_str()) && statusCode == 200)
243     Если (!content.IsEmpty() && !content.Equals(TCV("NONE")))
245       Вызывает outReason.Append(TCV("Google cloud instance interruption (")).Append(content).Append(')')
246       Возвращает true
250 Возвращает false
```

<a id="sym-1151125"></a>

## uba::Cloud::GetAvailabilityZone

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaAWS.h, строка 253 · function

```
const tchar * uba::Cloud::GetAvailabilityZone()
```

Возвращает результат m_availabilityZone.c_str без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает m_availabilityZone.c_str()
```

<a id="sym-1151126"></a>

## uba::ExpandEnvironmentVariables

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaApplication.h, строка 10 · function

```
bool uba::ExpandEnvironmentVariables(StringBufferBase & str,const Function<bool (const tchar *)> & errorFunc)
```

AST · строки 10–43

```
12 Объявляет — StringBuffer<> expandedDir;
13 Объявляет — u64 offset = 0;
14 Цикл с условием — while (true)
16   Объявляет — const tchar* begin = str.First('%', offset);
17   Если (!begin)
19     Вызывает expandedDir.Append(str.data + offset)
20     Вызывает str.Clear().Append(expandedDir)
21     Выходит из ближайшего цикла или switch — break;
23   Объявляет — u64 beginOffset = begin - str.data;
24   Объявляет — const tchar* end = str.First('%', beginOffset + 1);
25   Если (!end)
26     Возвращает errorFunc(TC("Missing closing % for environment variable in dir path"))
27   Объявляет — u64 endOffset = end - str.data;
28   Объявляет — StringBuffer<256> var;
29   Вызывает var.Append(begin + 1, endOffset - beginOffset - 1)
30   Объявляет — StringBuffer<> value;
31   Записывает в value.count значение GetEnvironmentVariableW(var.data, value.data, value.capacity)
32   Если (!value.count)
34     Объявляет — StringBuffer<256> err;
35     Вызывает err.Appendf(TC("Can't find environment variable %s used in dir path"), var.data)
36     Возвращает errorFunc(err.data)
39   Вызывает expandedDir.Append(str.data + offset, beginOffset - offset).Append(value)
40   Записывает в offset значение endOffset + 1
42 Возвращает true
```

<a id="sym-1151127"></a>

## uba::Bottleneck::Bottleneck

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBottleneck.h, строка 20 · function

```
uba::Bottleneck::Bottleneck(u32 mc)
```

AST · строки 20–20

```
20 Инициализирует — : m_maxCount(mc)
20 Пустое тело функции.
```

<a id="sym-1151128"></a>

## uba::Bottleneck::Enter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBottleneck.h, строка 22 · function

```
void uba::Bottleneck::Enter(BottleneckTicket & ticket,Timer & timer)
```

AST · строки 22–44

```
24 Если (TryEnter())
25   Завершает вызов без значения
27 Вызывает SCOPED_FUTEX(m_lock, lock)
28 Если (TryEnter())
29   Завершает вызов без значения
31 Если (!m_first)
32   Записывает в m_first значение &ticket
33 Иначе
34   Записывает в m_last->next значение &ticket
35 Записывает в m_last значение &ticket
37 Если (!ticket.ev.IsCreated())
38   Вызывает ticket.ev.Create(EventResetType_Auto)
40 Вызывает lock.Leave()
42 Объявляет — TimerScope ts(timer);
43 Вызывает ticket.ev.IsSet()
```

<a id="sym-1151129"></a>

## uba::Bottleneck::TryEnter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBottleneck.h, строка 46 · function

```
bool uba::Bottleneck::TryEnter()
```

AST · строки 46–53

```
48 Объявляет — u32 ac = m_activeCount.load(std::memory_order_relaxed);
49 Цикл с условием — while (ac < m_maxCount)
50   Если (m_activeCount.compare_exchange_weak(ac, ac + 1, std::memory_order_acquire, std::memory_order_relaxed))
51     Возвращает true
52 Возвращает false
```

<a id="sym-1151130"></a>

## uba::Bottleneck::Leave

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBottleneck.h, строка 55 · function

```
void uba::Bottleneck::Leave(BottleneckTicket & ticket)
```

AST · строки 55–69

```
57 Вызывает SCOPED_FUTEX(m_lock, lock)
58 Объявляет — BottleneckTicket* first = m_first;
59 Если (!first)
61   Вызывает UBA_ASSERT(m_activeCount.load(std::memory_order_relaxed) > 0)
62   Вызывает m_activeCount.fetch_sub(1, std::memory_order_release)
63   Завершает вызов без значения
65 Записывает в m_first значение first->next
66 Если (!m_first)
67   Записывает в m_last значение nullptr
68 Вызывает first->ev.Set()
```

<a id="sym-1151131"></a>

## uba::Bottleneck::GetMaxCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBottleneck.h, строка 71 · function

```
u32 uba::Bottleneck::GetMaxCount() const
```

AST · строки 71–71

```
71 Возвращает m_maxCount
```

<a id="sym-1151132"></a>

## uba::BottleneckScope::BottleneckScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBottleneck.h, строка 83 · function

```
uba::BottleneckScope::BottleneckScope(Bottleneck & b,Timer & timer)
```

AST · строки 83–83

```
83 Инициализирует — : bottleneck(b)
83 Вызывает b.Enter(ticket, timer)
```

<a id="sym-1151133"></a>

## uba::BottleneckScope::~BottleneckScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBottleneck.h, строка 84 · function

```
uba::BottleneckScope::~BottleneckScope()
```

Передаёт управление bottleneck.Leave с аргументами ticket. Сам вызов записан как отдельная инструкция.

AST · строки 84–84

```
84 Вызывает bottleneck.Leave(ticket)
```

<a id="sym-1151134"></a>

## uba::BufferCache::Pop

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 15 · prototype

```
u8 * uba::BufferCache::Pop()
```

[Разбор связанной реализации](symbols-1152.md#sym-1151142)

<a id="sym-1151135"></a>

## uba::BufferCache::Push

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 16 · prototype

```
void uba::BufferCache::Push(u8 * slot)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151143)

<a id="sym-1151136"></a>

## uba::BufferCache::BufferCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 18 · prototype

```
uba::BufferCache::BufferCache(u32 bufferSize)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151144)

<a id="sym-1151137"></a>

## uba::BufferCache::~BufferCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 19 · prototype

```
uba::BufferCache::~BufferCache()
```

[Разбор связанной реализации](symbols-1152.md#sym-1151145)

<a id="sym-1151138"></a>

## uba::BinaryWriterUsingCache::BinaryWriterUsingCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 30 · function

```
uba::BinaryWriterUsingCache::BinaryWriterUsingCache(BufferCache & cache)
```

AST · строки 30–30

```
30 Инициализирует — : BinaryWriter(cache.Pop(), 0, cache.m_bufferSize), m_cache(cache)
30 Пустое тело функции.
```

<a id="sym-1151139"></a>

## uba::BinaryWriterUsingCache::~BinaryWriterUsingCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 31 · function

```
uba::BinaryWriterUsingCache::~BinaryWriterUsingCache()
```

Передаёт управление m_cache.Push с аргументами m_begin. Сам вызов записан как отдельная инструкция.

AST · строки 31–31

```
31 Вызывает m_cache.Push(m_begin)
```

<a id="sym-1151140"></a>

## uba::BinaryReaderUsingCache::BinaryReaderUsingCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 37 · function

```
uba::BinaryReaderUsingCache::BinaryReaderUsingCache(BufferCache & cache)
```

AST · строки 37–37

```
37 Инициализирует — : BinaryReader(cache.Pop(), 0, cache.m_bufferSize), m_cache(cache)
37 Пустое тело функции.
```

<a id="sym-1151141"></a>

## uba::BinaryReaderUsingCache::~BinaryReaderUsingCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 38 · function

```
uba::BinaryReaderUsingCache::~BinaryReaderUsingCache()
```

AST · строки 38–38

```
38 Вызывает m_cache.Push(const_cast<u8*>(m_begin))
```

<a id="sym-1151142"></a>

## uba::BufferCache::Pop

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 44 · function

```
u8 * uba::BufferCache::Pop()
```

AST · строки 44–62

```
46 Вызывает SCOPED_FUTEX(m_slotsLock, lock)
47 Если (!m_slots.empty())
49   Объявляет — auto back = m_slots.back();
50   Вызывает m_slots.pop_back()
51   Возвращает back
53 Ветка препроцессора — #if UBA_CHECK_BUFFER_SLOTS
54   Объявляет — u8* res = (u8*)malloc(m_bufferSize + 12);
55   Обновляет res операцией += с 8
56   Записывает в *(u32*)(res - 4) значение 0xdeadbeef
57   Записывает в *(u32*)(res + m_bufferSize) значение 0xdeadbeef
58   Возвращает res
59   Ветка препроцессора — #else
60     Возвращает (u8*)malloc(m_bufferSize)
```

<a id="sym-1151143"></a>

## uba::BufferCache::Push

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 64 · function

```
void uba::BufferCache::Push(u8 * slot)
```

AST · строки 64–76

```
66 Если (!slot)
67   Завершает вызов без значения
69 Ветка препроцессора — #if UBA_CHECK_BUFFER_SLOTS
70   Вызывает UBA_ASSERT(*(u32*)(slot - 4) == 0xdeadbeef)
71   Вызывает UBA_ASSERT(*(u32*)(slot + m_bufferSize) == 0xdeadbeef)
74 Вызывает SCOPED_FUTEX(m_slotsLock, lock)
75 Вызывает m_slots.push_back(slot)
```

<a id="sym-1151144"></a>

## uba::BufferCache::BufferCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 78 · function

```
uba::BufferCache::BufferCache(u32 bufferSize)
```

AST · строки 78–80

```
78 Инициализирует — : m_bufferSize(bufferSize)
79 Пустое тело функции.
```

<a id="sym-1151145"></a>

## uba::BufferCache::~BufferCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaBufferCache.h, строка 82 · function

```
uba::BufferCache::~BufferCache()
```

AST · строки 82–91

```
84 Ветка препроцессора — #if UBA_CHECK_BUFFER_SLOTS
85   Перебор — for (u8* slot : m_slots)
86     Вызывает free(slot-8)
87   Ветка препроцессора — #else
88     Перебор — for (u8* slot : m_slots)
89       Вызывает free(slot)
```

<a id="sym-1151146"></a>

## uba::CacheBucket::CacheBucket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheBucket.h, строка 15 · prototype

```
uba::CacheBucket::CacheBucket(u64 id,u32 version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151147"></a>

## uba::CacheBucket::Load

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheBucket.h, строка 46 · prototype

```
bool uba::CacheBucket::Load(Logger & logger,BinaryReader & reader,u32 databaseVersion,LoadStats & outStats,StorageServer & storage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151148"></a>

## uba::CacheBucket::Validate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheBucket.h, строка 47 · prototype

```
bool uba::CacheBucket::Validate(Logger & logger,WorkManager & workManager)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151149"></a>

## uba::CacheClientCreateInfo::CacheClientCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 39 · function

```
uba::CacheClientCreateInfo::CacheClientCreateInfo(LogWriter & w,StorageImpl & st,NetworkClient & c,Session & se)
```

AST · строки 39–39

```
39 Инициализирует — : writer(w), storage(st), client(c), session(se)
39 Пустое тело функции.
```

<a id="sym-1151150"></a>

## uba::CacheClientCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 45 · prototype

```
void uba::CacheClientCreateInfo::Apply(Config & config,const tchar * tableName=TC ("CacheClient"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151151"></a>

## uba::CacheClient::CacheClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 71 · prototype

```
uba::CacheClient::CacheClient(const CacheClientCreateInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151152"></a>

## uba::CacheClient::~CacheClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 72 · prototype

```
uba::CacheClient::~CacheClient()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151153"></a>

## uba::CacheClient::RegisterPathHash

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 74 · prototype

```
bool uba::CacheClient::RegisterPathHash(const tchar * path,const CasKey & hash)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151154"></a>

## uba::CacheClient::WriteToCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 76 · prototype

```
bool uba::CacheClient::WriteToCache(u32 bucketId,const ProcessStartInfo & info,const u8 * inputs,u64 inputsSize,const u8 * outputs,u64 outputsSize,const u8 * logLines,u64 logLinesSize,u32 processId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151155"></a>

## uba::CacheClient::WriteToCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 77 · prototype

```
bool uba::CacheClient::WriteToCache(const RootPaths & rootPaths,u32 bucketId,const ProcessStartInfo & info,const u8 * inputs,u64 inputsSize,const u8 * outputs,u64 outputsSize,const u8 * logLines,u64 logLinesSize,u32 processId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151156"></a>

## uba::CacheClient::FetchFromCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 78 · prototype

```
bool uba::CacheClient::FetchFromCache(CacheResult & outResult,RootsHandle rootsHandle,u32 bucketId,const ProcessStartInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151157"></a>

## uba::CacheClient::FetchFromCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 79 · prototype

```
bool uba::CacheClient::FetchFromCache(CacheResult & outResult,const RootPaths & rootPaths,u32 bucketId,const ProcessStartInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151158"></a>

## uba::CacheClient::RequestServerShutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 80 · prototype

```
bool uba::CacheClient::RequestServerShutdown(const tchar * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151159"></a>

## uba::CacheClient::ExecuteCommand

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 82 · prototype

```
bool uba::CacheClient::ExecuteCommand(Logger & logger,const tchar * command,const tchar * destinationFile=nullptr,const tchar * additionalInfo=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151160"></a>

## uba::CacheClient::GetLogger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 84 · function

```
MutableLogger & uba::CacheClient::GetLogger()
```

Границы Ctags · строки 84–84

```
84 Возвращает m_logger
```

<a id="sym-1151161"></a>

## uba::CacheClient::GetClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 85 · function

```
NetworkClient & uba::CacheClient::GetClient()
```

Границы Ctags · строки 85–85

```
85 Возвращает m_client
```

<a id="sym-1151162"></a>

## uba::CacheClient::GetStorage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 86 · function

```
StorageImpl & uba::CacheClient::GetStorage()
```

Границы Ctags · строки 86–86

```
86 Возвращает m_storage
```

<a id="sym-1151163"></a>

## uba::CacheClient::GetSession

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 87 · function

```
Session & uba::CacheClient::GetSession()
```

Границы Ctags · строки 87–87

```
87 Возвращает m_session
```

<a id="sym-1151164"></a>

## uba::CacheClient::Disable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 89 · prototype

```
void uba::CacheClient::Disable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151165"></a>

## uba::CacheClient::TraceSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 91 · prototype

```
void uba::CacheClient::TraceSummary()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151166"></a>

## uba::CacheClient::FetchContext::FetchContext

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 97 · prototype

```
uba::CacheClient::FetchContext::FetchContext(const ProcessStartInfo & info,Session & session,RootsHandle rootsHandle,MessagePriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151167"></a>

## uba::CacheClient::FetchContext::FetchContext

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 98 · prototype

```
uba::CacheClient::FetchContext::FetchContext(const ProcessStartInfo & info,const RootPaths & rootPaths)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151168"></a>

## uba::CacheClient::FetchEntryFromCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 108 · prototype

```
bool uba::CacheClient::FetchEntryFromCache(CacheResult & outResult,FetchContext & context,u32 bucketId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151169"></a>

## uba::CacheClient::FetchFilesFromCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 109 · prototype

```
bool uba::CacheClient::FetchFilesFromCache(CacheResult & outResult,FetchContext & context,bool writePlaceholders)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151170"></a>

## uba::CacheClient::RegisterSpeculativeOutputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 111 · prototype

```
u64 uba::CacheClient::RegisterSpeculativeOutputs(FetchContext & context)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151171"></a>

## uba::CacheClient::UnregisterSpeculativeOutputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 112 · prototype

```
void uba::CacheClient::UnregisterSpeculativeOutputs(u64 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151172"></a>

## uba::CacheClient::MakeId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 117 · prototype

```
u64 uba::CacheClient::MakeId(u32 bucketId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151173"></a>

## uba::CacheClient::SendPathTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 120 · prototype

```
UBA_NOINLINE bool uba::CacheClient::SendPathTable(Bucket & bucket,CacheSendStats & stats,u32 requiredPathTableSize)
```

Комментарий исходника

```
No inlining because they use lots of stack space
```

<a id="sym-1151174"></a>

## uba::CacheClient::SendCasTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 121 · prototype

```
UBA_NOINLINE bool uba::CacheClient::SendCasTable(Bucket & bucket,CacheSendStats & stats,u32 requiredCasTableSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151175"></a>

## uba::CacheClient::SendCacheEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 122 · prototype

```
UBA_NOINLINE bool uba::CacheClient::SendCacheEntry(TrackWorkScope & tws,Bucket & bucket,CacheSendStats & stats,const RootPaths & rootPaths,const CasKey & cmdKey,const Map<u32,u32> & inputsStringToCasKey,const Map<u32,u32> & outputsStringToCasKey,const u8 * logLines,u64 logLinesSize,const ProcessStartInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151176"></a>

## uba::CacheClient::SendCacheEntryMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 123 · prototype

```
UBA_NOINLINE bool uba::CacheClient::SendCacheEntryMessage(BinaryReader & out,Bucket & bucket,CacheSendStats & stats,const CasKey & cmdKey,const Map<u32,u32> & inputsStringToCasKey,const Map<u32,u32> & outputsStringToCasKey,const u8 * logLines,u64 logLinesSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151177"></a>

## uba::CacheClient::FetchCasTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 124 · prototype

```
UBA_NOINLINE bool uba::CacheClient::FetchCasTable(TrackWorkScope & tws,Bucket & bucket,CacheFetchStats & stats,u32 requiredCasTableOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151178"></a>

## uba::CacheClient::FetchPathTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 125 · prototype

```
UBA_NOINLINE bool uba::CacheClient::FetchPathTable(TrackWorkScope & tws,Bucket & bucket,CacheFetchStats & stats,u32 requiredPathTableOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151179"></a>

## uba::CacheClient::FetchFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 126 · prototype

```
UBA_NOINLINE bool uba::CacheClient::FetchFile(Bucket & bucket,const RootPaths & rootPaths,const ProcessStartInfo & info,CacheFetchStats & cacheStats,StorageStats & storageStats,u32 casKeyOffset,bool writePlaceholders)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151180"></a>

## uba::CacheClient::FetchCompactTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 127 · prototype

```
bool uba::CacheClient::FetchCompactTable(u32 bucketId,TableType & table,u32 requiredTableOffset,u8 messageType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151181"></a>

## uba::CacheClient::HasEnoughCasData

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 128 · prototype

```
bool uba::CacheClient::HasEnoughCasData(Bucket & bucket,u32 requiredCasTableOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151182"></a>

## uba::CacheClient::HasEnoughPathData

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 129 · prototype

```
bool uba::CacheClient::HasEnoughPathData(Bucket & bucket,u32 requiredPathTableOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151183"></a>

## uba::CacheClient::ReportUsedEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 130 · prototype

```
UBA_NOINLINE bool uba::CacheClient::ReportUsedEntry(Vector<ProcessLogLine> & outLogLines,bool ownedLogLines,Bucket & bucket,const CasKey & cmdKey,u32 entryId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151184"></a>

## uba::CacheClient::PopulateLogLines

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 131 · prototype

```
bool uba::CacheClient::PopulateLogLines(Vector<ProcessLogLine> & outLogLines,const u8 * mem,u64 memLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151185"></a>

## uba::CacheClient::GetCmdKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 133 · prototype

```
UBA_NOINLINE CasKey uba::CacheClient::GetCmdKey(const RootPaths & rootPaths,const ProcessStartInfo & info,bool report,u32 bucketId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151186"></a>

## uba::CacheClient::DevirtualizePath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 134 · prototype

```
bool uba::CacheClient::DevirtualizePath(StringBufferBase & inOut,RootsHandle rootsHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151187"></a>

## uba::CacheClient::ShouldNormalize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 135 · prototype

```
bool uba::CacheClient::ShouldNormalize(const StringBufferBase & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151188"></a>

## uba::CacheClient::GetLocalPathAndCasKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 137 · prototype

```
bool uba::CacheClient::GetLocalPathAndCasKey(Bucket & bucket,const RootPaths & rootPaths,StringBufferBase & outPath,CasKey & outKey,CompactCasKeyTable & casKeyTable,CompactPathTable & pathTable,u32 offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151189"></a>

## uba::CacheClient::PreparseDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 138 · prototype

```
UBA_NOINLINE void uba::CacheClient::PreparseDirectory(const StringKey & fileNameKey,const StringBufferBase & filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151190"></a>

## uba::CacheClient::CacheClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 176 · prototype

```
uba::CacheClient::CacheClient(const CacheClient &)
```

Явное объявление · строки 176–176

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151191"></a>

## uba::CacheClient::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheClient.h, строка 177 · prototype

```
CacheClient & uba::CacheClient::operator =(const CacheClient &)
```

Явное объявление · строки 177–177

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1151192"></a>

## uba::CacheEntries::GetSharedSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 49 · prototype

```
u64 uba::CacheEntries::GetSharedSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151193"></a>

## uba::CacheEntries::GetEntrySize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 50 · prototype

```
u64 uba::CacheEntries::GetEntrySize(CacheEntry & entry,u32 clientVersion,bool toDisk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151194"></a>

## uba::CacheEntries::GetTotalSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 51 · prototype

```
u64 uba::CacheEntries::GetTotalSize(u32 clientVersion,bool toDisk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151195"></a>

## uba::CacheEntries::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 52 · prototype

```
bool uba::CacheEntries::Write(BinaryWriter & writer,u32 clientVersion,bool toDisk)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151196"></a>

## uba::CacheEntries::ReadFromDisk

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 53 · prototype

```
bool uba::CacheEntries::ReadFromDisk(Logger & logger,BinaryReader & reader,u32 databaseVersion,StorageImpl & storage,CompactCasKeyTable & table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151197"></a>

## uba::CacheEntries::BuildInputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 54 · prototype

```
void uba::CacheEntries::BuildInputs(CacheEntry & entry,const Set<u32> & inputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151198"></a>

## uba::CacheEntries::UpdateEntries

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 55 · prototype

```
void uba::CacheEntries::UpdateEntries(Logger & logger,const HashMap2<u32,u32> & oldToNewCasKeyOffset,Vector<u32> & temp,Vector<u8> & temp2,Vector<u8> & temp3)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151199"></a>

## uba::CacheEntries::Validate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 56 · prototype

```
bool uba::CacheEntries::Validate(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151200"></a>

## uba::CacheEntries::Flatten

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 58 · prototype

```
void uba::CacheEntries::Flatten(Vector<u8> & out,const CacheEntry & entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151201"></a>

## uba::CacheEntries::Flatten

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 59 · prototype

```
void uba::CacheEntries::Flatten(Vector<u32> & out,const CacheEntry & entry,const Vector<u8> & sharedOffsets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151202"></a>

## uba::CacheEntries::BuildInputsT

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 62 · prototype

```
void uba::CacheEntries::BuildInputsT(CacheEntry & entry,const Container & sortedInputs,bool populateShared,Vector<u8> & temp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151203"></a>

## uba::CacheEntries::BuildRangesFromExcludedT

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 65 · prototype

```
void uba::CacheEntries::BuildRangesFromExcludedT(CacheEntry & entry,const Container & sortedExcludedInputs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151204"></a>

## uba::CacheEntries::PopulateInputsThatAreOutputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 67 · prototype

```
void uba::CacheEntries::PopulateInputsThatAreOutputs(const Vector<u8> & inputData,StorageImpl & storage,CompactCasKeyTable & table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151205"></a>

## uba::CacheEntriesTraverser::CacheEntriesTraverser

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 73 · function

```
uba::CacheEntriesTraverser::CacheEntriesTraverser(BinaryReader & r)
```

AST · строки 73–81

```
73 Инициализирует — : reader(r)
75 Записывает в entryCount значение reader.ReadU16()
76 Если (!reader.GetLeft())
77   Завершает вызов без значения
78 Объявляет — u64 sharedSize = r.Read7BitEncoded();
79 Записывает в sharedInputOffsets значение r.GetPositionData()
80 Вызывает reader.Skip(sharedSize)
```

<a id="sym-1151206"></a>

## uba::CacheEntriesTraverser::TraverseEntryInputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 84 · function

```
bool uba::CacheEntriesTraverser::TraverseEntryInputs(const Func & func)
```

AST · строки 84–108

```
86 Записывает в lastId значение u32(reader.Read7BitEncoded())
87 Объявляет — u64 extraSize = reader.Read7BitEncoded();
88 Объявляет — BinaryReader extraReader(reader.GetPositionData(), 0, extraSize);
89 Вызывает reader.Skip(extraSize)
90 Объявляет — u64 rangeSize = reader.Read7BitEncoded();
91 Объявляет — BinaryReader rangeReader(reader.GetPositionData(), 0, rangeSize);
92 Вызывает reader.Skip(rangeSize)
94 Цикл с условием — while (extraReader.GetLeft())
95   Если (!func(u32(extraReader.Read7BitEncoded())))
96     Возвращает false
98 Цикл с условием — while (rangeReader.GetLeft())
100   Объявляет — u64 begin = rangeReader.Read7BitEncoded();
101   Объявляет — u64 end = rangeReader.Read7BitEncoded();
102   Объявляет — BinaryReader rangeReader2(sharedInputOffsets + begin, 0, end - begin);
103   Цикл с условием — while (rangeReader2.GetLeft())
104     Если (!func(u32(rangeReader2.Read7BitEncoded())))
105       Возвращает false
107 Возвращает true
```

<a id="sym-1151207"></a>

## uba::CacheEntriesTraverser::TraverseEntryOutputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 111 · function

```
bool uba::CacheEntriesTraverser::TraverseEntryOutputs(const Func & func)
```

AST · строки 111–120

```
113 Объявляет — u64 outSize = reader.Read7BitEncoded();
114 Объявляет — BinaryReader outReader(reader.GetPositionData(), 0, outSize);
115 Вызывает reader.Skip(outSize)
116 Цикл с условием — while (outReader.GetLeft())
117   Если (!func(u32(outReader.Read7BitEncoded())))
118     Возвращает false
119 Возвращает true
```

<a id="sym-1151208"></a>

## uba::CacheEntriesTraverser::SkipEntryOutputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheEntry.h, строка 122 · function

```
void uba::CacheEntriesTraverser::SkipEntryOutputs()
```

AST · строки 122–126

```
124 Объявляет — u64 outSize = reader.Read7BitEncoded();
125 Вызывает reader.Skip(outSize)
```

<a id="sym-1151209"></a>

## uba::CacheServerCreateInfo::CacheServerCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 26 · function

```
uba::CacheServerCreateInfo::CacheServerCreateInfo(StorageServer & s,const tchar * rd,LogWriter & w=g_consoleLogWriter)
```

AST · строки 26–26

```
26 Инициализирует — : storage(s), rootDir(rd), logWriter(w)
26 Пустое тело функции.
```

<a id="sym-1151210"></a>

## uba::CacheServerCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 50 · prototype

```
void uba::CacheServerCreateInfo::Apply(Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151211"></a>

## uba::CacheServer::CacheServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 56 · prototype

```
uba::CacheServer::CacheServer(const CacheServerCreateInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151212"></a>

## uba::CacheServer::~CacheServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 57 · prototype

```
uba::CacheServer::~CacheServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151213"></a>

## uba::CacheServer::Load

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 59 · prototype

```
bool uba::CacheServer::Load(bool validateBuckets)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151214"></a>

## uba::CacheServer::Save

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 60 · prototype

```
bool uba::CacheServer::Save()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151215"></a>

## uba::CacheServer::SetForceFullMaintenance

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 62 · prototype

```
void uba::CacheServer::SetForceFullMaintenance()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151216"></a>

## uba::CacheServer::PrintStatusLine

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 64 · prototype

```
void uba::CacheServer::PrintStatusLine(const tchar * additionalInfo)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151217"></a>

## uba::CacheServer::RunMaintenance

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 65 · prototype

```
bool uba::CacheServer::RunMaintenance(bool force,bool allowSave,const Function<bool ()> & shouldExit)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151218"></a>

## uba::CacheServer::ShouldShutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 67 · prototype

```
bool uba::CacheServer::ShouldShutdown()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151219"></a>

## uba::CacheServer::RunMaintenanceInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 72 · prototype

```
bool uba::CacheServer::RunMaintenanceInternal(const Function<bool ()> & shouldExit,bool allowSave)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151220"></a>

## uba::CacheServer::SaveBucket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 73 · prototype

```
bool uba::CacheServer::SaveBucket(Bucket & bucket,Vector<u8> & temp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151221"></a>

## uba::CacheServer::SaveNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 74 · prototype

```
bool uba::CacheServer::SaveNoLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151222"></a>

## uba::CacheServer::SaveDbNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 75 · prototype

```
bool uba::CacheServer::SaveDbNoLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151223"></a>

## uba::CacheServer::DeleteEmptyBuckets

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 76 · prototype

```
bool uba::CacheServer::DeleteEmptyBuckets()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151224"></a>

## uba::CacheServer::OnDisconnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 77 · prototype

```
void uba::CacheServer::OnDisconnected(u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151225"></a>

## uba::CacheServer::GetConnectionBucket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 82 · prototype

```
ConnectionBucket & uba::CacheServer::GetConnectionBucket(const ConnectionInfo & connectionInfo,BinaryReader & reader,u32 * outClientVersion=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151226"></a>

## uba::CacheServer::GetBucket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 83 · prototype

```
Bucket & uba::CacheServer::GetBucket(BinaryReader & reader,const tchar * reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151227"></a>

## uba::CacheServer::GetBucket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 84 · prototype

```
Bucket & uba::CacheServer::GetBucket(u64 id,const tchar * reason,bool addCommon=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151228"></a>

## uba::CacheServer::GetBucketWorkerCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 85 · prototype

```
u32 uba::CacheServer::GetBucketWorkerCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151229"></a>

## uba::CacheServer::HandleMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 87 · prototype

```
bool uba::CacheServer::HandleMessage(const ConnectionInfo & connectionInfo,u8 messageType,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151230"></a>

## uba::CacheServer::HandleStoreEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 88 · prototype

```
bool uba::CacheServer::HandleStoreEntry(ConnectionBucket & bucket,BinaryReader & reader,BinaryWriter & writer,u32 clientVersion,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151231"></a>

## uba::CacheServer::HandleStoreEntryDone

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 89 · prototype

```
bool uba::CacheServer::HandleStoreEntryDone(const ConnectionInfo & connectionInfo,BinaryReader & reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151232"></a>

## uba::CacheServer::HandleFetchPathTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 90 · prototype

```
bool uba::CacheServer::HandleFetchPathTable(BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151233"></a>

## uba::CacheServer::HandleFetchCasTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 91 · prototype

```
bool uba::CacheServer::HandleFetchCasTable(BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151234"></a>

## uba::CacheServer::HandleFetchPathTable2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 92 · prototype

```
bool uba::CacheServer::HandleFetchPathTable2(BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151235"></a>

## uba::CacheServer::HandleFetchCasTable2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 93 · prototype

```
bool uba::CacheServer::HandleFetchCasTable2(BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151236"></a>

## uba::CacheServer::HandleFetchEntries

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 94 · prototype

```
bool uba::CacheServer::HandleFetchEntries(BinaryReader & reader,BinaryWriter & writer,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151237"></a>

## uba::CacheServer::HandleReportUsedEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 95 · prototype

```
bool uba::CacheServer::HandleReportUsedEntry(BinaryReader & reader,BinaryWriter & writer,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151238"></a>

## uba::CacheServer::HandleExecuteCommand

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 96 · prototype

```
bool uba::CacheServer::HandleExecuteCommand(BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151239"></a>

## uba::CacheServer::CacheServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 139 · prototype

```
uba::CacheServer::CacheServer(const CacheServer &)
```

Явное объявление · строки 139–139

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151240"></a>

## uba::CacheServer::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCacheServer.h, строка 140 · prototype

```
CacheServer & uba::CacheServer::operator =(const CacheServer &)
```

Явное объявление · строки 140–140

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1151241"></a>

## uba::CompactPathTable::CompactPathTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 22 · prototype

```
uba::CompactPathTable::CompactPathTable(bool caseSensitive,u64 reservePathCount,u64 reserveSegmentCount,u32 version)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151242"></a>

## uba::CompactPathTable::Add

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 24 · prototype

```
u32 uba::CompactPathTable::Add(const tchar * str,u64 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151243"></a>

## uba::CompactPathTable::Add

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 25 · prototype

```
u32 uba::CompactPathTable::Add(const tchar * str,u64 strLen,u32 & outRequiredPathTableSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151244"></a>

## uba::CompactPathTable::AddNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 26 · prototype

```
u32 uba::CompactPathTable::AddNoLock(const tchar * str,u64 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151245"></a>

## uba::CompactPathTable::AddNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 29 · prototype

```
u32 uba::CompactPathTable::AddNoLock(AddContext & context,u32 offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151246"></a>

## uba::CompactPathTable::AddCommonStringSegments

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 31 · prototype

```
void uba::CompactPathTable::AddCommonStringSegments()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151247"></a>

## uba::CompactPathTable::GetString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 33 · prototype

```
bool uba::CompactPathTable::GetString(StringBufferBase & out,u64 offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151248"></a>

## uba::CompactPathTable::TryGetString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 34 · prototype

```
bool uba::CompactPathTable::TryGetString(Logger & logger,StringBufferBase & out,u64 offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151249"></a>

## uba::CompactPathTable::GetMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 36 · prototype

```
u8 * uba::CompactPathTable::GetMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151250"></a>

## uba::CompactPathTable::GetSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 37 · prototype

```
u32 uba::CompactPathTable::GetSize() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151251"></a>

## uba::CompactPathTable::GetCommonSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 38 · prototype

```
u32 uba::CompactPathTable::GetCommonSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151252"></a>

## uba::CompactPathTable::GetCaseInsensitive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 39 · prototype

```
bool uba::CompactPathTable::GetCaseInsensitive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151253"></a>

## uba::CompactPathTable::GetVersion

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 40 · prototype

```
u32 uba::CompactPathTable::GetVersion()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151254"></a>

## uba::CompactPathTable::ReadMem

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 42 · prototype

```
bool uba::CompactPathTable::ReadMem(BinaryReader & reader,bool populateLookup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151255"></a>

## uba::CompactPathTable::BeginCommit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 43 · prototype

```
u8 * uba::CompactPathTable::BeginCommit(u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151256"></a>

## uba::CompactPathTable::EndCommit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 44 · prototype

```
void uba::CompactPathTable::EndCommit(u8 * data,u64 written)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151257"></a>

## uba::CompactPathTable::Swap

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 45 · prototype

```
void uba::CompactPathTable::Swap(CompactPathTable & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151258"></a>

## uba::CompactPathTable::GetPathCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 47 · function

```
u64 uba::CompactPathTable::GetPathCount()
```

Возвращает результат m_offsets.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–47

```
47 Возвращает m_offsets.Size()
```

<a id="sym-1151259"></a>

## uba::CompactPathTable::GetSegmentCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 48 · function

```
u64 uba::CompactPathTable::GetSegmentCount()
```

Возвращает результат m_segmentOffsets.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–48

```
48 Возвращает m_segmentOffsets.Size()
```

<a id="sym-1151260"></a>

## uba::CompactPathTable::TraversePaths

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 51 · prototype

```
bool uba::CompactPathTable::TraversePaths(const Func & func) const
```

[Разбор связанной реализации](symbols-1152.md#sym-1151285)

<a id="sym-1151261"></a>

## uba::CompactPathTable::InitMem

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 53 · prototype

```
void uba::CompactPathTable::InitMem()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151262"></a>

## uba::CompactPathTable::InternalAdd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 67 · prototype

```
u32 uba::CompactPathTable::InternalAdd(const tchar * str,const tchar * stringKeyString,u64 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151263"></a>

## uba::CompactPathTable::InternalAddWithNewSegment

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 68 · prototype

```
u32 uba::CompactPathTable::InternalAddWithNewSegment(u32 offset,u32 parentOffset,bool separator,const StringView & segment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151264"></a>

## uba::CompactPathTable::InternalAddWithExistingSegment

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 69 · prototype

```
void uba::CompactPathTable::InternalAddWithExistingSegment(u32 offset,u32 parentOffset,bool separator,u32 segmentOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151265"></a>

## uba::CompactPathTable::CompactPathTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 79 · prototype

```
uba::CompactPathTable::CompactPathTable(const CompactPathTable &)
```

Явное объявление · строки 79–79

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151266"></a>

## uba::CompactPathTable::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 80 · prototype

```
void uba::CompactPathTable::operator =(const CompactPathTable &)
```

Явное объявление · строки 80–80

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1151267"></a>

## uba::CompactCasKeyTable::CompactCasKeyTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 86 · prototype

```
uba::CompactCasKeyTable::CompactCasKeyTable(u64 reserveOffsetsCount=1024)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151268"></a>

## uba::CompactCasKeyTable::~CompactCasKeyTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 87 · prototype

```
uba::CompactCasKeyTable::~CompactCasKeyTable()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151269"></a>

## uba::CompactCasKeyTable::Add

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 89 · prototype

```
u32 uba::CompactCasKeyTable::Add(const CasKey & casKey,u64 stringOffset,u32 & outRequiredCasTableSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151270"></a>

## uba::CompactCasKeyTable::AddNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 90 · prototype

```
u32 uba::CompactCasKeyTable::AddNoLock(const CasKey & casKey,u64 stringOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151271"></a>

## uba::CompactCasKeyTable::TraverseOffsets

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 93 · prototype

```
void uba::CompactCasKeyTable::TraverseOffsets(const CasKey & casKey,const Func & func) const
```

[Разбор связанной реализации](symbols-1152.md#sym-1151286)

<a id="sym-1151272"></a>

## uba::CompactCasKeyTable::GetKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 95 · prototype

```
void uba::CompactCasKeyTable::GetKey(CasKey & outKey,u64 offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151273"></a>

## uba::CompactCasKeyTable::GetPathAndKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 96 · prototype

```
bool uba::CompactCasKeyTable::GetPathAndKey(StringBufferBase & outPath,CasKey & outKey,const CompactPathTable & pathTable,u64 offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151274"></a>

## uba::CompactCasKeyTable::GetMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 98 · prototype

```
u8 * uba::CompactCasKeyTable::GetMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151275"></a>

## uba::CompactCasKeyTable::GetSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 99 · prototype

```
u32 uba::CompactCasKeyTable::GetSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151276"></a>

## uba::CompactCasKeyTable::ReadMem

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 101 · prototype

```
void uba::CompactCasKeyTable::ReadMem(BinaryReader & reader,bool populateLookup)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151277"></a>

## uba::CompactCasKeyTable::BeginCommit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 102 · prototype

```
u8 * uba::CompactCasKeyTable::BeginCommit(u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151278"></a>

## uba::CompactCasKeyTable::EndCommit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 103 · prototype

```
void uba::CompactCasKeyTable::EndCommit(u8 * data,u64 written)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151279"></a>

## uba::CompactCasKeyTable::Swap

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 104 · prototype

```
void uba::CompactCasKeyTable::Swap(CompactCasKeyTable & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151280"></a>

## uba::CompactCasKeyTable::Debug

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 106 · prototype

```
void uba::CompactCasKeyTable::Debug(const CompactPathTable & pathTable)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151281"></a>

## uba::CompactCasKeyTable::GetKeyCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 108 · function

```
u64 uba::CompactCasKeyTable::GetKeyCount()
```

Возвращает результат m_offsets.Size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–108

```
108 Возвращает m_offsets.Size()
```

<a id="sym-1151282"></a>

## uba::CompactCasKeyTable::InternalAdd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 111 · prototype

```
u32 * uba::CompactCasKeyTable::InternalAdd(const CasKey & casKey,u64 stringOffset,bool & outAdded)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151283"></a>

## uba::CompactCasKeyTable::CompactCasKeyTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 135 · prototype

```
uba::CompactCasKeyTable::CompactCasKeyTable(const CompactCasKeyTable &)
```

Явное объявление · строки 135–135

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151284"></a>

## uba::CompactCasKeyTable::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 136 · prototype

```
void uba::CompactCasKeyTable::operator =(const CompactCasKeyTable &)
```

Явное объявление · строки 136–136

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1151285"></a>

## uba::CompactPathTable::TraversePaths

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 140 · function

```
bool uba::CompactPathTable::TraversePaths(const Func & func) const
```

AST · строки 140–150

```
142 Цикл — for (auto i = m_offsets.ValuesBegin(), e = m_offsets.ValuesEnd(); i!=e; ++i)
144   Объявляет — StringBuffer path;
145   Если (!GetString(path, *i))
146     Возвращает false
147   Вызывает func(path)
149 Возвращает true
```

<a id="sym-1151286"></a>

## uba::CompactCasKeyTable::TraverseOffsets

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCompactTables.h, строка 153 · function

```
void uba::CompactCasKeyTable::TraverseOffsets(const CasKey & casKey,const Func & func) const
```

AST · строки 153–171

```
155 Объявляет — const Value* valuePtr = m_offsets.Find(casKey);
156 Если (!valuePtr)
157   Завершает вызов без значения
158 Объявляет — const Value& value = *valuePtr;
159 Если (value.count == 1)
160   Вызывает func(value.single.casKeyOffset)
161 Иначе
161   Если (value.count <= 16)
163     Цикл — for (u32 i=0, e=value.count; i!=e; ++i)
164       Вызывает func(value.array[i].casKeyOffset)
166   Иначе
168     Перебор — for (auto& kv : *value.stringLookup)
169       Вызывает func(kv.second)
```

<a id="sym-1151287"></a>

## uba::ConfigTable::GetValueAsString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 19 · prototype

```
bool uba::ConfigTable::GetValueAsString(const tchar * & out,const tchar * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151288"></a>

## uba::ConfigTable::GetValueAsString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 20 · prototype

```
bool uba::ConfigTable::GetValueAsString(TString & out,const tchar * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151289"></a>

## uba::ConfigTable::GetValueAsU32

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 21 · prototype

```
bool uba::ConfigTable::GetValueAsU32(u32 & out,const tchar * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151290"></a>

## uba::ConfigTable::GetValueAsU64

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 22 · prototype

```
bool uba::ConfigTable::GetValueAsU64(u64 & out,const tchar * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151291"></a>

## uba::ConfigTable::GetValueAsBytes

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 23 · prototype

```
bool uba::ConfigTable::GetValueAsBytes(u64 & out,const tchar * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151292"></a>

## uba::ConfigTable::GetValueAsInt

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 24 · prototype

```
bool uba::ConfigTable::GetValueAsInt(int & out,const tchar * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151293"></a>

## uba::ConfigTable::GetValueAsBool

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 25 · prototype

```
bool uba::ConfigTable::GetValueAsBool(bool & out,const tchar * key) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151294"></a>

## uba::ConfigTable::GetTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 27 · prototype

```
const ConfigTable * uba::ConfigTable::GetTable(const tchar * name) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151295"></a>

## uba::ConfigTable::IterateTables

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 30 · function

```
void uba::ConfigTable::IterateTables(const Func & func) const
```

AST · строки 30–30

```
30 Перебор — for (auto& kv : m_tables)
30   Вызывает func(kv.first.c_str(), kv.second)
```

<a id="sym-1151296"></a>

## uba::ConfigTable::AddTable

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 32 · prototype

```
ConfigTable & uba::ConfigTable::AddTable(const tchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151297"></a>

## uba::ConfigTable::AddValue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 34 · prototype

```
void uba::ConfigTable::AddValue(const tchar * key,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151298"></a>

## uba::ConfigTable::AddValue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 35 · prototype

```
void uba::ConfigTable::AddValue(const tchar * key,u32 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151299"></a>

## uba::ConfigTable::AddValue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 36 · prototype

```
void uba::ConfigTable::AddValue(const tchar * key,u64 value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151300"></a>

## uba::ConfigTable::AddValue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 37 · prototype

```
void uba::ConfigTable::AddValue(const tchar * key,bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151301"></a>

## uba::ConfigTable::AddValue

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 38 · prototype

```
void uba::ConfigTable::AddValue(const tchar * key,const tchar * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151302"></a>

## uba::ConfigTable::SaveToText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 40 · prototype

```
bool uba::ConfigTable::SaveToText(Logger & logger,Vector<char> & outText) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151303"></a>

## uba::ConfigTable::LoadFromText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 41 · prototype

```
bool uba::ConfigTable::LoadFromText(Logger & logger,const char * text,u64 textLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151304"></a>

## uba::Config::LoadFromFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 56 · prototype

```
bool uba::Config::LoadFromFile(Logger & logger,const tchar * configFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151305"></a>

## uba::Config::IsLoaded

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 57 · prototype

```
bool uba::Config::IsLoaded() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151306"></a>

## uba::Config::SaveToFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaConfig.h, строка 59 · prototype

```
bool uba::Config::SaveToFile(Logger & logger,const tchar * configFile) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151307"></a>

## uba::Coordinator::SetAddClientCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinator.h, строка 19 · prototype

```
void uba::Coordinator::SetAddClientCallback(AddClientCallback * callback,void * userData)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151308"></a>

## uba::Coordinator::SetTargetCoreCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinator.h, строка 20 · prototype

```
void uba::Coordinator::SetTargetCoreCount(u32 count)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151309"></a>

## uba::Coordinator::SetUpdateStatusCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinator.h, строка 23 · function

```
void uba::Coordinator::SetUpdateStatusCallback(UpdateStatusCallback * callback,void * userData)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1151310"></a>

## uba::Coordinator::SetLogCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinator.h, строка 26 · function

```
void uba::Coordinator::SetLogCallback(LogCallback * callback,void * userData)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1151311"></a>

## uba::Coordinator::RequestCacheServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinator.h, строка 28 · function

```
bool uba::Coordinator::RequestCacheServer(tchar * outEndpoint,u32 outEndpointCapacity,Guid & outSessionKey,bool & outWriteAccess)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 28–28

```
28 Возвращает false
```

<a id="sym-1151312"></a>

## uba::Coordinator::Stop

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinator.h, строка 34 · function

```
void uba::Coordinator::Stop()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-1151313"></a>

## uba::CoordinatorWrapper::Create

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 27 · function

```
bool uba::CoordinatorWrapper::Create(Logger & logger,const tchar * coordinatorType,const CoordinatorCreateInfo & info,NetworkBackend & networkBackend,NetworkServer & networkServer,Trace & trace,u32 traceRow=10)
```

AST · строки 27–89

```
29 Объявляет — UbaCreateCoordinatorFunc* createCoordinator = nullptr;
31 Если (!*coordinatorType)
32   Возвращает false
34 Объявляет — StringBuffer<> coordinatorBin(info.binariesDir);
35 Вызывает coordinatorBin.EnsureEndsWithSlash()
37 Ветка препроцессора — #if PLATFORM_WINDOWS
38   Вызывает coordinatorBin.Append(TCV("UbaCoordinator")).Append(coordinatorType).Append(TCV(".dll"))
39   Ветка препроцессора — #elif PLATFORM_MAC
40     Вызывает coordinatorBin.Append(TCV("libUbaCoordinator")).Append(coordinatorType).Append(TCV(".dylib"))
41     Ветка препроцессора — #else
42       Вызывает coordinatorBin.Append(TCV("libUbaCoordinator")).Append(coordinatorType).Append(TCV(".so"))
45 Объявляет — HMODULE coordinatorModule = LoadLibrary(coordinatorBin.data);
46 Если (!coordinatorModule)
47   Возвращает logger.Error(TC("Failed to load coordinator binary %s (%s)"), coordinatorBin.data, LoadLibraryError)
49 Если (!coordinatorModule)
50   Возвращает logger.Error(TC("Failed to load coordinator binary %s (%s)"), coordinatorBin.data, LastErrorToText().data)
51 Записывает в createCoordinator значение (UbaCreateCoordinatorFunc*)(void*)GetProcAddress(coordinatorModule,"UbaCreateCoordinator")
52 Если (!createCoordinator)
53   Возвращает logger.Error(TC("Failed to find UbaCreateCoordinator function inside %s (%s)"), coordinatorBin.data, LastErrorToText().data)
54 Записывает в m_destroyCoordinator значение (UbaDestroyCoordinatorFunc*)(void*)GetProcAddress(coordinatorModule, "UbaDestroyCoordinator")
55 Если (!m_destroyCoordinator)
56   Возвращает logger.Error(TC("Failed to find UbaDestroyCoordinator function inside %s (%s)"), coordinatorBin.data, LastErrorToText().data)
58 Записывает в m_coordinator значение createCoordinator(info)
59 Если (!m_coordinator)
60   Возвращает false
62 Записывает в m_traceRow значение traceRow
63 Вызывает m_coordinator->SetUpdateStatusCallback([](void* userData, const tchar* status) { auto& cw = *(CoordinatorWrapper*)userData; cw.m_trace->StatusUpdate(cw.m_traceRow, 6, ToView(status), LogEntryType_Info, {}); }, this)
69 Вызывает m_coordinator->SetAddClientCallback([](void* userData, const tchar* ip, u16 port, const tchar* crypto) { auto& cw = *(CoordinatorWrapper*)userData; return cw.m_networkServer->AddClient(*cw.m_networkBackend, ip, port); }, this)
75 Вызывает m_coordinator->SetLogCallback([](void* userData, LogEntryType type, const tchar* str) { auto& logger = *(Logger*)userData; logger.Log(type, str, TStrlen(str)); }, &logger)
81 Записывает в m_networkBackend значение &networkBackend
82 Записывает в m_networkServer значение &networkServer
83 Записывает в m_trace значение &trace
84 Вызывает m_trace->StatusUpdate(m_traceRow, 1, ToView(coordinatorType), LogEntryType_Info, {})
86 Если (info.maxCoreCount)
87   Вызывает RequestHelpers(info.maxCoreCount)
88 Возвращает true
```

<a id="sym-1151314"></a>

## uba::CoordinatorWrapper::Create::__anonfd1c96e30102

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 64 · function

```
uba::CoordinatorWrapper::Create::__anonfd1c96e30102(void* userData, const tchar* status)
```

Лямбда AST · строки 64–67

```
63 Захват лямбды — []
65 Объявляет — auto& cw = *(CoordinatorWrapper*)userData;
66 Вызывает cw.m_trace->StatusUpdate(cw.m_traceRow, 6, ToView(status), LogEntryType_Info, {})
```

<a id="sym-1151315"></a>

## uba::CoordinatorWrapper::Create::__anonfd1c96e30202

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 70 · function

```
uba::CoordinatorWrapper::Create::__anonfd1c96e30202(void* userData, const tchar* ip, u16 port, const tchar* crypto)
```

Лямбда AST · строки 70–73

```
69 Захват лямбды — []
71 Объявляет — auto& cw = *(CoordinatorWrapper*)userData;
72 Возвращает cw.m_networkServer->AddClient(*cw.m_networkBackend, ip, port)
```

<a id="sym-1151316"></a>

## uba::CoordinatorWrapper::Create::__anonfd1c96e30302

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 76 · function

```
uba::CoordinatorWrapper::Create::__anonfd1c96e30302(void* userData, LogEntryType type, const tchar* str)
```

Лямбда AST · строки 76–79

```
75 Захват лямбды — []
77 Объявляет — auto& logger = *(Logger*)userData;
78 Вызывает logger.Log(type, str, TStrlen(str))
```

<a id="sym-1151317"></a>

## uba::CoordinatorWrapper::IsCreated

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 91 · function

```
bool uba::CoordinatorWrapper::IsCreated()
```

Результат определяет оператор != для левого операнда m_coordinator и правого операнда nullptr.

AST · строки 91–94

```
93 Возвращает m_coordinator != nullptr
```

<a id="sym-1151318"></a>

## uba::CoordinatorWrapper::SetScheduler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 96 · function

```
void uba::CoordinatorWrapper::SetScheduler(Scheduler * scheduler)
```

Выполняет присваивание m_scheduler из scheduler. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–99

```
98 Записывает в m_scheduler значение scheduler
```

<a id="sym-1151319"></a>

## uba::CoordinatorWrapper::RequestCacheServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 101 · function

```
bool uba::CoordinatorWrapper::RequestCacheServer(StringBufferBase & outEndpoint,Guid & outSessionKey,bool & outWriteAccess)
```

AST · строки 101–108

```
103 Вызывает UBA_ASSERT(m_coordinator)
104 Если (!m_coordinator->RequestCacheServer(outEndpoint.data, outEndpoint.capacity, outSessionKey, outWriteAccess))
105   Возвращает false
106 Записывает в outEndpoint.count значение TStrlen(outEndpoint.data)
107 Возвращает true
```

<a id="sym-1151320"></a>

## uba::CoordinatorWrapper::RequestHelpers

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 110 · function

```
bool uba::CoordinatorWrapper::RequestHelpers(u32 maxCoreCount)
```

AST · строки 110–119

```
112 Если (!m_coordinator)
113   Возвращает false
114 Если (m_loopCoordinator.IsCreated())
115   Возвращает false
116 Вызывает m_loopCoordinator.Create(EventResetType_Manual)
117 Вызывает m_coordinatorThread.Start([this, mcc = maxCoreCount]() { ThreadUpdate(mcc); return 0; }, TC("UbaCoordWrap"))
118 Возвращает true
```

<a id="sym-1151321"></a>

## uba::CoordinatorWrapper::RequestHelpers::__anonfd1c96e30402

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 117 · function

```
uba::CoordinatorWrapper::RequestHelpers::__anonfd1c96e30402()
```

Лямбда AST · строки 117–117

```
117 Захват лямбды — [this, mcc = maxCoreCount]
117 Вызывает ThreadUpdate(mcc)
117 Возвращает 0
```

<a id="sym-1151322"></a>

## uba::CoordinatorWrapper::ThreadUpdate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 121 · function

```
void uba::CoordinatorWrapper::ThreadUpdate(u32 maxCoreCount)
```

AST · строки 121–132

```
123 Тело цикла — do
125   Объявляет — u32 coreCount = maxCoreCount;
126   Если (m_scheduler)
127     Записывает в coreCount значение Min(m_scheduler->GetProcessCountThatCanRunRemotelyNow(), maxCoreCount)
129   Вызывает m_coordinator->SetTargetCoreCount(coreCount)
123 Условие продолжения — (!m_loopCoordinator.IsSet(2000))
```

<a id="sym-1151323"></a>

## uba::CoordinatorWrapper::Destroy

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCoordinatorWrapper.h, строка 134 · function

```
void uba::CoordinatorWrapper::Destroy()
```

AST · строки 134–149

```
136 Если (!m_coordinator)
137   Завершает вызов без значения
141 Вызывает m_coordinator->Stop()
142 Если (m_loopCoordinator.IsCreated())
144   Вызывает m_loopCoordinator.Set()
145   Вызывает m_coordinatorThread.Wait()
147 Вызывает m_destroyCoordinator(m_coordinator)
148 Записывает в m_coordinator значение nullptr
```

<a id="sym-1151324"></a>

## uba::Crypto::CreateKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCrypto.h, строка 17 · prototype

```
CryptoKey uba::Crypto::CreateKey(Logger & logger,const u8 * key128)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151325"></a>

## uba::Crypto::DuplicateKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCrypto.h, строка 18 · prototype

```
CryptoKey uba::Crypto::DuplicateKey(Logger & logger,CryptoKey original)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151326"></a>

## uba::Crypto::DestroyKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCrypto.h, строка 19 · prototype

```
void uba::Crypto::DestroyKey(CryptoKey key)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151327"></a>

## uba::Crypto::Encrypt

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCrypto.h, строка 21 · prototype

```
bool uba::Crypto::Encrypt(Logger & logger,CryptoKey key,u8 * data,u32 size,Guid & inOutInitVector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151328"></a>

## uba::Crypto::Decrypt

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCrypto.h, строка 22 · prototype

```
bool uba::Crypto::Decrypt(Logger & logger,CryptoKey key,u8 * data,u32 size,Guid & inOutInitVector)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151329"></a>

## uba::CryptoFromString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaCrypto.h, строка 25 · prototype

```
bool uba::CryptoFromString(u8 * out,u32 outSize,const tchar * str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151330"></a>

## uba::DependencyCrawler::DependencyCrawler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 32 · prototype

```
uba::DependencyCrawler::DependencyCrawler(Logger & logger,WorkManager & workManager,u32 bottleneckMax=~0u)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151346)

<a id="sym-1151331"></a>

## uba::DependencyCrawler::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 42 · prototype

```
void uba::DependencyCrawler::Init(FileExistsFunc && fileExistsFunc,TraverseFilesFunc && traverseFilesFunc,bool useBloomFilter=true)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151347)

<a id="sym-1151332"></a>

## uba::DependencyCrawler::AddRsp

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 43 · prototype

```
bool uba::DependencyCrawler::AddRsp(const tchar * rsp,const tchar * workDir,CreateFileFunc && createFileFunc,DevirtualizePathFunc && devirtualizePathFunc,const tchar * app,DependencyCrawlerType type,u32 ruleIndex)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151348)

<a id="sym-1151333"></a>

## uba::DependencyCrawler::AddCommandLine

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 44 · prototype

```
bool uba::DependencyCrawler::AddCommandLine(const tchar * commandLine,const tchar * workDir,CreateFileFunc && createFileFunc,DevirtualizePathFunc && devirtualizePathFunc,const tchar * app,DependencyCrawlerType type,u32 ruleIndex)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151350)

<a id="sym-1151334"></a>

## uba::DependencyCrawler::InstanceRef::InstanceRef

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 91 · function

```
uba::DependencyCrawler::InstanceRef::InstanceRef(Instance & i)
```

AST · строки 91–91

```
91 Инициализирует — : instance(i)
91 Операция — ++instance.refCount
```

<a id="sym-1151335"></a>

## uba::DependencyCrawler::InstanceRef::InstanceRef

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 92 · function

```
uba::DependencyCrawler::InstanceRef::InstanceRef(const InstanceRef & i)
```

AST · строки 92–92

```
92 Инициализирует — : instance(i.instance)
92 Операция — ++instance.refCount
```

<a id="sym-1151336"></a>

## uba::DependencyCrawler::InstanceRef::~InstanceRef

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 93 · function

```
uba::DependencyCrawler::InstanceRef::~InstanceRef()
```

AST · строки 93–93

```
93 Если (!--instance.refCount)
93   Операция — delete &instance
```

<a id="sym-1151337"></a>

## uba::DependencyCrawler::ParseRsp

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 107 · prototype

```
bool uba::DependencyCrawler::ParseRsp(TrackWorkScope & tracker,Instance & instance,const StringView & rsp,CodeFiles & outCodeFiles)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151352)

<a id="sym-1151338"></a>

## uba::DependencyCrawler::ParseRsp2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 108 · prototype

```
bool uba::DependencyCrawler::ParseRsp2(TrackWorkScope & tracker,Instance & instance,const void * data,u64 dataSize,const tchar * rsp,CodeFiles & outCodeFiles)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151354)

<a id="sym-1151339"></a>

## uba::DependencyCrawler::ParsePch

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 109 · prototype

```
bool uba::DependencyCrawler::ParsePch(Pch & pch,Instance & instance,const void * data,u64 dataSize)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151362)

<a id="sym-1151340"></a>

## uba::DependencyCrawler::ParseCodeFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 110 · prototype

```
bool uba::DependencyCrawler::ParseCodeFile(TrackWorkScope & tracker,Instance & instance,HandledFiles & handledFiles,const StringView & codeFile,bool parseDefines,const StringView & caller)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151364)

<a id="sym-1151341"></a>

## uba::DependencyCrawler::ParseCodeFile2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 111 · prototype

```
bool uba::DependencyCrawler::ParseCodeFile2(TrackWorkScope & tracker,Instance & instance,HandledFiles & handledFiles,const void * data,u64 dataSize,const StringView & codeFile,bool parseDefines)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151366)

<a id="sym-1151342"></a>

## uba::DependencyCrawler::HandleInclude

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 112 · prototype

```
bool uba::DependencyCrawler::HandleInclude(TrackWorkScope & tracker,Instance & instance,HandledFiles & handledFiles,const StringView & rootPath,const StringView & include,const StringView & codeFile,bool parseDefines)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151369)

<a id="sym-1151343"></a>

## uba::DependencyCrawler::TraverseInclude

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 113 · prototype

```
bool uba::DependencyCrawler::TraverseInclude(TrackWorkScope & tracker,Instance & instance,const StringView & rootPathWithSlash)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151370)

<a id="sym-1151344"></a>

## uba::DependencyCrawler::TraverseCodeFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 114 · prototype

```
bool uba::DependencyCrawler::TraverseCodeFiles(const WorkContext & context,Instance & instance,const CodeFiles & codeFiles,u32 ruleIndex)
```

[Разбор связанной реализации](symbols-1152.md#sym-1151374)

<a id="sym-1151345"></a>

## uba::DependencyCrawler::GetBottleneckMax

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 116 · function

```
u32 uba::DependencyCrawler::GetBottleneckMax(WorkManager & workManager,u32 bottleneckMax)
```

AST · строки 116–123

```
119 Объявляет — u32 max = workManager.GetWorkerCount();
120 Если (max <= 2)
121   Возвращает 0
122 Возвращает Min(max - 2u, bottleneckMax)
```

<a id="sym-1151346"></a>

## uba::DependencyCrawler::DependencyCrawler

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 126 · function

```
uba::DependencyCrawler::DependencyCrawler(Logger & logger,WorkManager & workManager,u32 bottleneckMax)
```

AST · строки 126–131

```
127 Инициализирует — : m_logger(logger) , m_workManager(workManager) , m_bottleneck(GetBottleneckMax(workManager, bottleneckMax))
130 Пустое тело функции.
```

<a id="sym-1151347"></a>

## uba::DependencyCrawler::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 133 · function

```
void uba::DependencyCrawler::Init(FileExistsFunc && fileExistsFunc,TraverseFilesFunc && traverseFilesFunc,bool useBloomFilter)
```

AST · строки 133–139

```
135 Вызывает UBA_ASSERT(m_bottleneck.GetMaxCount() > 0)
136 Записывает в m_fileExistsFunc значение std::move(fileExistsFunc)
137 Записывает в m_traverseFilesFunc значение std::move(traverseFilesFunc)
138 Записывает в m_useBloomFilter значение useBloomFilter
```

<a id="sym-1151348"></a>

## uba::DependencyCrawler::AddRsp

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 141 · function

```
bool uba::DependencyCrawler::AddRsp(const tchar * rsp,const tchar * workDir,CreateFileFunc && createFileFunc,DevirtualizePathFunc && devirtualizePathFunc,const tchar * app,DependencyCrawlerType type,u32 ruleIndex)
```

AST · строки 141–165

```
143 Объявляет — auto& instance = *new Instance();
145 Записывает в instance.type значение type
146 Записывает в instance.application значение app
147 Записывает в instance.rsp значение rsp
148 Записывает в instance.workDir значение workDir
149 Вызывает UBA_ASSERT(*workDir)
150 Если (CaseInsensitiveFs)
151   Вызывает ToLower(instance.workDir.data())
152 Если (instance.workDir.back() != PathSeparator)
153   Обновляет instance.workDir операцией += с PathSeparator
154 Записывает в instance.createFileFunc значение std::move(createFileFunc)
155 Записывает в instance.devirtualizePathFunc значение std::move(devirtualizePathFunc)
157 Вызывает m_workManager.AddWork([this, ref = InstanceRef(instance), ruleIndex](const WorkContext& context) { auto& instance = ref.instance; CodeFiles codeFiles; if (ParseRsp(context.tracker, instance, instance.rsp, codeFiles)) TraverseCodeFiles(context, instance, codeFiles, ruleIndex); }, 1, TC("CrawlRsp"), ColorWork, WorkPriority_Low, &m_bottleneck)
164 Возвращает true
```

<a id="sym-1151349"></a>

## uba::DependencyCrawler::AddRsp::__anone0c75b8d0102

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 158 · function

```
uba::DependencyCrawler::AddRsp::__anone0c75b8d0102(const WorkContext& context)
```

Лямбда AST · строки 158–163

```
157 Захват лямбды — [this, ref = InstanceRef(instance), ruleIndex]
159 Объявляет — auto& instance = ref.instance;
160 Объявляет — CodeFiles codeFiles;
161 Если (ParseRsp(context.tracker, instance, instance.rsp, codeFiles))
162   Вызывает TraverseCodeFiles(context, instance, codeFiles, ruleIndex)
```

<a id="sym-1151350"></a>

## uba::DependencyCrawler::AddCommandLine

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 167 · function

```
bool uba::DependencyCrawler::AddCommandLine(const tchar * commandLine,const tchar * workDir,CreateFileFunc && createFileFunc,DevirtualizePathFunc && devirtualizePathFunc,const tchar * app,DependencyCrawlerType type,u32 ruleIndex)
```

AST · строки 167–192

```
169 Объявляет — auto& instance = *new Instance();
171 Записывает в instance.type значение type
172 Записывает в instance.application значение app
174 Записывает в instance.platform значение TC("Win64")
175 Записывает в instance.workDir значение workDir
176 Вызывает UBA_ASSERT(*workDir)
177 Если (CaseInsensitiveFs)
178   Вызывает ToLower(instance.workDir.data())
179 Если (instance.workDir.back() != PathSeparator)
180   Обновляет instance.workDir операцией += с PathSeparator
181 Записывает в instance.createFileFunc значение std::move(createFileFunc)
182 Записывает в instance.devirtualizePathFunc значение std::move(devirtualizePathFunc)
184 Вызывает m_workManager.AddWork([this, ref = InstanceRef(instance), ruleIndex, cmdLine = TString(commandLine)](const WorkContext& context) { auto& instance = ref.instance; CodeFiles codeFiles; if (ParseRsp2<tchar>(context.tracker, instance, cmdLine.data(), cmdLine.size(), TC(""), codeFiles)) TraverseCodeFiles(context, instance, codeFiles, ruleIndex); }, 1, TC("CrawlCmd"), ColorWork, WorkPriority_Low, &m_bottleneck)
191 Возвращает true
```

<a id="sym-1151351"></a>

## uba::DependencyCrawler::AddCommandLine::__anone0c75b8d0202

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 185 · function

```
uba::DependencyCrawler::AddCommandLine::__anone0c75b8d0202(const WorkContext& context)
```

Лямбда AST · строки 185–190

```
184 Захват лямбды — [this, ref = InstanceRef(instance), ruleIndex, cmdLine = TString(commandLine)]
186 Объявляет — auto& instance = ref.instance;
187 Объявляет — CodeFiles codeFiles;
188 Если (ParseRsp2<tchar>(context.tracker, instance, cmdLine.data(), cmdLine.size(), TC(""), codeFiles))
189   Вызывает TraverseCodeFiles(context, instance, codeFiles, ruleIndex)
```

<a id="sym-1151352"></a>

## uba::DependencyCrawler::ParseRsp

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 194 · function

```
bool uba::DependencyCrawler::ParseRsp(TrackWorkScope & tracker,Instance & instance,const StringView & rsp,CodeFiles & outCodeFiles)
```

AST · строки 194–206

```
196 Объявляет — StringBuffer<> fixedPath;
197 Вызывает FixPath(rsp.data, instance.workDir.data(), instance.workDir.size(), fixedPath)
198 Если (!instance.devirtualizePathFunc(fixedPath))
199   Вызывает UBA_LOG_DEVIRTUALIZATION_ERROR("Failed to devirtualize path %s in %s", fixedPath.data, rsp.data)
200 Если (CaseInsensitiveFs)
201   Вызывает fixedPath.MakeLower()
202 Объявляет — bool stopCrawling = false;
203 Если (!instance.createFileFunc(tracker, fixedPath, [&](const void* data, u64 dataSize) { return ParseRsp2<char>(tracker, instance, data, dataSize, rsp.data, outCodeFiles); }, stopCrawling))
204   Возвращает stopCrawling ? false : m_logger.Warning(TC("Failed to parse rsp %s"), rsp.data)
205 Возвращает true
```

<a id="sym-1151353"></a>

## uba::DependencyCrawler::ParseRsp::__anone0c75b8d0302

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 203 · function

```
uba::DependencyCrawler::ParseRsp::__anone0c75b8d0302(const void* data, u64 dataSize)
```

Лямбда AST · строки 203–203

```
203 Захват лямбды — [&]
203 Возвращает ParseRsp2<char>(tracker, instance, data, dataSize, rsp.data, outCodeFiles)
```

<a id="sym-1151354"></a>

## uba::DependencyCrawler::ParseRsp2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 209 · function

```
bool uba::DependencyCrawler::ParseRsp2(TrackWorkScope & tracker,Instance & instance,const void * data,u64 dataSize,const tchar * rsp,CodeFiles & outCodeFiles)
```

AST · строки 209–537

```
211 Объявляет — auto AddCodeFile = [&](StringView file, bool pushFront, bool hasPch, bool fixPath = true) { UBA_CRAWLER_DEBUG_PRINT("CODEFILE", file.data); StringBuffer<> fixedPath2; if (fixPath) { FixPath(file.data, instance.workDir.data(), instance.workDir.size(), fixedPath2); if (!instance.devirtualizePathFunc(fixedPath2)) UBA_LOG_DEVIRTUALIZATION_ERROR("Failed to devirtualize path %s in %s", fixedPath2.data, rsp); if (CaseInsensitiveFs) fixedPath2.MakeLower(); file = fixedPath2; } if (pushFront) outCodeFiles.push_front({file.ToString(), hasPch}); else outCodeFiles.push_back({file.ToString(), hasPch}); };
231 Объявляет — auto AddRoot = [&](const StringView& path) { UBA_CRAWLER_DEBUG_PRINT("ROOT", path.data); StringBuffer<> fixedPath2; FixPath(path.data, instance.workDir.data(), instance.workDir.size(), fixedPath2); if (!instance.devirtualizePathFunc(fixedPath2)) UBA_LOG_DEVIRTUALIZATION_ERROR("Failed to devirtualize path %s in %s", fixedPath2.data, rsp); if (CaseInsensitiveFs) fixedPath2.MakeLower(); fixedPath2.EnsureEndsWithSlash(); BloomFilter bloomFilter; if (m_useBloomFilter) { m_traverseFilesFunc(fixedPath2, [&](const StringView& file, bool isDirectory) { bloomFilter.Add(ToStringKey(file)); }); if (bloomFilter.IsEmpty()) return; } instance.includeRoots.push_back({fixedPath2.ToString(), bloomFilter}); };
255 Объявляет — auto IgnoreOption = [](const StringView& path) { UBA_CRAWLER_DEBUG_PRINT("IGNORED", path.data); };
257 Если (instance.type == DependencyCrawlerType_MsvcCompiler)
259   Операция — struct MsvcOptionWithArg { const StringView name; bool addRoot; }
260   Объявляет — const MsvcOptionWithArg msvcOptionsWithArg[] = { { TCV("/I"), true }, { TCV("/external:I"), true }, { TCV("/imsvc"), true }, { TCV("/experimental:log"), false }, { TCV("/analyze:log"), false }, { TCV("/sourceDependencies"), false }, { TCV("/headerUnit:quote"), false }, };
271   Объявляет — constexpr const tchar* clangClOptionsWithArg[] = { TC("-D"), TC("-x"), TC("-o"), TC("-include"), TC("-include-pch"), TC("-vctoolsdir"), TC("-Xclang"), TC("-target"), TC("-arch"), };
284   Объявляет — StringBuffer<> prevArg;
285   Объявляет — bool addRoot = false;
286   Объявляет — bool handled = false;
287   Вызывает ParseArguments((const CharType*)data, dataSize, [&](const CharType* arg, u32 argLen) { StringBuffer<> sb; sb.Append(arg, argLen); if (handled) { handled = false; if (addRoot) AddRoot(sb); else IgnoreOption(sb); addRoot = false; return; } else if (sb[0] == '/') { for (auto& option : msvcOptionsWithArg) { if (!option.name.Equals(sb)) continue; addRoot = option.addRoot; handled = true; return; } if (sb.StartsWith(TC("/FI"))) { // Check if there is a precompiled header deps file StringBuffer<> fixedFile; FixPath(sb.data + 3, instance.workDir.data(), instance.workDir.size(), fixedFile); if (!instance.devirtualizePathFunc(fixedFile)) UBA_LOG_DEVIRTUALIZATION_ERROR("Failed to devirtualize path %s in %s", fixedFile.data, rsp); if (CaseInsensitiveFs) fixedFile.MakeLower(); if (fixedFile.Contains(TC("\\Definitions."))) { AddCodeFile(fixedFile, true, false, false); } else { StringKey key = ToStringKey(fixedFile); SCOPED_FUTEX(m_handledFiles.lookupLock, lock); auto insres = m_handledFiles.lookup.try_emplace(key); lock.Leave(); HandledFile& handledFile = insres.first->second; SCOPED_FUTEX(handledFile.lock, fileLock); if (!handledFile.handled) { handledFile.handled = true; fixedFile.Append(TCV(".pch")); u32 attributes = 0; bool hasPch = m_fileExistsFunc(fixedFile, attributes); fixedFile.Resize(fixedFile.count - 4); AddCodeFile(fixedFile, true, hasPch, false); } } prevArg.Clear(); return; } else if (sb.StartsWith(TC("/Yu"))) { instance.usePch = true; prevArg.Clear(); return; } else { IgnoreOption(sb); } prevArg = sb; } else if (sb[0] == '-') { for (auto option : clangClOptionsWithArg) handled |= sb.Equals(option); if (sb.StartsWith(TC("-resource-dir"), false)) { instance.builtinIncludesDir = sb.data + 14; instance.builtinIncludesDir += TC("/include"); UBA_CRAWLER_DEBUG_PRINT("RESOURCEDIR", sb.data + 14); } else if (sb.StartsWith(TCV("-I"), false)) // clang-cl.exe allows this { AddRoot(StringView(sb).Skip(2)); } else IgnoreOption(sb); } else if (sb[0] == '@') { ParseRsp(tracker, instance, StringView(sb).Skip(1), outCodeFiles); } else { AddCodeFile(sb, false, false); } })
392 Иначе
392   Если (instance.type == DependencyCrawlerType_ClangCompiler)
394     Операция — enum ArgType { ArgType_None, ArgType_Ignore, ArgType_RootPath, ArgType_ISysRootPath, ArgType_ResourceDir, ArgType_Code }
395     Операция — struct OptionWithArg { const StringView name; ArgType type; }
396     Объявляет — constexpr const OptionWithArg dashOptionsWithArg[] = { { TCV("-D"), ArgType_Ignore }, { TCV("-x"), ArgType_Ignore }, { TCV("-o"), ArgType_Ignore }, { TCV("-include"), ArgType_Code }, { TCV("-include-pch"), ArgType_Code }, { TCV("-vctoolsdir"), ArgType_Ignore }, { TCV("-Xclang"), ArgType_Ignore }, { TCV("-target"), ArgType_Ignore }, { TCV("-arch"), ArgType_Ignore }, { TCV("--sysroot"), ArgType_RootPath}, { TCV("-isystem"), ArgType_RootPath }, { TCV("-isysroot"), ArgType_ISysRootPath }, { TCV("-internal-isystem"), ArgType_RootPath }, { TCV("-I"), ArgType_RootPath }, { TCV("-F"), ArgType_RootPath }, { TCV("-resource-dir"), ArgType_ResourceDir }, { TCV("-dependency-file"), ArgType_Ignore }, { TCV("-internal-externc-isystem"), ArgType_Ignore }, { TCV("-MT"), ArgType_Ignore }, };
420     Объявляет — ArgType type = ArgType_None;
421     Вызывает ParseArguments((const char*)data, dataSize, [&](const char* arg, u32 argLen) { StringBuffer<> sb; sb.Append(arg, argLen); if (type == ArgType_None) { if (sb[0] == '-') { for (auto& option : dashOptionsWithArg) { if (!sb.Equals(option.name, false)) continue; //prevArg = sb; // Arg comes in next parse call type = option.type; return; } if (auto equalsPos = TStrchr(sb.data, '=')) { u32 equalsOffset = u32(equalsPos - sb.data); StringView option2(sb.data, equalsOffset); for (auto option : dashOptionsWithArg) { if (!option2.Equals(option.name, false)) continue; ++equalsOffset; sb.Clear().Append(arg + equalsOffset, argLen - equalsOffset); type = option.type; //prevArg = option; break; } } else if (sb.StartsWith(TC("-I"), false)) { type = ArgType_RootPath; sb.Clear().Append(arg + 2, argLen - 2); } else if (sb.StartsWith(TC("-isystem"), false)) { type = ArgType_RootPath; sb.Clear().Append(arg + 8, argLen - 8); } if (type == ArgType_None) { IgnoreOption(sb); return; } } } if (type != ArgType_None) { switch (type) { case ArgType_RootPath: AddRoot(sb); break; case ArgType_ISysRootPath: AddRoot(sb); #if PLATFORM_MAC instance.frameworksDir = sb.data; instance.frameworksDir += TC("/System/Library/Frameworks/"); instance.builtinIncludesDir = sb.data; instance.builtinIncludesDir += TC("/usr/include"); #endif break; case ArgType_Code: if (sb.EndsWith(TCV(".gch")) || sb.EndsWith(TCV(".pch"))) sb.Resize(sb.count - 4); AddCodeFile(sb, true, false); break; case ArgType_ResourceDir: instance.builtinIncludesDir = sb.data; instance.builtinIncludesDir += TC("/include"); break; default: IgnoreOption(sb); } type = ArgType_None; return; } else if (sb[0] == '@') ParseRsp(tracker, instance, StringView(sb).Skip(1), outCodeFiles); else if (sb.Contains('/')) AddCodeFile(sb, false, false); else IgnoreOption(sb); })
512   Иначе
512     Если (instance.type == DependencyCrawlerType_MsvcLinker)
514       Объявляет — StringBuffer<> prevArg;
515       Вызывает ParseArguments((const char*)data, dataSize, [&](const char* arg, u32 argLen) { StringBuffer<> sb; sb.Append(arg, argLen); if (sb[0] == '/') { if (sb.StartsWith(TC("/LIBPATH"))) AddRoot(StringView(sb).Skip(9)); return; } else { if (sb.EndsWith(TCV(".obj"))) AddCodeFile(sb, false, false); if (sb.Contains('/') && sb.EndsWith(TCV(".lib"))) AddCodeFile(sb, false, false); } })
536 Возвращает true
```

<a id="sym-1151355"></a>

## uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0402

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 212 · function

```
uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0402(StringView file, bool pushFront, bool hasPch, bool fixPath = true)
```

Лямбда AST · строки 212–229

```
211 Захват лямбды — [&]
213 Вызывает UBA_CRAWLER_DEBUG_PRINT("CODEFILE", file.data)
214 Объявляет — StringBuffer<> fixedPath2;
215 Если (fixPath)
217   Вызывает FixPath(file.data, instance.workDir.data(), instance.workDir.size(), fixedPath2)
218   Если (!instance.devirtualizePathFunc(fixedPath2))
219     Вызывает UBA_LOG_DEVIRTUALIZATION_ERROR("Failed to devirtualize path %s in %s", fixedPath2.data, rsp)
221   Если (CaseInsensitiveFs)
222     Вызывает fixedPath2.MakeLower()
223   Записывает в file значение fixedPath2
225 Если (pushFront)
226   Вызывает outCodeFiles.push_front({file.ToString(), hasPch})
227 Иначе
228   Вызывает outCodeFiles.push_back({file.ToString(), hasPch})
```

<a id="sym-1151356"></a>

## uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0502

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 232 · function

```
uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0502(const StringView& path)
```

Лямбда AST · строки 232–253

```
231 Захват лямбды — [&]
233 Вызывает UBA_CRAWLER_DEBUG_PRINT("ROOT", path.data)
234 Объявляет — StringBuffer<> fixedPath2;
235 Вызывает FixPath(path.data, instance.workDir.data(), instance.workDir.size(), fixedPath2)
236 Если (!instance.devirtualizePathFunc(fixedPath2))
237   Вызывает UBA_LOG_DEVIRTUALIZATION_ERROR("Failed to devirtualize path %s in %s", fixedPath2.data, rsp)
238 Если (CaseInsensitiveFs)
239   Вызывает fixedPath2.MakeLower()
240 Вызывает fixedPath2.EnsureEndsWithSlash()
242 Объявляет — BloomFilter bloomFilter;
243 Если (m_useBloomFilter)
245   Вызывает m_traverseFilesFunc(fixedPath2, [&](const StringView& file, bool isDirectory) { bloomFilter.Add(ToStringKey(file)); })
249   Если (bloomFilter.IsEmpty())
250     Завершает вызов без значения
252 Вызывает instance.includeRoots.push_back({fixedPath2.ToString(), bloomFilter})
```

<a id="sym-1151357"></a>

## uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0502::__anone0c75b8d0602

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 246 · function

```
uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0502::__anone0c75b8d0602(const StringView& file, bool isDirectory)
```

Лямбда AST · строки 246–248

```
245 Захват лямбды — [&]
247 Вызывает bloomFilter.Add(ToStringKey(file))
```

<a id="sym-1151358"></a>

## uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0702

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 255 · function

```
uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0702(const StringView& path)
```

Лямбда AST · строки 255–255

```
255 Захват лямбды — []
255 Вызывает UBA_CRAWLER_DEBUG_PRINT("IGNORED", path.data)
```

<a id="sym-1151359"></a>

## uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0802

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 288 · function

```
uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0802(const CharType* arg, u32 argLen)
```

Лямбда AST · строки 288–390

```
287 Захват лямбды — [&]
289 Объявляет — StringBuffer<> sb;
290 Вызывает sb.Append(arg, argLen)
292 Если (handled)
294   Записывает в handled значение false
295   Если (addRoot)
296     Вызывает AddRoot(sb)
297   Иначе
298     Вызывает IgnoreOption(sb)
299   Записывает в addRoot значение false
300   Завершает вызов без значения
302 Иначе
302   Если (sb[0] == '/')
304     Перебор — for (auto& option : msvcOptionsWithArg)
306       Если (!option.name.Equals(sb))
307         Переходит к следующей итерации — continue;
308       Записывает в addRoot значение option.addRoot
309       Записывает в handled значение true
310       Завершает вызов без значения
313     Если (sb.StartsWith(TC("/FI")))
316       Объявляет — StringBuffer<> fixedFile;
317       Вызывает FixPath(sb.data + 3, instance.workDir.data(), instance.workDir.size(), fixedFile)
318       Если (!instance.devirtualizePathFunc(fixedFile))
319         Вызывает UBA_LOG_DEVIRTUALIZATION_ERROR("Failed to devirtualize path %s in %s", fixedFile.data, rsp)
321       Если (CaseInsensitiveFs)
322         Вызывает fixedFile.MakeLower()
324       Если (fixedFile.Contains(TC("\\Definitions.")))
326         Вызывает AddCodeFile(fixedFile, true, false, false)
328       Иначе
330         Объявляет — StringKey key = ToStringKey(fixedFile);
331         Вызывает SCOPED_FUTEX(m_handledFiles.lookupLock, lock)
332         Объявляет — auto insres = m_handledFiles.lookup.try_emplace(key);
333         Вызывает lock.Leave()
335         Объявляет — HandledFile& handledFile = insres.first->second;
336         Вызывает SCOPED_FUTEX(handledFile.lock, fileLock)
337         Если (!handledFile.handled)
339           Записывает в handledFile.handled значение true
341           Вызывает fixedFile.Append(TCV(".pch"))
343           Объявляет — u32 attributes = 0;
344           Объявляет — bool hasPch = m_fileExistsFunc(fixedFile, attributes);
345           Вызывает fixedFile.Resize(fixedFile.count - 4)
346           Вызывает AddCodeFile(fixedFile, true, hasPch, false)
350       Вызывает prevArg.Clear()
351       Завершает вызов без значения
353     Иначе
353       Если (sb.StartsWith(TC("/Yu")))
355         Записывает в instance.usePch значение true
356         Вызывает prevArg.Clear()
357         Завершает вызов без значения
359       Иначе
361         Вызывает IgnoreOption(sb)
363     Записывает в prevArg значение sb
365   Иначе
365     Если (sb[0] == '-')
367       Перебор — for (auto option : clangClOptionsWithArg)
368         Обновляет handled операцией |= с sb.Equals(option)
369       Если (sb.StartsWith(TC("-resource-dir"), false))
371         Записывает в instance.builtinIncludesDir значение sb.data + 14
372         Обновляет instance.builtinIncludesDir операцией += с TC("/include")
373         Вызывает UBA_CRAWLER_DEBUG_PRINT("RESOURCEDIR", sb.data + 14)
375       Иначе
375         Если (sb.StartsWith(TCV("-I"), false))
377           Вызывает AddRoot(StringView(sb).Skip(2))
379         Иначе
380           Вызывает IgnoreOption(sb)
382     Иначе
382       Если (sb[0] == '@')
384         Вызывает ParseRsp(tracker, instance, StringView(sb).Skip(1), outCodeFiles)
386       Иначе
388         Вызывает AddCodeFile(sb, false, false)
```

<a id="sym-1151360"></a>

## uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0902

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 422 · function

```
uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0902(const char* arg, u32 argLen)
```

Лямбда AST · строки 422–510

```
421 Захват лямбды — [&]
423 Объявляет — StringBuffer<> sb;
424 Вызывает sb.Append(arg, argLen)
426 Если (type == ArgType_None)
428   Если (sb[0] == '-')
430     Перебор — for (auto& option : dashOptionsWithArg)
432       Если (!sb.Equals(option.name, false))
433         Переходит к следующей итерации — continue;
435       Записывает в type значение option.type
436       Завершает вызов без значения
439     Если (auto equalsPos = TStrchr(sb.data, '='))
441       Объявляет — u32 equalsOffset = u32(equalsPos - sb.data);
442       Объявляет — StringView option2(sb.data, equalsOffset);
443       Перебор — for (auto option : dashOptionsWithArg)
445         Если (!option2.Equals(option.name, false))
446           Переходит к следующей итерации — continue;
447         Операция — ++equalsOffset
448         Вызывает sb.Clear().Append(arg + equalsOffset, argLen - equalsOffset)
449         Записывает в type значение option.type
451         Выходит из ближайшего цикла или switch — break;
454     Иначе
454       Если (sb.StartsWith(TC("-I"), false))
456         Записывает в type значение ArgType_RootPath
457         Вызывает sb.Clear().Append(arg + 2, argLen - 2)
459       Иначе
459         Если (sb.StartsWith(TC("-isystem"), false))
461           Записывает в type значение ArgType_RootPath
462           Вызывает sb.Clear().Append(arg + 8, argLen - 8)
464     Если (type == ArgType_None)
466       Вызывает IgnoreOption(sb)
467       Завершает вызов без значения
472 Если (type != ArgType_None)
474   Выбор ветви — switch (type)
476     Ветка ArgType_RootPath
477       Вызывает AddRoot(sb)
478       Выходит из ближайшего цикла или switch — break;
479     Ветка ArgType_ISysRootPath
480       Вызывает AddRoot(sb)
481     Ветка препроцессора — #if PLATFORM_MAC
482       Записывает в instance.frameworksDir значение sb.data
483       Обновляет instance.frameworksDir операцией += с TC("/System/Library/Frameworks/")
484       Записывает в instance.builtinIncludesDir значение sb.data
485       Обновляет instance.builtinIncludesDir операцией += с TC("/usr/include")
487     Выходит из ближайшего цикла или switch — break;
489     Ветка ArgType_Code
490       Если (sb.EndsWith(TCV(".gch")) || sb.EndsWith(TCV(".pch")))
491         Вызывает sb.Resize(sb.count - 4)
492       Вызывает AddCodeFile(sb, true, false)
493       Выходит из ближайшего цикла или switch — break;
494     Ветка ArgType_ResourceDir
495       Записывает в instance.builtinIncludesDir значение sb.data
496       Обновляет instance.builtinIncludesDir операцией += с TC("/include")
497       Выходит из ближайшего цикла или switch — break;
498     Ветка default
499       Вызывает IgnoreOption(sb)
501   Записывает в type значение ArgType_None
502   Завершает вызов без значения
504 Иначе
504   Если (sb[0] == '@')
505     Вызывает ParseRsp(tracker, instance, StringView(sb).Skip(1), outCodeFiles)
506   Иначе
506     Если (sb.Contains('/'))
507       Вызывает AddCodeFile(sb, false, false)
508     Иначе
509       Вызывает IgnoreOption(sb)
```

<a id="sym-1151361"></a>

## uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0a02

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 516 · function

```
uba::DependencyCrawler::ParseRsp2::__anone0c75b8d0a02(const char* arg, u32 argLen)
```

Лямбда AST · строки 516–533

```
515 Захват лямбды — [&]
517 Объявляет — StringBuffer<> sb;
518 Вызывает sb.Append(arg, argLen)
520 Если (sb[0] == '/')
522   Если (sb.StartsWith(TC("/LIBPATH")))
523     Вызывает AddRoot(StringView(sb).Skip(9))
524   Завершает вызов без значения
526 Иначе
528   Если (sb.EndsWith(TCV(".obj")))
529     Вызывает AddCodeFile(sb, false, false)
530   Если (sb.Contains('/') && sb.EndsWith(TCV(".lib")))
531     Вызывает AddCodeFile(sb, false, false)
```

<a id="sym-1151362"></a>

## uba::DependencyCrawler::ParsePch

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 539 · function

```
bool uba::DependencyCrawler::ParsePch(Pch & pch,Instance & instance,const void * data,u64 dataSize)
```

AST · строки 539–585

```
541 Объявляет — auto AddHandled = [&](const StringView& str) { StringBuffer<> fullPath; FixPath(str.data, nullptr, 0, fullPath); //instance.devirtualizePathFunc(fullPath); // These paths are never virtual if (CaseInsensitiveFs) fullPath.MakeLower(); StringKey key = ToStringKey(fullPath); pch.files.insert(key); };
552 Объявляет — StringBuffer<> line;
553 Объявляет — char lastChar = 0;
555 Объявляет — const char* it = (const char*)data;
556 Объявляет — const char* end = it + dataSize;
557 Цикл — for (; it != end; lastChar = *it, ++it)
559   Если ((line.count == 0 && (*it == ' ' || *it == '\t')) || *it == '\r')
560     Переходит к следующей итерации — continue;
561   Если (*it == '\\' && lastChar == ' ')
563     Вызывает line.Resize(line.count - 1)
564     Если (line[line.count-1] != ':')
565       Вызывает AddHandled(line)
566     Вызывает line.Clear()
567     Переходит к следующей итерации — continue;
570   Если (*it == '\n')
572     Если (line.count > 3 && !line.Contains(TC("\":")))
574       Вызывает AddHandled(line)
576     Вызывает line.Clear()
577     Переходит к следующей итерации — continue;
580   Если (*it == ' ' && lastChar == '\\')
581     Операция — --line.count
582   Вызывает line.Append(*it)
584 Возвращает true
```

<a id="sym-1151363"></a>

## uba::DependencyCrawler::ParsePch::__anone0c75b8d0b02

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 542 · function

```
uba::DependencyCrawler::ParsePch::__anone0c75b8d0b02(const StringView& str)
```

Лямбда AST · строки 542–550

```
541 Захват лямбды — [&]
543 Объявляет — StringBuffer<> fullPath;
544 Вызывает FixPath(str.data, nullptr, 0, fullPath)
546 Если (CaseInsensitiveFs)
547   Вызывает fullPath.MakeLower()
548 Объявляет — StringKey key = ToStringKey(fullPath);
549 Вызывает pch.files.insert(key)
```

<a id="sym-1151364"></a>

## uba::DependencyCrawler::ParseCodeFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 587 · function

```
bool uba::DependencyCrawler::ParseCodeFile(TrackWorkScope & tracker,Instance & instance,HandledFiles & handledFiles,const StringView & codeFile,bool parseDefines,const StringView & caller)
```

AST · строки 587–593

```
589 Объявляет — bool stopCrawling = false;
590 Если (!instance.createFileFunc(tracker, codeFile, [&](const void* data, u64 dataSize) { return ParseCodeFile2(tracker, instance, handledFiles, data, dataSize, codeFile, parseDefines); }, stopCrawling))
591   Возвращает stopCrawling ? false : m_logger.Warning(TC("Failed to parse code file %s found in %s"), codeFile.data, caller.data)
592 Возвращает true
```

<a id="sym-1151365"></a>

## uba::DependencyCrawler::ParseCodeFile::__anone0c75b8d0c02

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 590 · function

```
uba::DependencyCrawler::ParseCodeFile::__anone0c75b8d0c02(const void* data, u64 dataSize)
```

Лямбда AST · строки 590–590

```
590 Захват лямбды — [&]
590 Возвращает ParseCodeFile2(tracker, instance, handledFiles, data, dataSize, codeFile, parseDefines)
```

<a id="sym-1151366"></a>

## uba::DependencyCrawler::ParseCodeFile2

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 595 · function

```
bool uba::DependencyCrawler::ParseCodeFile2(TrackWorkScope & tracker,Instance & instance,HandledFiles & handledFiles,const void * data,u64 dataSize,const StringView & codeFile,bool parseDefines)
```

AST · строки 595–827

```
597 Вызывает UBA_CRAWLER_DEBUG_PRINT("PARSE", codeFile.data)
599 Объявляет — const char* it = (const char*)data;
600 Объявляет — const char* end = it + dataSize;
601 Объявляет — bool hasNonSpace = false;
603 Цикл с условием — while (it < end)
605   Если (*it == '#' && !hasNonSpace)
607     Операция — ++it
608     Цикл с условием — while (*it == ' ' || *it == '\t')
609       Операция — ++it
611     Объявляет — bool isInclude = strncmp(it, "include", 7) == 0;
612     Объявляет — bool isImport = false;
614     Ветка препроцессора — #if PLATFORM_MAC
615       Если (!isInclude)
616         Записывает в isImport значение strncmp(it, "import", 6) == 0
619     Если (isInclude || isImport)
621       Обновляет it операцией += с isInclude ? 7 : 6
623       Цикл с условием — while (*it == ' ' || *it == '\t')
624         Операция — ++it
625       Объявляет — StringBuffer<> include;
626       Объявляет — bool isQuote = false;
628       Если (*it == '\"' || *it == '<')
630         Записывает в isQuote значение *it == '\"'
631         Объявляет — char endChar = isQuote ? '\"' : '>';
632         Операция — ++it
633         Объявляет — const char* includeStart = it;
634         Объявляет — const char* includeEnd = strchr(it, endChar);
635         Если (!includeEnd)
636           Выходит из ближайшего цикла или switch — break;
637         Объявляет — u64 includeLen = includeEnd - includeStart;
638         Если (includeLen >= include.capacity)
639           Выходит из ближайшего цикла или switch — break;
640         Записывает в it значение includeEnd + 1
641         Вызывает include.Append(includeStart, u32(includeLen))
643       Иначе
645         Объявляет — const char* defineBegin = it;
646         Объявляет — const char* defineEnd = nullptr;
647         Объявляет — const char* argBegin = nullptr;
648         Объявляет — const char* argEnd = nullptr;
650         Цикл с условием — while (it < end)
652           Если (*it == '\r' || *it == '\n')
654             Если (!defineEnd)
655               Записывает в defineEnd значение it
656             Выходит из ближайшего цикла или switch — break;
658           Иначе
658             Если (*it == ' ' || *it == '\t')
660               Если (!defineEnd)
661                 Записывает в defineEnd значение it
663             Иначе
663               Если (*it == '(')
665                 Записывает в defineEnd значение it
666                 Записывает в argBegin значение it + 1
668               Иначе
668                 Если (*it == ')')
670                   Записывает в argEnd значение it
671                   Выходит из ближайшего цикла или switch — break;
673                 Иначе
673                   Если (!argBegin && defineEnd)
674                     Выходит из ближайшего цикла или switch — break;
675           Операция — ++it
678         Объявляет — u32 defineLen = u32(defineEnd - defineBegin);
679         Если (argBegin)
681           Объявляет — u64 argLen = argEnd - argBegin;
682           Если (argLen < include.capacity - 32)
684             Если (strncmp(defineBegin, "UE_INLINE_GENERATED_CPP_BY_NAME", defineLen) == 0)
686               Вызывает include.Append(argBegin, u32(argLen)).Append(TCV(".gen.cpp"))
688             Иначе
688               Если (strncmp(defineBegin, "COMPILED_PLATFORM_HEADER", defineLen) == 0)
690                 Если (!instance.platform.empty())
692                   Если (!instance.platformIsExtension)
693                     Вызывает include.Append(instance.platform).Append(PathSeparator)
694                   Вызывает include.Append(instance.platform).Append(argBegin, u32(argLen))
699         Иначе
699           Если (defineBegin)
701             Если (strncmp(defineBegin, "PER_MODULE_INLINE_FILE", defineLen) == 0)
703               Вызывает include.Append(TCV("HAL/PerModuleInline.inl"))
708       Если (!include.IsEmpty())
710         Если (CaseInsensitiveFs)
711           Вызывает include.MakeLower()
712         Вызывает include.FixPathSeparators()
714         Объявляет — auto work = [this, ref = InstanceRef(instance), isQuote, isInclude, include2 = include.ToString(), codeFile2 = codeFile.ToString(), hf = &handledFiles, parseDefines](const WorkContext& context) { auto& instance = ref.instance; auto& handledFiles = *hf; if (isInclude) { if (isQuote) { StringBuffer<> localDir; if (const tchar* lastSeparator = TStrrchr(codeFile2.c_str(), PathSeparator)) if (HandleInclude(context.tracker, instance, handledFiles, localDir.Append(codeFile2.c_str(), lastSeparator - codeFile2.c_str() + 1), include2, codeFile2, parseDefines)) return; } StringView keyView; if (const tchar* firstSeparator = TStrchr(include2.c_str(), PathSeparator)) keyView = StringView(include2.c_str(), u32(firstSeparator - include2.c_str())); else keyView = StringView(include2); StringKey fileKey = ToStringKey(keyView); for (auto& root : instance.includeRoots) { if (m_useBloomFilter && root.bloomFilter.IsGuaranteedMiss(fileKey)) continue; if (HandleInclude(context.tracker, instance, handledFiles, root.path, include2, codeFile2, parseDefines)) return; } } #if PLATFORM_MAC if (!instance.frameworksDir.empty()) { if (const tchar* firstSlash = TStrchr(include2.c_str(), '/')) { // TODO: Make a nicer solution for Frameworks in Frameworks. Also this is not the fastest doing HandleInclude on all these paths const StringView frameworkRoots[] = { TCV(""), TCV("CoreServices.framework/Frameworks/"), TCV("ApplicationServices.framework/Frameworks/"), TCV("Carbon.framework/Frameworks/") }; for (auto frameworkRoot : frameworkRoots) { StringBuffer<> tmp; tmp.Append(instance.frameworksDir).Append(frameworkRoot).Append(include2.c_str(), firstSlash - include2.c_str()).Append(TCV(".framework/")); u64 frameworkLen = tmp.count; tmp.Append(TCV("Headers")).Append(firstSlash); if (!HandleInclude(context.tracker, instance, handledFiles, {}, tmp, codeFile2, parseDefines)) continue; tmp.Resize(frameworkLen).Append(TCV("Modules/module.modulemap")); instance.devirtualizePathFunc(tmp); if (CaseInsensitiveFs) tmp.MakeLower(); StringKey moduleKey = ToStringKey(tmp); SCOPED_FUTEX(handledFiles.lookupLock, lock); if (!handledFiles.lookup.try_emplace(moduleKey).second) return; lock.Leave(); bool stopCrawling = false; instance.createFileFunc(context.tracker, tmp, {}, stopCrawling); return; } } } #endif };
778         Если (parseDefines)
779           Вызывает work({tracker})
780         Иначе
781           Вызывает m_workManager.AddWork(std::move(work), 1, TC("CrawlIncludes"), ColorWork, WorkPriority_Low, &m_bottleneck)
784     Иначе
784       Если (parseDefines && strncmp(it, "define", 6) == 0)
786         Обновляет it операцией += с 6
788         Объявляет — auto parseDefine = [&](const char* define, u32 defineLength, TString& out) { if (strncmp(it, define, defineLength) != 0) return false; it += defineLength; while (it < end && (*it == '\t' || *it == ' ')) ++it; const char* platformBegin = it; while (it < end && *it != '\t' && *it != ' ' && *it != '\r' && *it != '\n') ++it; out.assign(platformBegin, it); return true; };
802         Цикл с условием — while (*it == ' ' || *it == '\t')
803           Операция — ++it
804         Объявляет — TString platformIsExtension;
805         Если (parseDefine("UBT_COMPILED_PLATFORM", 21, instance.compiledPlatform))
807         Иначе
807           Если (parseDefine("OVERRIDE_PLATFORM_HEADER_NAME", 29, instance.overriddenPlatformName))
809           Иначе
809             Если (parseDefine("PLATFORM_IS_EXTENSION", 21, platformIsExtension))
811               Записывает в instance.platformIsExtension значение platformIsExtension != TC("0")
815   Иначе
815     Если (*it == '\n')
817       Записывает в hasNonSpace значение false
819     Иначе
819       Если (*it != ' ' && *it != '\t')
821         Записывает в hasNonSpace значение true
823   Операция — ++it
826 Возвращает true
```

<a id="sym-1151367"></a>

## uba::DependencyCrawler::ParseCodeFile2::__anone0c75b8d0d02

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 716 · function

```
uba::DependencyCrawler::ParseCodeFile2::__anone0c75b8d0d02(const WorkContext& context)
```

Лямбда AST · строки 716–777

```
715 Захват лямбды — [this, ref = InstanceRef(instance), isQuote, isInclude, include2 = include.ToString(), codeFile2 = codeFile.ToString(), hf = &handledFiles, parseDefines]
717 Объявляет — auto& instance = ref.instance;
718 Объявляет — auto& handledFiles = *hf;
719 Если (isInclude)
721   Если (isQuote)
723     Объявляет — StringBuffer<> localDir;
724     Если (const tchar* lastSeparator = TStrrchr(codeFile2.c_str(), PathSeparator))
725       Если (HandleInclude(context.tracker, instance, handledFiles, localDir.Append(codeFile2.c_str(), lastSeparator - codeFile2.c_str() + 1), include2, codeFile2, parseDefines))
726         Завершает вызов без значения
729   Объявляет — StringView keyView;
730   Если (const tchar* firstSeparator = TStrchr(include2.c_str(), PathSeparator))
731     Записывает в keyView значение StringView(include2.c_str(), u32(firstSeparator - include2.c_str()))
732   Иначе
733     Записывает в keyView значение StringView(include2)
734   Объявляет — StringKey fileKey = ToStringKey(keyView);
736   Перебор — for (auto& root : instance.includeRoots)
738     Если (m_useBloomFilter && root.bloomFilter.IsGuaranteedMiss(fileKey))
739       Переходит к следующей итерации — continue;
740     Если (HandleInclude(context.tracker, instance, handledFiles, root.path, include2, codeFile2, parseDefines))
741       Завершает вызов без значения
745 Ветка препроцессора — #if PLATFORM_MAC
746   Если (!instance.frameworksDir.empty())
748     Если (const tchar* firstSlash = TStrchr(include2.c_str(), '/'))
751       Объявляет — const StringView frameworkRoots[] = { TCV(""), TCV("CoreServices.framework/Frameworks/"), TCV("ApplicationServices.framework/Frameworks/"), TCV("Carbon.framework/Frameworks/") };
753       Перебор — for (auto frameworkRoot : frameworkRoots)
755         Объявляет — StringBuffer<> tmp;
756         Вызывает tmp.Append(instance.frameworksDir).Append(frameworkRoot).Append(include2.c_str(), firstSlash - include2.c_str()).Append(TCV(".framework/"))
757         Объявляет — u64 frameworkLen = tmp.count;
758         Вызывает tmp.Append(TCV("Headers")).Append(firstSlash)
759         Если (!HandleInclude(context.tracker, instance, handledFiles, {}, tmp, codeFile2, parseDefines))
760           Переходит к следующей итерации — continue;
761         Вызывает tmp.Resize(frameworkLen).Append(TCV("Modules/module.modulemap"))
762         Вызывает instance.devirtualizePathFunc(tmp)
763         Если (CaseInsensitiveFs)
764           Вызывает tmp.MakeLower()
765         Объявляет — StringKey moduleKey = ToStringKey(tmp);
766         Вызывает SCOPED_FUTEX(handledFiles.lookupLock, lock)
767         Если (!handledFiles.lookup.try_emplace(moduleKey).second)
768           Завершает вызов без значения
769         Вызывает lock.Leave()
770         Объявляет — bool stopCrawling = false;
771         Вызывает instance.createFileFunc(context.tracker, tmp, {}, stopCrawling)
772         Завершает вызов без значения
```

<a id="sym-1151368"></a>

## uba::DependencyCrawler::ParseCodeFile2::__anone0c75b8d0e02

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 789 · function

```
uba::DependencyCrawler::ParseCodeFile2::__anone0c75b8d0e02(const char* define, u32 defineLength, TString& out)
```

Лямбда AST · строки 789–800

```
788 Захват лямбды — [&]
790 Если (strncmp(it, define, defineLength) != 0)
791   Возвращает false
792 Обновляет it операцией += с defineLength
793 Цикл с условием — while (it < end && (*it == '\t' || *it == ' '))
794   Операция — ++it
795 Объявляет — const char* platformBegin = it;
796 Цикл с условием — while (it < end && *it != '\t' && *it != ' ' && *it != '\r' && *it != '\n')
797   Операция — ++it
798 Вызывает out.assign(platformBegin, it)
799 Возвращает true
```

<a id="sym-1151369"></a>

## uba::DependencyCrawler::HandleInclude

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 829 · function

```
bool uba::DependencyCrawler::HandleInclude(TrackWorkScope & tracker,Instance & instance,HandledFiles & handledFiles,const StringView & rootPath,const StringView & include,const StringView & codeFile,bool parseDefines)
```

AST · строки 829–863

```
831 Если (include.EndsWith(TCV(".ush")))
832   Возвращает true
833 Объявляет — StringBuffer<> fullPath;
834 Вызывает FixPath(include.data, rootPath.data, rootPath.count, fullPath)
835 Если (IsAbsolutePath(include.data))
836   Если (!instance.devirtualizePathFunc(fullPath))
837     Вызывает UBA_LOG_DEVIRTUALIZATION_ERROR("Failed to devirtualize include path %s in %s", fullPath.data, codeFile.data)
839 Если (CaseInsensitiveFs)
840   Вызывает fullPath.MakeLower()
842 Объявляет — u32 attributes = 0;
843 Если (!m_fileExistsFunc(fullPath, attributes))
844   Возвращает false
845 Если (IsDirectory(attributes))
846   Возвращает false
849 Объявляет — StringKey key = ToStringKey(fullPath);
850 Если (instance.pch)
852   Вызывает SCOPED_FUTEX_READ(instance.pch->lock, lock)
853   Если (instance.pch->files.find(key) != instance.pch->files.end())
854     Возвращает true
857 Вызывает SCOPED_FUTEX(handledFiles.lookupLock, lock)
858 Если (!handledFiles.lookup.try_emplace(key).second)
859   Возвращает true
862 Возвращает ParseCodeFile(tracker, instance, handledFiles, fullPath, parseDefines, codeFile)
```

<a id="sym-1151370"></a>

## uba::DependencyCrawler::TraverseInclude

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 865 · function

```
bool uba::DependencyCrawler::TraverseInclude(TrackWorkScope & tracker,Instance & instance,const StringView & rootPathWithSlash)
```

AST · строки 865–896

```
867 Объявляет — StringBuffer<> codeFilePath(rootPathWithSlash);
868 Вызывает m_traverseFilesFunc(rootPathWithSlash, [&](const StringView& file, bool isDirectory) { codeFilePath.Resize(rootPathWithSlash.count).Append(file); if (isDirectory) { codeFilePath.Append(PathSeparator); m_workManager.AddWork([this, ref = InstanceRef(instance), codeFile = codeFilePath.ToString()](const WorkContext& context) { TraverseInclude(context.tracker, ref.instance, codeFile); }, 1, TC("CrawlBiDir"), ColorWork, WorkPriority_Low, &m_bottleneck); } else { #if PLATFORM_MAC if (!file.EndsWith(TCV(".h")) && !file.EndsWith(TCV(".modulemap")) && TStrchr(file.data, '.') != 0) return; #endif m_workManager.AddWork([this, ref = InstanceRef(instance), codeFile = codeFilePath.ToString()](const WorkContext& context) { bool stopCrawling = false; if (!ref.instance.createFileFunc(context.tracker, codeFile, {}, stopCrawling)) if (!stopCrawling) m_logger.Warning(TC("Failed to open file %s from builtindir"), codeFile.c_str()); }, 1, TC("CrawlBiFile"), ColorWork, WorkPriority_Low, &m_bottleneck); } })
895 Возвращает true
```

<a id="sym-1151371"></a>

## uba::DependencyCrawler::TraverseInclude::__anone0c75b8d0f02

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 869 · function

```
uba::DependencyCrawler::TraverseInclude::__anone0c75b8d0f02(const StringView& file, bool isDirectory)
```

Лямбда AST · строки 869–894

```
868 Захват лямбды — [&]
870 Вызывает codeFilePath.Resize(rootPathWithSlash.count).Append(file)
871 Если (isDirectory)
873   Вызывает codeFilePath.Append(PathSeparator)
874   Вызывает m_workManager.AddWork([this, ref = InstanceRef(instance), codeFile = codeFilePath.ToString()](const WorkContext& context) { TraverseInclude(context.tracker, ref.instance, codeFile); }, 1, TC("CrawlBiDir"), ColorWork, WorkPriority_Low, &m_bottleneck)
879 Иначе
881   Ветка препроцессора — #if PLATFORM_MAC
882     Если (!file.EndsWith(TCV(".h")) && !file.EndsWith(TCV(".modulemap")) && TStrchr(file.data, '.') != 0)
883       Завершает вызов без значения
886   Вызывает m_workManager.AddWork([this, ref = InstanceRef(instance), codeFile = codeFilePath.ToString()](const WorkContext& context) { bool stopCrawling = false; if (!ref.instance.createFileFunc(context.tracker, codeFile, {}, stopCrawling)) if (!stopCrawling) m_logger.Warning(TC("Failed to open file %s from builtindir"), codeFile.c_str()); }, 1, TC("CrawlBiFile"), ColorWork, WorkPriority_Low, &m_bottleneck)
```

<a id="sym-1151372"></a>

## uba::DependencyCrawler::TraverseInclude::__anone0c75b8d0f02::__anone0c75b8d1002

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 875 · function

```
uba::DependencyCrawler::TraverseInclude::__anone0c75b8d0f02::__anone0c75b8d1002(const WorkContext& context)
```

Лямбда AST · строки 875–877

```
874 Захват лямбды — [this, ref = InstanceRef(instance), codeFile = codeFilePath.ToString()]
876 Вызывает TraverseInclude(context.tracker, ref.instance, codeFile)
```

<a id="sym-1151373"></a>

## uba::DependencyCrawler::TraverseInclude::__anone0c75b8d0f02::__anone0c75b8d1102

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 887 · function

```
uba::DependencyCrawler::TraverseInclude::__anone0c75b8d0f02::__anone0c75b8d1102(const WorkContext& context)
```

Лямбда AST · строки 887–892

```
886 Захват лямбды — [this, ref = InstanceRef(instance), codeFile = codeFilePath.ToString()]
888 Объявляет — bool stopCrawling = false;
889 Если (!ref.instance.createFileFunc(context.tracker, codeFile, {}, stopCrawling))
890   Если (!stopCrawling)
891     Вызывает m_logger.Warning(TC("Failed to open file %s from builtindir"), codeFile.c_str())
```

<a id="sym-1151374"></a>

## uba::DependencyCrawler::TraverseCodeFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 898 · function

```
bool uba::DependencyCrawler::TraverseCodeFiles(const WorkContext & context,Instance & instance,const CodeFiles & codeFiles,u32 ruleIndex)
```

AST · строки 898–974

```
900 Перебор — for (auto& cf : codeFiles)
902   Если (instance.usePch && cf.hasPch)
906     Объявляет — StringBuffer<> fixedFile;
907     Вызывает FixPath(cf.path.c_str(), instance.workDir.data(), instance.workDir.size(), fixedFile)
908     Если (CaseInsensitiveFs)
909       Вызывает fixedFile.MakeLower()
910     Объявляет — StringKey pchKey = ToStringKey(fixedFile);
912     Вызывает SCOPED_FUTEX(m_pchLookupLock, lock)
913     Объявляет — Pch& pch = m_pchLookup[pchKey];
914     Вызывает lock.Leave()
916     Вызывает SCOPED_FUTEX(pch.lock, lock2)
917     Если (!pch.handled)
919       Вызывает fixedFile.Append(TCV(".dep.json"))
920       Объявляет — bool stopCrawling = false;
921       Вызывает instance.createFileFunc(context.tracker, fixedFile, [&](const void* data, u64 dataSize) { return ParsePch(pch, instance, data, dataSize); }, stopCrawling)
925       Если (stopCrawling)
926         Возвращает true
927       Записывает в pch.handled значение true
929     Записывает в instance.pch значение &pch
931   Иначе
931     Если (instance.type == DependencyCrawlerType_MsvcLinker)
934       Вызывает m_workManager.AddWork([this, ref = InstanceRef(instance), codeFile = cf.path](const WorkContext& context) { bool stopCrawling = false; ref.instance.createFileFunc(context.tracker, codeFile, {}, stopCrawling); }, 1, TC("CrawlForDecomp"), ColorWork, WorkPriority_Low, &m_bottleneck)
940     Иначе
942       Объявляет — bool parseDefines = instance.platform.empty();
943       Объявляет — HandledFiles handledFiles;
944       Вызывает ParseCodeFile(context.tracker, instance, parseDefines ? handledFiles : m_handledFiles, cf.path, parseDefines, instance.rsp)
945       Если (instance.platform.empty())
947         Если (!instance.overriddenPlatformName.empty())
948           Записывает в instance.platform значение instance.overriddenPlatformName
949         Иначе
950           Записывает в instance.platform значение instance.compiledPlatform
955 Если (!instance.builtinIncludesDir.empty())
957   Вызывает SCOPED_FUTEX(m_builtIncludesHandledLock, lock)
958   Объявляет — bool shouldHandle = m_builtIncludesHandled.insert(ruleIndex).second;
959   Вызывает lock.Leave()
960   Если (shouldHandle)
962     Объявляет — StringBuffer<> fixedPath;
963     Вызывает FixPath(instance.builtinIncludesDir.c_str(), instance.workDir.data(), instance.workDir.size(), fixedPath)
964     Если (!instance.devirtualizePathFunc(fixedPath))
965       Вызывает UBA_LOG_DEVIRTUALIZATION_ERROR("Failed to devirtualize path %s found in builtin includes", fixedPath.data)
966     Если (CaseInsensitiveFs)
967       Вызывает fixedPath.MakeLower()
968     Вызывает fixedPath.Append(PathSeparator)
970     Вызывает TraverseInclude(context.tracker, instance, fixedPath)
973 Возвращает true
```

<a id="sym-1151375"></a>

## uba::DependencyCrawler::TraverseCodeFiles::__anone0c75b8d1202

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 922 · function

```
uba::DependencyCrawler::TraverseCodeFiles::__anone0c75b8d1202(const void* data, u64 dataSize)
```

Лямбда AST · строки 922–924

```
921 Захват лямбды — [&]
923 Возвращает ParsePch(pch, instance, data, dataSize)
```

<a id="sym-1151376"></a>

## uba::DependencyCrawler::TraverseCodeFiles::__anone0c75b8d1302

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDependencyCrawler.h, строка 935 · function

```
uba::DependencyCrawler::TraverseCodeFiles::__anone0c75b8d1302(const WorkContext& context)
```

Лямбда AST · строки 935–938

```
934 Захват лямбды — [this, ref = InstanceRef(instance), codeFile = cf.path]
936 Объявляет — bool stopCrawling = false;
937 Вызывает ref.instance.createFileFunc(context.tracker, codeFile, {}, stopCrawling)
```

<a id="sym-1151377"></a>

## NtQueryDirectoryFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryIterator.h, строка 41 · prototype

```
NTSTATUS NtQueryDirectoryFile(HANDLE FileHandle,HANDLE Event,PIO_APC_ROUTINE ApcRoutine,PVOID ApcContext,PIO_STATUS_BLOCK IoStatusBlock,PVOID FileInformation,ULONG Length,FILE_INFORMATION_CLASS FileInformationClass,BOOLEAN ReturnSingleEntry,PUNICODE_STRING FileName,BOOLEAN RestartScan)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151378"></a>

## uba::TraverseDir

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryIterator.h, строка 45 · function

```
bool uba::TraverseDir(Logger & logger,StringView dirPath,const IteratorFunc & iteratorFunc,bool errorOnNotFound=false,const DirectoryInfoFunc & infoFunc={})
```

AST · строки 45–168

```
47 Объявляет — StringBuffer<> str;
48 Вызывает str.Append(TCV("\\??\\"))
50 Если (IsUncPath(dirPath))
52   Если (!dirPath.Skip(2).Contains('\\'))
53     Возвращает false
54   Вызывает str.Append(TCV("UNC")).Append(dirPath.Skip(1))
56 Иначе
58   Вызывает str.Append(dirPath)
59   Если (dirPath[1] == ':' && dirPath[2] == 0)
60     Вызывает str.Append('\\')
63 Объявляет — UNICODE_STRING uniName;
64 Вызывает RtlInitUnicodeString(&uniName, str.data)
66 Объявляет — Timer timer(0, 1);
67 Объявляет — auto mg = MakeGuard([&]() { KernelStats::GetCurrent().traverseDir += timer; });
69 Объявляет — HANDLE handle;
71 Объявляет — OBJECT_ATTRIBUTES ObjectAttributes;
72 Объявляет — IO_STATUS_BLOCK IoStatusBlock;
73 Вызывает memset(&IoStatusBlock, 0, sizeof(IoStatusBlock))
74 Вызывает InitializeObjectAttributes(&ObjectAttributes, &uniName, OBJ_CASE_INSENSITIVE, NULL, NULL)
75 Объявляет — ULONG ShareAccess = FILE_SHARE_READ | FILE_SHARE_WRITE | FILE_SHARE_DELETE;
77 Объявляет — u64 startTime = GetTime();
78 Объявляет — NTSTATUS res = NtCreateFile(&handle, FILE_READ_ATTRIBUTES | FILE_LIST_DIRECTORY | FILE_ATTRIBUTE_UNPINNED, &ObjectAttributes, &IoStatusBlock, 0, FILE_ATTRIBUTE_NORMAL, ShareAccess, FILE_OPEN, FILE_DIRECTORY_FILE | FILE_SYNCHRONOUS_IO_ALERT, NULL, 0);
79 Обновляет timer.time операцией += с GetTime() - startTime
81 Если (res != STATUS_SUCCESS)
83   Если (res == STATUS_OBJECT_NAME_NOT_FOUND || res == STATUS_OBJECT_PATH_NOT_FOUND)
84     Возвращает !errorOnNotFound
85   Если (res == STATUS_NOT_A_DIRECTORY || res == STATUS_ACCESS_DENIED || res == STATUS_NO_MEDIA_IN_DEVICE || res == STATUS_FVE_LOCKED_VOLUME)
86     Возвращает false
87   Ветка препроцессора — #if UBA_DEBUG
88     Возвращает logger.Error(L"NtCreateFile for TraverseDir on %s failed with code 0x%x", str.data, (DWORD)res)
89     Ветка препроцессора — #else
90       Возвращает false
93 Объявляет — auto hg = MakeGuard([&]() { NtClose(handle); });
95 Объявляет — bool exists = IoStatusBlock.Information == 1;
96 Если (!exists)
97   Возвращает !errorOnNotFound
99 Объявляет — BY_HANDLE_FILE_INFORMATION dirInfo;
100 Если (!GetFileInformationByHandle(handle, &dirInfo))
102   Вызывает logger.Warning(L"GetFileInformationByHandle returned error %s", LastErrorToText().data)
103   Возвращает false
106 Объявляет — u32 volumeSerial = dirInfo.dwVolumeSerialNumber;
108 Если (infoFunc)
110   Объявляет — DirectoryInfo di;
111   Записывает в di.attributes значение dirInfo.dwFileAttributes
112   Записывает в di.volumeSerial значение volumeSerial
113   Записывает в di.id значение ToLargeInteger(dirInfo.nFileIndexHigh, dirInfo.nFileIndexLow).QuadPart
114   Вызывает UBA_ASSERT(di.id)
115   Вызывает infoFunc(di)
118 Объявляет — u8 buff[64*1024];
119 Цикл с условием — while (true)
121   Записывает в startTime значение GetTime()
122   Записывает в res значение NtQueryDirectoryFile(handle, 0, NULL, NULL, &IoStatusBlock, buff, sizeof(buff) - 2, FileIdBothDirectoryInformation, FALSE, NULL, FALSE)
123   Обновляет timer.time операцией += с GetTime() - startTime
125   Если (res != STATUS_SUCCESS)
127     Если (res != STATUS_NO_MORE_FILES)
128       Вызывает logger.Error(L"NtQueryDirectoryFile for %s returned error 0x%x", str.data, res)
129     Выходит из ближайшего цикла или switch — break;
132   Объявляет — u8* it = buff;
133   Цикл с условием — while (true)
135     Объявляет — auto& FileInformation = *(FILE_ID_BOTH_DIR_INFORMATION*)it;
137     Объявляет — auto fileName = FileInformation.FileName;
138     Объявляет — u64 fileNameCharCount = FileInformation.FileNameLength/sizeof(tchar);
139     Объявляет — wchar_t& fileNameEnd = fileName[fileNameCharCount];
140     Объявляет — wchar_t old = fileNameEnd;
141     Записывает в fileNameEnd значение 0
142     Если (fileNameCharCount == 1 && fileName[0] == '.' || (fileNameCharCount == 2 && fileName[0] == '.' && fileName[1] == '.'))
144       Если (!FileInformation.NextEntryOffset)
145         Выходит из ближайшего цикла или switch — break;
146       Записывает в fileNameEnd значение old
147       Обновляет it операцией += с FileInformation.NextEntryOffset
148       Переходит к следующей итерации — continue;
151     Объявляет — DirectoryEntry entry;
152     Записывает в entry.name значение fileName
153     Записывает в entry.nameLen значение u32(fileNameCharCount)
154     Записывает в entry.lastWritten значение FileInformation.LastWriteTime.QuadPart
155     Записывает в entry.attributes значение FileInformation.FileAttributes
156     Записывает в entry.volumeSerial значение volumeSerial
157     Записывает в entry.id значение FileInformation.FileId.QuadPart
158     Записывает в entry.size значение FileInformation.EndOfFile.QuadPart
159     Вызывает iteratorFunc(entry)
161     Если (!FileInformation.NextEntryOffset)
162       Выходит из ближайшего цикла или switch — break;
163     Записывает в fileNameEnd значение old
164     Обновляет it операцией += с FileInformation.NextEntryOffset
167 Возвращает true
```

<a id="sym-1151379"></a>

## uba::TraverseDir::__anon36a2595d0102

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryIterator.h, строка 67 · function

```
uba::TraverseDir::__anon36a2595d0102()
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [&]
67 Обновляет KernelStats::GetCurrent().traverseDir операцией += с timer
```

<a id="sym-1151380"></a>

## uba::TraverseDir::__anon36a2595d0202

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryIterator.h, строка 93 · function

```
uba::TraverseDir::__anon36a2595d0202()
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — [&]
93 Вызывает NtClose(handle)
```

<a id="sym-1151381"></a>

## uba::TraverseDir

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryIterator.h, строка 177 · function

```
bool uba::TraverseDir(Logger & logger,StringView dirPath,const IteratorFunc & iteratorFunc,bool errorOnNotFound=false,const DirectoryInfoFunc & infoFunc={})
```

AST с фрагментами · строки 177–283

```
179 Объявляет — char dirPath2[1024];
180 Объявляет — u32 dirPathLen = dirPath.count;
182 Вызывает memcpy(dirPath2, dirPath.data, dirPathLen)
183 Записывает в dirPath2[dirPathLen] значение 0
185 Объявляет — DIR* dir = opendir(dirPath2);
186 Если (!dir)
188   Если (errno == ENOENT || errno == ENOTDIR)
189     Возвращает !errorOnNotFound
190   Вызывает UBA_ASSERTF(false, "TraverseDir error handling not implemented %s (%s)", dirPath2, strerror(errno))
191   Возвращает false
194 Объявляет — auto dg = MakeGuard([&]() { closedir(dir); });
196 Если (infoFunc)
198   Объявляет — int fd = dirfd(dir);
199   Если (fd == -1)
201     Вызывает UBA_ASSERTF(false, "TraverseDir:dirfd error handling not implemented")
202     Возвращает false
204   Объявляет — struct stat dirAttr;
205   Объявляет — int res = fstat(fd, &dirAttr);
206   Если (res == -1)
208     Вызывает UBA_ASSERTF(false, "TraverseDir:fstat error handling not implemented")
209     Возвращает false
211   Объявляет — DirectoryInfo di;
212   Записывает в di.attributes значение dirAttr.st_mode
213   Записывает в di.volumeSerial значение dirAttr.st_dev
214   Записывает в di.id значение dirAttr.st_ino
216   Вызывает infoFunc(di)
220 Если (dirPath2[dirPathLen - 1] != '/')
221   Записывает в dirPath2[dirPathLen++] значение '/'
223 Цикл с условием — while (true)
225   Записывает в errno значение 0
226   Объявляет — struct dirent* pDirent = readdir(dir);
227   Если (!pDirent)
229     Если (errno == 0)
230       Выходит из ближайшего цикла или switch — break;
233     Выходит из ближайшего цикла или switch — break;
236   Объявляет — char* fileName = pDirent->d_name;
237   Если (fileName[0] == '.' && (fileName[1] == 0 || (fileName[1] == '.' && fileName[2] == 0)))
238     Переходит к следующей итерации — continue;
240   Вызывает strcpy(dirPath2 + dirPathLen, fileName)
242   Объявляет — struct stat attr;
243   Объявляет — bool skipEntry = false;
245   Цикл с условием — while (true)
247     Ветка препроцессора — #if !UBA_SUPPORT_SYMLINKS
248       Объявляет — int res = stat(dirPath2, &attr);
249       Если (res == 0)
250         Выходит из ближайшего цикла или switch — break;
251       Если (errno == ENOENT)
251         Операция — 
254     Если (lstat(dirPath2, &attr) == 0)
255       Выходит из ближайшего цикла или switch — break;
257     Если (errno == EAGAIN)
258       Переходит к следующей итерации — continue;
260     Записывает в skipEntry значение true
264     Вызывает UBA_ASSERTF(errno == ENODEV || errno == EACCES || errno == EPERM || errno == ENOENT, "TraverseDir:lstat error handling not added for file %s (error %s)", dirPath2, strerror(errno))
265     Выходит из ближайшего цикла или switch — break;
268   Если (skipEntry)
269     Переходит к следующей итерации — continue;
271   Объявляет — DirectoryEntry entry;
272   Записывает в entry.name значение fileName
273   Записывает в entry.nameLen значение strlen(fileName)
274   Записывает в entry.lastWritten значение FromTimeSpec(attr.st_mtimespec)
275   Записывает в entry.attributes значение attr.st_mode
276   Записывает в entry.volumeSerial значение attr.st_dev
277   Записывает в entry.id значение attr.st_ino
278   Записывает в entry.size значение attr.st_size
279   Вызывает iteratorFunc(entry)
282 Возвращает true
```

<a id="sym-1151382"></a>

## uba::TraverseDir::__anon36a2595d0302

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryIterator.h, строка 194 · function

```
uba::TraverseDir::__anon36a2595d0302()
```

Лямбда AST · строки 194–194

```
194 Захват лямбды — [&]
194 Вызывает closedir(dir)
```

<a id="sym-1151383"></a>

## uba::OverlayEditScope::OverlayEditScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 32 · prototype

```
uba::OverlayEditScope::OverlayEditScope(DirectoryTableOverlay & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151384"></a>

## uba::OverlayEditScope::~OverlayEditScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 33 · prototype

```
uba::OverlayEditScope::~OverlayEditScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151385"></a>

## uba::DirectoryTableHolder::DirectoryTableHolder

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 43 · prototype

```
uba::DirectoryTableHolder::DirectoryTableHolder(LogWriter & logWriter,const tchar * logPrefix=TC (""),bool runningRemote=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151386"></a>

## uba::DirectoryTableHolder::~DirectoryTableHolder

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 44 · prototype

```
uba::DirectoryTableHolder::~DirectoryTableHolder()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151387"></a>

## uba::DirectoryTableHolder::SetTreatTempDirAsEmpty

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 45 · prototype

```
void uba::DirectoryTableHolder::SetTreatTempDirAsEmpty()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151388"></a>

## uba::DirectoryTableHolder::RefreshDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 47 · prototype

```
bool uba::DirectoryTableHolder::RefreshDirectory(const tchar * dirPath,bool forceRegister=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151389"></a>

## uba::DirectoryTableHolder::RegisterNewFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 48 · prototype

```
bool uba::DirectoryTableHolder::RegisterNewFile(const tchar * filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151390"></a>

## uba::DirectoryTableHolder::RegisterDeleteFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 49 · prototype

```
void uba::DirectoryTableHolder::RegisterDeleteFile(const tchar * filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151391"></a>

## uba::DirectoryTableHolder::RegisterNewDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 50 · prototype

```
bool uba::DirectoryTableHolder::RegisterNewDirectory(const tchar * directoryPath,bool ensureAncestors=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151392"></a>

## uba::DirectoryTableHolder::EnsurePath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 51 · prototype

```
bool uba::DirectoryTableHolder::EnsurePath(StringView path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151393"></a>

## uba::DirectoryTableHolder::GetDirectoryTableMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 53 · prototype

```
const u8 * uba::DirectoryTableHolder::GetDirectoryTableMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151394"></a>

## uba::DirectoryTableHolder::GetDirectoryTableSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 54 · prototype

```
DirTableSize uba::DirectoryTableHolder::GetDirectoryTableSize(DirectoryTableOverlay * overlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151395"></a>

## uba::DirectoryTableHolder::CreateOverlay

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 56 · prototype

```
void uba::DirectoryTableHolder::CreateOverlay(DirectoryTableOverlay & overlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151396"></a>

## uba::DirectoryTableHolder::ResetOverlay

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 57 · prototype

```
void uba::DirectoryTableHolder::ResetOverlay(DirectoryTableOverlay & overlay,void * data,u64 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151397"></a>

## uba::DirectoryTableHolder::EnsureOverlayMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 58 · prototype

```
bool uba::DirectoryTableHolder::EnsureOverlayMemory(DirectoryTableOverlay & overlay,u64 neededSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151398"></a>

## uba::DirectoryTableHolder::DestroyOverlay

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 59 · prototype

```
void uba::DirectoryTableHolder::DestroyOverlay(DirectoryTableOverlay & overlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151399"></a>

## uba::DirectoryTableHolder::PrintOverlay

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 61 · prototype

```
void uba::DirectoryTableHolder::PrintOverlay(DirectoryTableOverlay & overlay)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151400"></a>

## uba::DirectoryTableHolder::PrintOverlay

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 62 · prototype

```
void uba::DirectoryTableHolder::PrintOverlay(DirectoryTableOverlay & overlay,DirectoryTableOverlay::Dir & dir,StringBufferBase & path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151401"></a>

## uba::DirectoryTableHolder::RegisterOverlayCreateOrWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 64 · prototype

```
bool uba::DirectoryTableHolder::RegisterOverlayCreateOrWrite(OverlayEditScope & scope,StringKey filePathKey,StringView filePath,u64 fileSize,u64 lastWriteTime,u32 attributes,StringView symlinkContent={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1151402"></a>

## uba::DirectoryTableHolder::RegisterOverlayDelete

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 65 · prototype

```
bool uba::DirectoryTableHolder::RegisterOverlayDelete(OverlayEditScope & scope,StringKey filePathKey,StringView filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151403"></a>

## uba::DirectoryTableHolder::RegisterNonRootedDir

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 66 · prototype

```
bool uba::DirectoryTableHolder::RegisterNonRootedDir(OverlayEditScope & scope,StringView dirPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151404"></a>

## uba::DirectoryTableHolder::PopulateOverlayFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 69 · prototype

```
bool uba::DirectoryTableHolder::PopulateOverlayFile(DirectoryTableOverlay & overlay,StringView filePath,const GetOverlayFileInformation & getFileInformation={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1151405"></a>

## uba::DirectoryTableHolder::AddOverlayFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 71 · prototype

```
bool uba::DirectoryTableHolder::AddOverlayFile(DirTableOffset & outOffset,OverlayEditScope & scope,StringView filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151406"></a>

## uba::DirectoryTableHolder::WriteOverlayEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 72 · prototype

```
bool uba::DirectoryTableHolder::WriteOverlayEntry(OverlayEditScope & scope,StringView filePath,const FileInformation & fileInfo,StringView symlinkContent={},DirTableOffset * outOffset=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151407"></a>

## uba::DirectoryTableHolder::WriteOverlayEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 73 · prototype

```
bool uba::DirectoryTableHolder::WriteOverlayEntry(OverlayEditScope & scope,StringKey dirKey,StringView filePath,StringView fileName,const FileInformation & fileInfo,bool populateMainTableParentDir,StringView symlinkContent={},DirTableOffset * outOffset=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151408"></a>

## uba::DirectoryTableHolder::WriteOverlayEntry

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 74 · prototype

```
bool uba::DirectoryTableHolder::WriteOverlayEntry(OverlayEditScope & scope,StringKey dirKey,DirectoryTableOverlay::Dir & dir,StringView fileName,const FileInformation & fileInfo,u32 & outFileOffset,StringView symlinkContent={})
```

Реализация для этой записи пока не установлена.

<a id="sym-1151409"></a>

## uba::DirectoryTableHolder::WriteOverlayDirInLookup

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 75 · prototype

```
bool uba::DirectoryTableHolder::WriteOverlayDirInLookup(OverlayEditScope & scope,StringView tempDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151410"></a>

## uba::DirectoryTableHolder::WriteOverlayDirectoryEntriesRecursive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 76 · prototype

```
bool uba::DirectoryTableHolder::WriteOverlayDirectoryEntriesRecursive(OverlayEditScope & scope,StringKey filePathKey,StringView filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151411"></a>

## uba::DirectoryTableHolder::RegisterCreateFileForWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 78 · prototype

```
bool uba::DirectoryTableHolder::RegisterCreateFileForWrite(StringKey filePathKey,StringView filePath,u64 fileSize,u64 lastWriteTime,u32 attributes,bool registerRealFile,bool invalidateStorage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151412"></a>

## uba::DirectoryTableHolder::RegisterDeleteFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 79 · prototype

```
bool uba::DirectoryTableHolder::RegisterDeleteFile(StringKey filePathKey,StringView filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151413"></a>

## uba::DirectoryTableHolder::WriteDirectoryEntries

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 81 · prototype

```
u32 uba::DirectoryTableHolder::WriteDirectoryEntries(StringKey dirKey,StringView dirPath,DirTableOffset * outTableOffset=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151414"></a>

## uba::DirectoryTableHolder::WriteDirectoryEntriesRecursive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 82 · prototype

```
void uba::DirectoryTableHolder::WriteDirectoryEntriesRecursive(DirTableOffset & outTableOffset,StringKey dirKey,StringView dirPath,StringKey tableOffsetIsFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151415"></a>

## uba::DirectoryTableHolder::WriteDirectoryEntriesInternal

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 83 · prototype

```
bool uba::DirectoryTableHolder::WriteDirectoryEntriesInternal(DirTableOffset & outTableOffset,DirectoryTable::Directory & dir,const StringKey & dirKey,StringView dirPath,bool isRefresh)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151416"></a>

## uba::DirectoryTableHolder::EnsureDirectoryTableMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 85 · prototype

```
void uba::DirectoryTableHolder::EnsureDirectoryTableMemory(u64 neededSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151417"></a>

## uba::DirectoryTableHolder::IsInTemp

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 87 · prototype

```
bool uba::DirectoryTableHolder::IsInTemp(StringView path)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151418"></a>

## uba::DirectoryTableHolder::FileEntryAdded

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 88 · prototype

```
void uba::DirectoryTableHolder::FileEntryAdded(StringKey filePathKey,u64 lastWritten,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151419"></a>

## uba::DirectoryTableHolder::ShouldWriteToDisk

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 89 · prototype

```
bool uba::DirectoryTableHolder::ShouldWriteToDisk(StringView filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151420"></a>

## uba::DirectoryTableHolder::InvalidateCachedFileInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 90 · prototype

```
void uba::DirectoryTableHolder::InvalidateCachedFileInfo(const StringKey & filePathKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151421"></a>

## uba::DirectoryTableHolder::WriteDirectoryTableToFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 92 · prototype

```
bool uba::DirectoryTableHolder::WriteDirectoryTableToFile(StringView filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151422"></a>

## uba::DirectoryTableHolder::CreateDebugLogger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 95 · prototype

```
void uba::DirectoryTableHolder::CreateDebugLogger(const tchar * outputFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151423"></a>

## uba::GetDirKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 118 · prototype

```
bool uba::GetDirKey(StringKey & outDirKey,StringBufferBase & outDirPath,const tchar * & outLastSlash,StringView filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151424"></a>

## uba::GetKeyAndFixedName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 119 · prototype

```
StringKey uba::GetKeyAndFixedName(StringBuffer<> & outFixedFilePath,const tchar * filePath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151425"></a>

## uba::CreateDirectoryTableSnapshot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaDirectoryTableHolder.h, строка 128 · prototype

```
bool uba::CreateDirectoryTableSnapshot(DirTableSnapshot & out,u64 mappingSize,const u8 * prevSnapshot,u64 prevSnapshotSize,const u8 * mainMem,u32 mainSize,const u8 * overlayMem,u32 overlaySize,const tchar * hint,Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151426"></a>

## uba::CreateMutexW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 11 · prototype

```
MutexHandle uba::CreateMutexW(bool bInitialOwner,const tchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151427"></a>

## uba::ReleaseMutex

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 12 · prototype

```
void uba::ReleaseMutex(MutexHandle mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151428"></a>

## uba::CloseMutex

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 13 · prototype

```
void uba::CloseMutex(MutexHandle mutex)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151429"></a>

## uba::GetCurrentProcessHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 17 · prototype

```
ProcHandle uba::GetCurrentProcessHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151430"></a>

## uba::GetEnvironmentVariableW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 19 · prototype

```
u32 uba::GetEnvironmentVariableW(const tchar * name,tchar * buffer,u32 nSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151431"></a>

## uba::SetEnvironmentVariableW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 20 · prototype

```
bool uba::SetEnvironmentVariableW(const tchar * name,const tchar * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151432"></a>

## uba::ExpandEnvironmentStringsW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 21 · prototype

```
u32 uba::ExpandEnvironmentStringsW(const tchar * lpSrc,tchar * lpDst,u32 nSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151433"></a>

## uba::GetLogicalProcessorCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 22 · prototype

```
u32 uba::GetLogicalProcessorCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151434"></a>

## uba::GetProcessorGroupCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 23 · prototype

```
u32 uba::GetProcessorGroupCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151435"></a>

## uba::ElevateCurrentThreadPriority

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 25 · prototype

```
void uba::ElevateCurrentThreadPriority()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151436"></a>

## uba::PrefetchVirtualMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 26 · prototype

```
void uba::PrefetchVirtualMemory(const void * mem,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151437"></a>

## uba::GetMachineId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 28 · prototype

```
void uba::GetMachineId(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151438"></a>

## uba::GetMemoryInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 29 · prototype

```
bool uba::GetMemoryInfo(Logger & logger,u64 & outAvailable,u64 & outTotal,u64 * outMaxPageFileSize=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151439"></a>

## uba::GetSystemInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 30 · prototype

```
void uba::GetSystemInfo(Logger & logger,StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151440"></a>

## uba::GetCpuTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 31 · prototype

```
bool uba::GetCpuTime(u64 & outTotalTime,u64 & outIdleTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151441"></a>

## uba::SetMemoryWorkingSet

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 33 · prototype

```
void uba::SetMemoryWorkingSet(Logger & logger,u64 minWorkingSet)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151442"></a>

## uba::LockMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 34 · prototype

```
void uba::LockMemory(Logger & logger,void * dest,u64 size,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151443"></a>

## uba::SetupOrphanReaper

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 37 · prototype

```
void uba::SetupOrphanReaper()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151444"></a>

## uba::CancelProcessTree

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 38 · prototype

```
void uba::CancelProcessTree(int leaderPid)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151445"></a>

## uba::GetOrphanReaperCgroup

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 40 · prototype

```
const char * uba::GetOrphanReaperCgroup()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151446"></a>

## uba::GetUbaWineModulePath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 45 · prototype

```
StringView uba::GetUbaWineModulePath()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151447"></a>

## uba::GetUbaWineModule

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaEnvironment.h, строка 46 · prototype

```
void * uba::GetUbaWineModule()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151448"></a>

## uba::GetFileBasicInformationByHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 59 · prototype

```
bool uba::GetFileBasicInformationByHandle(FileBasicInformation & out,Logger & logger,const tchar * fileName,FileHandle hFile,bool errorOnFail=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151449"></a>

## uba::GetFileBasicInformation

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 60 · prototype

```
bool uba::GetFileBasicInformation(FileBasicInformation & out,Logger & logger,const tchar * fileName,bool errorOnFail=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151450"></a>

## uba::GetFileInformationByHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 72 · prototype

```
bool uba::GetFileInformationByHandle(FileInformation & out,Logger & logger,const tchar * fileName,FileHandle hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151451"></a>

## uba::GetFileInformation

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 73 · prototype

```
bool uba::GetFileInformation(FileInformation & out,Logger & logger,StringView fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151452"></a>

## uba::ReadFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 77 · prototype

```
bool uba::ReadFile(Logger & logger,const tchar * fileName,FileHandle fileHandle,void * b,u64 bufferLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151453"></a>

## uba::WriteFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 78 · prototype

```
bool uba::WriteFile(Logger & logger,const tchar * fileName,FileHandle fileHandle,const void * b,u64 bufferLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151454"></a>

## uba::OpenFileSequentialRead

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 79 · prototype

```
bool uba::OpenFileSequentialRead(Logger & logger,const tchar * fileName,FileHandle & outHandle,bool fileNotFoundIsError=true,bool overlapped=false,bool showErrors=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151455"></a>

## uba::FileExists

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 80 · prototype

```
bool uba::FileExists(Logger & logger,const tchar * fileName,u64 * outSize=nullptr,u32 * outAttributes=nullptr,u64 * lastWriteTime=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151456"></a>

## uba::SetFilePointer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 81 · prototype

```
bool uba::SetFilePointer(Logger & logger,const tchar * fileName,FileHandle handle,u64 position)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151457"></a>

## uba::SetEndOfFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 82 · prototype

```
bool uba::SetEndOfFile(Logger & logger,const tchar * fileName,FileHandle handle,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151458"></a>

## uba::MakeSparse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 83 · prototype

```
bool uba::MakeSparse(Logger & logger,const tchar * fileName,FileHandle h,u64 size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151459"></a>

## uba::GetDirectoryOfCurrentModule

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 84 · prototype

```
bool uba::GetDirectoryOfCurrentModule(Logger & logger,StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151460"></a>

## uba::DeleteAllFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 85 · prototype

```
bool uba::DeleteAllFiles(Logger & logger,const tchar * dir,bool deleteDir=true,u32 * count=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151461"></a>

## uba::SearchPathForFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 86 · prototype

```
bool uba::SearchPathForFile(Logger & logger,StringBufferBase & out,StringView file,StringView workingDir,StringView applicationDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151462"></a>

## uba::CreateFileW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 90 · prototype

```
FileHandle uba::CreateFileW(const tchar * fileName,u32 desiredAccess,u32 shareMode,u32 createDisp,u32 flagsAndAttributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151463"></a>

## uba::CloseFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 91 · prototype

```
bool uba::CloseFile(const tchar * fileName,FileHandle h)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151464"></a>

## uba::CreateDirectoryW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 92 · prototype

```
bool uba::CreateDirectoryW(const tchar * pathName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151465"></a>

## uba::RemoveDirectoryW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 93 · prototype

```
bool uba::RemoveDirectoryW(const tchar * pathName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151466"></a>

## uba::DeleteFileW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 94 · prototype

```
bool uba::DeleteFileW(const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151467"></a>

## uba::CopyFileW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 95 · prototype

```
bool uba::CopyFileW(const tchar * existingFileName,const tchar * newFileName,bool bFailIfExists,u8 * scratch=nullptr,u64 scratchSize=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151468"></a>

## uba::GetLongPathNameW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 96 · prototype

```
u32 uba::GetLongPathNameW(const tchar * lpszShortPath,tchar * lpszLongPath,u32 cchBuffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151469"></a>

## uba::GetFileLastWriteTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 97 · prototype

```
bool uba::GetFileLastWriteTime(u64 & outTime,FileHandle hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151470"></a>

## uba::SetFileLastWriteTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 98 · prototype

```
bool uba::SetFileLastWriteTime(FileHandle fileHandle,u64 writeTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151471"></a>

## uba::MoveFileExW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 99 · prototype

```
bool uba::MoveFileExW(const tchar * existingFileName,const tchar * newFileName,u32 dwFlags)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151472"></a>

## uba::GetFileSizeEx

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 100 · prototype

```
bool uba::GetFileSizeEx(u64 & outFileSize,FileHandle hFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151473"></a>

## uba::GetFileAttributesW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 102 · prototype

```
u32 uba::GetFileAttributesW(const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151474"></a>

## uba::IsReadOnly

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 103 · prototype

```
bool uba::IsReadOnly(u32 attributes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151475"></a>

## uba::DefaultAttributes

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 104 · prototype

```
u32 uba::DefaultAttributes(bool execute=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151476"></a>

## uba::DefaultDirAttributes

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 105 · prototype

```
u32 uba::DefaultDirAttributes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151477"></a>

## uba::CreateHardLinkW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 106 · prototype

```
bool uba::CreateHardLinkW(const tchar * newFileName,const tchar * existingFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151478"></a>

## uba::GetFullPathNameW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 107 · prototype

```
u32 uba::GetFullPathNameW(const tchar * fileName,u32 nBufferLength,tchar * lpBuffer,tchar ** lpFilePart)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151479"></a>

## uba::SearchPathW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 108 · prototype

```
bool uba::SearchPathW(const tchar * a,const tchar * b,const tchar * c,u32 d,tchar * e,tchar ** f)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151480"></a>

## uba::GetSystemTimeAsFileTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 109 · prototype

```
u64 uba::GetSystemTimeAsFileTime()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151481"></a>

## uba::GetFileTimeAsSeconds

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 110 · prototype

```
u64 uba::GetFileTimeAsSeconds(u64 fileTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151482"></a>

## uba::GetFileTimeAsTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 111 · prototype

```
u64 uba::GetFileTimeAsTime(u64 fileTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151483"></a>

## uba::GetSecondsAsFileTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 112 · prototype

```
u64 uba::GetSecondsAsFileTime(u64 seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151484"></a>

## uba::GetCurrentDirectoryW

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 113 · prototype

```
bool uba::GetCurrentDirectoryW(StringBufferBase & out)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151485"></a>

## uba::GetAlternativeUbaPath

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 114 · prototype

```
bool uba::GetAlternativeUbaPath(Logger & logger,StringBufferBase & out,StringView firstPath,bool isWindowsArm)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151486"></a>

## uba::ReportSystemError

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 116 · prototype

```
void uba::ReportSystemError(u32 error)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151487"></a>

## uba::SetSystemErrorCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 117 · prototype

```
void uba::SetSystemErrorCallback(const Function<void (u32)> & callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151488"></a>

## uba::SearchPathCache::SearchPathForFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 124 · prototype

```
bool uba::SearchPathCache::SearchPathForFile(Logger & logger,StringBufferBase & out,StringView file,StringView workingDir,StringView applicationDir)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151489"></a>

## uba::DirectoryCache::CreateDirectory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 136 · prototype

```
bool uba::DirectoryCache::CreateDirectory(Logger & logger,const tchar * dir,bool * outAlreadyExists=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151490"></a>

## uba::DirectoryCache::Clear

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 137 · prototype

```
void uba::DirectoryCache::Clear()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151491"></a>

## uba::ReadLines

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 148 · function

```
bool uba::ReadLines(Logger & logger,const tchar * file,const LineFunc & lineFunc)
```

AST · строки 148–190

```
150 Объявляет — FileHandle handle;
151 Если (!OpenFileSequentialRead(logger, file, handle))
152   Возвращает logger.Error(TC("Failed to open file %s"), file)
153 Объявляет — auto fg = MakeGuard([&]() { CloseFile(file, handle); });
154 Объявляет — u64 fileSize = 0;
155 Если (!GetFileSizeEx(fileSize, handle))
156   Возвращает logger.Error(TC("Failed to get size of file %s"), file)
157 Объявляет — char buffer[512];
158 Объявляет — u64 left = fileSize;
159 Объявляет — std::string line;
160 Цикл с условием — while (left)
162   Объявляет — u64 toRead = Min(left, u64(sizeof(buffer)));
163   Обновляет left операцией -= с toRead
164   Если (!ReadFile(logger, file, handle, buffer, toRead))
165     Возвращает false
167   Объявляет — u64 start = 0;
168   Цикл — for (u64 i=0;i!=toRead;++i)
170     Если (buffer[i] != '\n')
171       Переходит к следующей итерации — continue;
172     Объявляет — u64 end = i;
173     Если (i > 0 && buffer[i-1] == '\r')
174       Операция — --end
175     Вызывает line.append(buffer + start, end - start)
176     Если (!line.empty())
177       Если (!lineFunc(TString(line.begin(), line.end())))
178         Возвращает false
179     Вызывает line.clear()
180     Записывает в start значение i + 1
182   Если (toRead && buffer[toRead - 1] == '\r')
183     Операция — --toRead
184   Вызывает line.append(buffer + start, toRead - start)
186 Если (!line.empty())
187   Если (!lineFunc(TString(line.begin(), line.end())))
188     Возвращает false
189 Возвращает true
```

<a id="sym-1151492"></a>

## uba::ReadLines::__anon3610ba5e0102

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 153 · function

```
uba::ReadLines::__anon3610ba5e0102()
```

Лямбда AST · строки 153–153

```
153 Захват лямбды — [&]
153 Вызывает CloseFile(file, handle)
```

<a id="sym-1151493"></a>

## uba::VolumeCache::~VolumeCache

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 196 · prototype

```
uba::VolumeCache::~VolumeCache()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151494"></a>

## uba::VolumeCache::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 197 · prototype

```
bool uba::VolumeCache::Init(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151495"></a>

## uba::VolumeCache::GetSerialIndex

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 198 · prototype

```
u32 uba::VolumeCache::GetSerialIndex(u32 volumeSerial)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151496"></a>

## uba::VolumeCache::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 199 · prototype

```
void uba::VolumeCache::Write(BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151497"></a>

## uba::VolumeCache::Read

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 200 · prototype

```
void uba::VolumeCache::Read(BinaryReader & reader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151498"></a>

## uba::VolumeCache::Volume::UpdateStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFile.h, строка 214 · prototype

```
bool uba::VolumeCache::Volume::UpdateStats(u8 & outBusyPercent,u32 & outReadCount,u64 & outReadBytes,u32 & outWriteCount,u64 & outWriteBytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151499"></a>

## uba::FileAccessor::FileAccessor

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 13 · prototype

```
uba::FileAccessor::FileAccessor(Logger & logger,const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151500"></a>

## uba::FileAccessor::~FileAccessor

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 14 · prototype

```
uba::FileAccessor::~FileAccessor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151501"></a>

## uba::FileAccessor::CreateWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 17 · prototype

```
bool uba::FileAccessor::CreateWrite(bool allowRead=false,u32 flagsAndAttributes=DefaultAttributes (),u64 size=0,const tchar * tempPath=nullptr)
```

Комментарий исходника

```
tempPath is only used by posix and will create a temp file and then move it to place when done. (Since DeleteOnClose does not exist)
```

<a id="sym-1151502"></a>

## uba::FileAccessor::CreateMemoryWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 18 · prototype

```
bool uba::FileAccessor::CreateMemoryWrite(bool allowRead=false,u32 flagsAndAttributes=DefaultAttributes (),u64 size=0,const tchar * tempPath=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151503"></a>

## uba::FileAccessor::Close

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 19 · prototype

```
bool uba::FileAccessor::Close(u64 * lastWriteTime=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151504"></a>

## uba::FileAccessor::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 21 · prototype

```
bool uba::FileAccessor::Write(const void * data,u64 dataLen,u64 offset=0,bool lastWrite=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151505"></a>

## uba::FileAccessor::OpenRead

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 23 · prototype

```
bool uba::FileAccessor::OpenRead()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151506"></a>

## uba::FileAccessor::OpenMemoryRead

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 24 · prototype

```
bool uba::FileAccessor::OpenMemoryRead(u64 offset=0,bool errorOnFail=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151507"></a>

## uba::FileAccessor::GetFileName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 27 · function

```
const tchar * uba::FileAccessor::GetFileName()
```

AST · строки 27–27

```
27 Возвращает m_fileName
```

<a id="sym-1151508"></a>

## uba::FileAccessor::GetHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 28 · function

```
FileHandle uba::FileAccessor::GetHandle()
```

AST · строки 28–28

```
28 Возвращает m_fileHandle
```

<a id="sym-1151509"></a>

## uba::FileAccessor::GetData

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 29 · function

```
u8 * uba::FileAccessor::GetData()
```

AST · строки 29–29

```
29 Возвращает m_data
```

<a id="sym-1151510"></a>

## uba::FileAccessor::GetSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 30 · function

```
u64 uba::FileAccessor::GetSize()
```

AST · строки 30–30

```
30 Возвращает m_size
```

<a id="sym-1151511"></a>

## uba::FileAccessor::GetFileBasicInformationByHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 33 · prototype

```
bool uba::FileAccessor::GetFileBasicInformationByHandle(FileBasicInformation & out)
```

Комментарий исходника

```
Can be called if file is opened
```

<a id="sym-1151512"></a>

## uba::FileAccessor::InternalCreateWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 36 · prototype

```
bool uba::FileAccessor::InternalCreateWrite(bool allowRead,u32 flagsAndAttributes,u64 size,const tchar * tempPath,bool isMemoryMap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151513"></a>

## uba::FileAccessor::InternalWrite

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 37 · prototype

```
bool uba::FileAccessor::InternalWrite(const void * data,u64 dataLen,u64 offset,bool lastWrite)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151514"></a>

## uba::FileAccessor::InternalClose

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileAccessor.h, строка 38 · prototype

```
bool uba::FileAccessor::InternalClose(bool success,u64 * lastWriteTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151515"></a>

## uba::FileMappingBuffer::FileMappingBuffer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 29 · prototype

```
uba::FileMappingBuffer::FileMappingBuffer(Logger & logger,SharedMemoryAllocator & allocator)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151516"></a>

## uba::FileMappingBuffer::~FileMappingBuffer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 30 · prototype

```
uba::FileMappingBuffer::~FileMappingBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151517"></a>

## uba::FileMappingBuffer::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 32 · prototype

```
bool uba::FileMappingBuffer::Init(const tchar * name,u64 capacity,u64 commitStepSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151518"></a>

## uba::FileMappingBuffer::AllocAndMapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 34 · prototype

```
MappedView uba::FileMappingBuffer::AllocAndMapView(u64 size,u64 alignment,const tchar * hint,bool isIndependent=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151519"></a>

## uba::FileMappingBuffer::MapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 35 · prototype

```
MappedView uba::FileMappingBuffer::MapView(SharedMemoryHandle handle,u64 offset,u64 size,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151520"></a>

## uba::FileMappingBuffer::MapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 36 · prototype

```
MappedView uba::FileMappingBuffer::MapView(StringView handleName,u64 size,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151521"></a>

## uba::FileMappingBuffer::UnmapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 37 · prototype

```
void uba::FileMappingBuffer::UnmapView(MappedView view,const tchar * hint,u64 newSize=InvalidValue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151522"></a>

## uba::FileMappingBuffer::IsIndependent

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 39 · prototype

```
bool uba::FileMappingBuffer::IsIndependent(SharedMemoryHandle handle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151523"></a>

## uba::FileMappingBuffer::CloseIndependent

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 40 · prototype

```
void uba::FileMappingBuffer::CloseIndependent(SharedMemoryHandle handle,u64 size,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151524"></a>

## uba::FileMappingBuffer::GetMemoryHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 42 · prototype

```
SharedMemoryHandle uba::FileMappingBuffer::GetMemoryHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151525"></a>

## uba::FileMappingBuffer::GetUsed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 43 · prototype

```
u64 uba::FileMappingBuffer::GetUsed()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151526"></a>

## uba::FileMappingBuffer::TraceStatus

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 45 · prototype

```
void uba::FileMappingBuffer::TraceStatus(Trace & trace,u32 startRow,const tchar * hint,u32 traceLevel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151527"></a>

## uba::FileMappingBuffer::InternalMapView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 48 · prototype

```
MappedView uba::FileMappingBuffer::InternalMapView(SharedMemoryHandle handle,u64 offset,u64 size,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151528"></a>

## uba::FileMappingBuffer::FileMappingBuffer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 66 · prototype

```
uba::FileMappingBuffer::FileMappingBuffer(const FileMappingBuffer &)
```

Явное объявление · строки 66–66

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151529"></a>

## uba::FileMappingBuffer::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFileMappingBuffer.h, строка 67 · prototype

```
void uba::FileMappingBuffer::operator =(const FileMappingBuffer &)
```

Явное объявление · строки 67–67

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1151530"></a>

## uba::FixedSizeFileMappingAllocator::FixedSizeFileMappingAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFixedSizeFileMappingAllocator.h, строка 26 · prototype

```
uba::FixedSizeFileMappingAllocator::FixedSizeFileMappingAllocator(Logger & logger,const tchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151531"></a>

## uba::FixedSizeFileMappingAllocator::~FixedSizeFileMappingAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFixedSizeFileMappingAllocator.h, строка 27 · prototype

```
uba::FixedSizeFileMappingAllocator::~FixedSizeFileMappingAllocator()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151532"></a>

## uba::FixedSizeFileMappingAllocator::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFixedSizeFileMappingAllocator.h, строка 29 · prototype

```
bool uba::FixedSizeFileMappingAllocator::Init(u64 blockSize,u64 capacity)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151533"></a>

## uba::FixedSizeFileMappingAllocator::Alloc

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFixedSizeFileMappingAllocator.h, строка 31 · prototype

```
FileMappingAllocation uba::FixedSizeFileMappingAllocator::Alloc(const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151534"></a>

## uba::FixedSizeFileMappingAllocator::Free

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFixedSizeFileMappingAllocator.h, строка 32 · prototype

```
void uba::FixedSizeFileMappingAllocator::Free(FileMappingAllocation allocation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151535"></a>

## uba::FixedSizeFileMappingAllocator::GetSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFixedSizeFileMappingAllocator.h, строка 34 · prototype

```
u64 uba::FixedSizeFileMappingAllocator::GetSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151536"></a>

## uba::FixedSizeFileMappingAllocator::FixedSizeFileMappingAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFixedSizeFileMappingAllocator.h, строка 48 · prototype

```
uba::FixedSizeFileMappingAllocator::FixedSizeFileMappingAllocator(const FixedSizeFileMappingAllocator &)
```

Явное объявление · строки 48–48

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151537"></a>

## uba::FixedSizeFileMappingAllocator::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaFixedSizeFileMappingAllocator.h, строка 49 · prototype

```
void uba::FixedSizeFileMappingAllocator::operator =(const FixedSizeFileMappingAllocator &)
```

Явное объявление · строки 49–49

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1151538"></a>

## uba::HashMap::~HashMap

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 24 · function

```
uba::HashMap::~HashMap()
```

AST · строки 24–28

```
26 Если (m_ownsMemory)
27   Операция — delete m_memory
```

<a id="sym-1151539"></a>

## uba::HashMap::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 30 · function

```
void uba::HashMap::Init(MemoryBlock & mem,u64 reserveCount,const tchar * hint=TC (""))
```

AST · строки 30–36

```
32 Записывает в reserveCount значение Max(reserveCount + 1, 4ull)
33 Записывает в m_memory значение &mem
34 Вызывает UBA_ASSERT(!AllowGrow)
35 Вызывает InternalInit(reserveCount, RoundUpPow2(reserveCount), hint)
```

<a id="sym-1151540"></a>

## uba::HashMap::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 38 · function

```
void uba::HashMap::Init(u64 reserveCount=4,const tchar * hint=TC (""))
```

AST · строки 38–51

```
40 Записывает в reserveCount значение Max(reserveCount + 1, 4ull)
41 Объявляет — u64 lookupCount = RoundUpPow2(reserveCount);
43 Объявляет — u64 lookupSize = lookupCount*sizeof(u32);
44 Объявляет — u64 entriesSize = sizeof(Entry)*(reserveCount+1);
45 Объявляет — u64 valuesSize = sizeof(Value)*(reserveCount+1);
46 Записывает в m_memory значение new MemoryBlock(hint)
47 Вызывает m_memory->Init(lookupSize + entriesSize + valuesSize)
48 Записывает в m_ownsMemory значение true
50 Вызывает InternalInit(reserveCount, lookupCount, hint)
```

<a id="sym-1151541"></a>

## uba::HashMap::IsInitialized

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 53 · function

```
bool uba::HashMap::IsInitialized()
```

Результат определяет оператор != для левого операнда m_memory и правого операнда nullptr.

AST · строки 53–56

```
55 Возвращает m_memory != nullptr
```

<a id="sym-1151542"></a>

## uba::HashMap::Insert

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 58 · function

```
Value & uba::HashMap::Insert(const Key & key)
```

Границы Ctags · строки 58–62

```
60 Объявляет — bool added = false;
61 Возвращает Insert(key, added)
```

<a id="sym-1151543"></a>

## uba::HashMap::Insert

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 64 · function

```
Value & uba::HashMap::Insert(const Key & key,bool & outAdded)
```

Границы Ctags · строки 64–68

```
66 Объявляет — u32 index = InsertIndex(key, outAdded);
67 Возвращает m_values[index]
```

<a id="sym-1151544"></a>

## uba::HashMap::InsertIndex

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 70 · function

```
u32 uba::HashMap::InsertIndex(const Key & key,bool & outAdded)
```

AST · строки 70–119

```
72 Вызывает UBA_ASSERT(m_nextAvailableEntry < m_reserveCount || AllowGrow)
73 Если (AllowGrow)
74   Если (m_nextAvailableEntry == m_reserveCount)
77     Объявляет — HashMap newMap;
78     Вызывает newMap.Init(GetNextReserveCount(m_reserveCount))
79     Цикл — for (u32 i=1, e=m_nextAvailableEntry; i!=e; ++i)
80       Записывает в newMap.Insert(m_entries[i].key) значение m_values[i]
81     Вызывает Swap(newMap)
84 Объявляет — u32 index = std::hash<Key>()(key) & m_mask;
85 Объявляет — u32 entryIndex = m_lookup[index];
87 Если (entryIndex == 0)
89   Записывает в entryIndex значение m_nextAvailableEntry++
90   Записывает в m_lookup[index] значение entryIndex
91   Объявляет — Entry& entry = m_entries[entryIndex];
92   Записывает в entry.key значение key
93   Записывает в entry.next значение ~0u
94   Записывает в outAdded значение true
95   Возвращает entryIndex
98 Цикл с условием — while (true)
100   Объявляет — Entry& entry = m_entries[entryIndex];
101   Если (entry.key == key)
102     Возвращает entryIndex
104   Если (entry.next != ~0u)
106     Записывает в entryIndex значение entry.next
109     Переходит к следующей итерации — continue;
112   Объявляет — u32 newEntryIndex = entry.next = m_nextAvailableEntry++;
113   Объявляет — Entry& newEntry = m_entries[newEntryIndex];
114   Записывает в newEntry.key значение key
115   Записывает в newEntry.next значение ~0u
116   Записывает в outAdded значение true
117   Возвращает newEntryIndex
```

<a id="sym-1151545"></a>

## uba::HashMap::Find

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 121 · function

```
Value * uba::HashMap::Find(const Key & key) const
```

AST · строки 121–137

```
123 Объявляет — u32 index = std::hash<Key>()(key) & m_mask;
124 Объявляет — u32 entryIndex = m_lookup[index];
125 Если (entryIndex == 0)
126   Возвращает nullptr
127 Объявляет — Entry* entry = m_entries + entryIndex;
128 Цикл с условием — while (true)
130   Если (entry->key == key)
131     Возвращает m_values + entryIndex
132   Записывает в entryIndex значение entry->next
133   Если (entryIndex == ~0u)
134     Возвращает nullptr
135   Записывает в entry значение m_entries + entryIndex
```

<a id="sym-1151546"></a>

## uba::HashMap::GetKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 139 · function

```
const Key * uba::HashMap::GetKey(Value * value)
```

AST · строки 139–146

```
141 Объявляет — u32 pos = u32(value - m_values);
142 Объявляет — auto& entry = m_entries[pos];
143 Если (entry.next == 0)
144   Возвращает nullptr
145 Возвращает &entry.key
```

<a id="sym-1151547"></a>

## uba::HashMap::GetValueFromIndex

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 148 · function

```
Value & uba::HashMap::GetValueFromIndex(u32 index)
```

Возвращает результат индексирования m_values значением index. Проверка допустимости индекса внутри оператора [] зависит от типа m_values.

Границы Ctags · строки 148–151

```
150 Возвращает m_values[index]
```

<a id="sym-1151548"></a>

## uba::HashMap::Size

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 153 · function

```
u32 uba::HashMap::Size()
```

AST · строки 153–156

```
155 Возвращает m_nextAvailableEntry - 1
```

<a id="sym-1151549"></a>

## uba::HashMap::Erase

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 158 · function

```
void uba::HashMap::Erase(const Key & key)
```

AST · строки 158–192

```
160 Вызывает UBA_ASSERT(!AllowGrow)
161 Объявляет — u32 index = std::hash<Key>()(key) & m_mask;
162 Объявляет — u32 entryIndex = m_lookup[index];
163 Если (entryIndex == 0)
164   Завершает вызов без значения
165 Объявляет — Entry* entry = m_entries + entryIndex;
166 Объявляет — u32* prevNext = nullptr;
167 Цикл с условием — while (true)
169   Если (entry->key == key)
171     Если (!prevNext)
173       Если (entry->next == ~0u)
174         Записывает в m_lookup[index] значение 0
175       Иначе
176         Записывает в m_lookup[index] значение entry->next
178     Иначе
179       Записывает в *prevNext значение entry->next
180     Записывает в entry->next значение 0
184     Завершает вызов без значения
186   Записывает в entryIndex значение entry->next
187   Если (entryIndex == ~0u)
188     Завершает вызов без значения
189   Записывает в prevNext значение &entry->next
190   Записывает в entry значение m_entries + entryIndex
```

<a id="sym-1151550"></a>

## uba::HashMap::ValuesBegin

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 194 · function

```
Value * uba::HashMap::ValuesBegin() const
```

AST · строки 194–194

```
194 Возвращает m_values + 1
```

<a id="sym-1151551"></a>

## uba::HashMap::ValuesEnd

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 195 · function

```
Value * uba::HashMap::ValuesEnd() const
```

AST · строки 195–195

```
195 Возвращает m_values + m_nextAvailableEntry
```

<a id="sym-1151552"></a>

## uba::HashMap::Swap

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 197 · function

```
void uba::HashMap::Swap(HashMap & o)
```

AST · строки 197–203

```
199 Объявляет — u8 temp[sizeof(HashMap)];
200 Вызывает memcpy(temp, this, sizeof(HashMap))
201 Вызывает memcpy(this, &o, sizeof(HashMap))
202 Вызывает memcpy(&o, temp, sizeof(HashMap))
```

<a id="sym-1151553"></a>

## uba::HashMap::GetMemoryNeeded

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 205 · function

```
u64 uba::HashMap::GetMemoryNeeded(u64 reserveCount)
```

AST · строки 205–210

```
207 Записывает в reserveCount значение Max(reserveCount + 1, 4ull)
208 Объявляет — u64 lookupCount = RoundUpPow2(reserveCount);
209 Возвращает lookupCount*sizeof(u32) + reserveCount*sizeof(Entry) + reserveCount*sizeof(Value) + 256
```

<a id="sym-1151554"></a>

## uba::HashMap::InternalInit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 213 · function

```
void uba::HashMap::InternalInit(u64 reserveCount,u64 lookupCount,const tchar * hint)
```

AST · строки 213–222

```
215 Записывает в m_mask значение u32(lookupCount - 1)
216 Записывает в m_nextAvailableEntry значение 1
217 Записывает в m_reserveCount значение u32(reserveCount)
219 Записывает в m_lookup значение (u32*)m_memory->AllocateNoLock(lookupCount*sizeof(u32), 1, hint)
220 Записывает в m_entries значение (Entry*)m_memory->AllocateNoLock(m_reserveCount*sizeof(Entry), alignof(Entry), hint)
221 Записывает в m_values значение (Value*)m_memory->AllocateNoLock(m_reserveCount*sizeof(Value), alignof(Value), hint)
```

<a id="sym-1151555"></a>

## uba::HashMap::GetNextReserveCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 224 · function

```
u64 uba::HashMap::GetNextReserveCount(u64 reserveCount)
```

AST · строки 224–229

```
226 Если (reserveCount < 50'000)
227   Возвращает reserveCount*2
228 Возвращает reserveCount + 50'000
```

<a id="sym-1151556"></a>

## uba::HashMap2::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 257 · function

```
void uba::HashMap2::Init(MemoryBlock & memory,u64 maxSize,const tchar * hint=TC (""))
```

AST · строки 257–267

```
259 Объявляет — u32 v = RoundUpPow2(maxSize);
260 Объявляет — u32 lookupSize = v;
261 Записывает в mask значение lookupSize - 1
262 Записывает в nextAvailableEntry значение 1
265 Записывает в lookup значение (u32*)memory.AllocateNoLock(lookupSize*sizeof(u32), 1, hint)
266 Записывает в entries значение (Entry*)memory.AllocateNoLock((maxSize+1)*sizeof(Entry), alignof(Entry), hint)
```

<a id="sym-1151557"></a>

## uba::HashMap2::Insert

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 269 · function

```
Value & uba::HashMap2::Insert(const Key & key)
```

Границы Ctags · строки 269–304

```
271 Объявляет — u32 index = std::hash<Key>()(key) & mask;
272 Объявляет — u32 entryIndex = lookup[index];
274 Если (entryIndex == 0)
276   Записывает в entryIndex значение nextAvailableEntry++
277   Записывает в lookup[index] значение entryIndex
278   Объявляет — Entry& entry = entries[entryIndex];
279   Записывает в entry.key значение key
280   Записывает в entry.next значение ~0u
281   Возвращает entry.value
284 Цикл с условием — while (true)
286   Объявляет — Entry& entry = entries[entryIndex];
287   Если (entry.key == key)
288     Возвращает entry.value
290   Если (entry.next != ~0u)
292     Записывает в entryIndex значение entry.next
295     Переходит к следующей итерации — continue;
298   Объявляет — u32 newEntryIndex = entry.next = nextAvailableEntry++;
299   Объявляет — Entry& newEntry = entries[newEntryIndex];
300   Записывает в newEntry.key значение key
301   Записывает в newEntry.next значение ~0u
302   Возвращает newEntry.value
```

<a id="sym-1151558"></a>

## uba::HashMap2::Find

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 306 · function

```
Value * uba::HashMap2::Find(const Key & key) const
```

AST · строки 306–322

```
308 Объявляет — u32 index = std::hash<Key>()(key) & mask;
309 Объявляет — u32 entryIndex = lookup[index];
310 Если (entryIndex == 0)
311   Возвращает nullptr
312 Объявляет — Entry* entry = entries + entryIndex;
313 Цикл с условием — while (true)
315   Если (entry->key == key)
316     Возвращает &entry->value
317   Записывает в entryIndex значение entry->next
318   Если (entryIndex == ~0u)
319     Возвращает nullptr
320   Записывает в entry значение entries + entryIndex
```

<a id="sym-1151559"></a>

## uba::HashMap2::Size

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaHashMap.h, строка 324 · function

```
u32 uba::HashMap2::Size()
```

AST · строки 324–327

```
326 Возвращает nextAvailableEntry - 1
```

<a id="sym-1151560"></a>

## CatFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLinuxNetworkWrappers.h, строка 10 · function

```
bool CatFile(char * outBuffer,int bufferCapacity,const char * path)
```

AST · строки 10–20

```
12 Объявляет — FILE *f = fopen(path, "r");
13 Если (!f)
14   Возвращает false
15 Объявляет — char buffer[256];
16 Если (!fgets(outBuffer, bufferCapacity, f))
17   Возвращает false
18 Вызывает fclose(f)
19 Возвращает true
```

<a id="sym-1151561"></a>

## UnixGetTcpAutoTuning

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLinuxNetworkWrappers.h, строка 22 · function

```
bool UnixGetTcpAutoTuning(int * outReadMin,int * outReadDefault,int * outReadMax,int * outWriteMin,int * outWriteDefault,int * outWriteMax)
```

AST · строки 22–46

```
24 Объявляет — char buffer[256];
25 Если (!CatFile(buffer, sizeof(buffer), "/proc/sys/net/core/rmem_max"))
26   Возвращает false
27 Объявляет — int readMax = atoi(buffer);
29 Если (!CatFile(buffer, sizeof(buffer), "/proc/sys/net/core/wmem_max"))
30   Возвращает false
31 Объявляет — int writeMax = atoi(buffer);
33 Если (!CatFile(buffer, sizeof(buffer), "/proc/sys/net/ipv4/tcp_rmem"))
34   Возвращает false
35 Вызывает sscanf(buffer, "%i %i %i", outReadMin, outReadDefault, outReadMax)
36 Если (readMax < *outReadMax)
37   Записывает в *outReadMax значение readMax
39 Если (!CatFile(buffer, sizeof(buffer), "/proc/sys/net/ipv4/tcp_wmem"))
40   Возвращает false
41 Вызывает sscanf(buffer, "%i %i %i", outWriteMin, outWriteDefault, outWriteMax)
42 Если (writeMax < *outWriteMax)
43   Записывает в *outWriteMax значение writeMax
45 Возвращает true
```

<a id="sym-1151562"></a>

## uba::LogWriter::~LogWriter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogWriter.h, строка 21 · prototype

```
uba::LogWriter::~LogWriter()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1151563"></a>

## uba::LogWriter::BeginScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogWriter.h, строка 22 · prototype

```
void uba::LogWriter::BeginScope()
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151564"></a>

## uba::LogWriter::EndScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogWriter.h, строка 23 · prototype

```
void uba::LogWriter::EndScope()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151565"></a>

## uba::LogWriter::Log

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogWriter.h, строка 24 · prototype

```
void uba::LogWriter::Log(LogEntryType type,const tchar * str,u32 strLen,const tchar * prefix=nullptr,u32 prefixLen=0)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151566"></a>

## uba::Logger::Logger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 36 · function

```
uba::Logger::Logger()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-1151567"></a>

## uba::Logger::Error

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 37 · prototype

```
bool uba::Logger::Error(const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151568"></a>

## uba::Logger::Warning

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 38 · prototype

```
bool uba::Logger::Warning(const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151569"></a>

## uba::Logger::Info

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 39 · prototype

```
Logger & uba::Logger::Info(const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151570"></a>

## uba::Logger::Detail

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 40 · prototype

```
Logger & uba::Logger::Detail(const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151571"></a>

## uba::Logger::Debug

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 41 · prototype

```
Logger & uba::Logger::Debug(const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151572"></a>

## uba::Logger::Logf

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 42 · prototype

```
Logger & uba::Logger::Logf(LogEntryType type,const tchar * format,...)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151573"></a>

## uba::Logger::LogArg

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 43 · prototype

```
void uba::Logger::LogArg(LogEntryType type,const tchar * format,va_list & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151574"></a>

## uba::Logger::Log

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 44 · prototype

```
void uba::Logger::Log(LogEntryType type,const StringView & str)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151575"></a>

## uba::Logger::BeginScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 46 · prototype

```
void uba::Logger::BeginScope()
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151576"></a>

## uba::Logger::EndScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 47 · prototype

```
void uba::Logger::EndScope()
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151577"></a>

## uba::Logger::Log

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 48 · prototype

```
void uba::Logger::Log(LogEntryType type,const tchar * str,u32 strLen)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151578"></a>

## uba::Logger::~Logger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 49 · function

```
uba::Logger::~Logger()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-1151579"></a>

## uba::Logger::ToFalse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 51 · function

```
bool uba::Logger::ToFalse()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 51–51

```
51 Возвращает false
```

<a id="sym-1151580"></a>

## uba::LoggerWithWriter::LoggerWithWriter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 59 · prototype

```
uba::LoggerWithWriter::LoggerWithWriter(LogWriter & writer,const tchar * prefix=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151581"></a>

## uba::LoggerWithWriter::BeginScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 60 · function

```
void uba::LoggerWithWriter::BeginScope()
```

Передаёт управление m_writer.BeginScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 60–60

```
60 Вызывает m_writer.BeginScope()
```

<a id="sym-1151582"></a>

## uba::LoggerWithWriter::EndScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 61 · function

```
void uba::LoggerWithWriter::EndScope()
```

Передаёт управление m_writer.EndScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 61–61

```
61 Вызывает m_writer.EndScope()
```

<a id="sym-1151583"></a>

## uba::LoggerWithWriter::Log

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 62 · function

```
void uba::LoggerWithWriter::Log(LogEntryType type,const tchar * str,u32 strLen)
```

Передаёт управление m_writer.Log с аргументами type, str, strLen, m_prefix, m_prefixLen. Сам вызов записан как отдельная инструкция.

AST · строки 62–62

```
62 Вызывает m_writer.Log(type, str, strLen, m_prefix, m_prefixLen)
```

<a id="sym-1151584"></a>

## uba::MutableLogger::MutableLogger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 74 · function

```
uba::MutableLogger::MutableLogger(LogWriter & writer,const tchar * prefix)
```

AST · строки 74–74

```
74 Инициализирует — : LoggerWithWriter(writer, prefix)
74 Пустое тело функции.
```

<a id="sym-1151585"></a>

## uba::MutableLogger::Log

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 75 · function

```
void uba::MutableLogger::Log(LogEntryType type,const tchar * str,u32 strLen)
```

AST · строки 75–75

```
75 Если (!isMuted)
75   Вызывает LoggerWithWriter::Log(type, str, strLen)
```

<a id="sym-1151586"></a>

## uba::FilteredLogWriter::FilteredLogWriter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 85 · function

```
uba::FilteredLogWriter::FilteredLogWriter(LogWriter & writer,LogEntryType level=LogEntryType_Detail)
```

AST · строки 85–85

```
85 Инициализирует — : m_writer(writer), m_level(level)
85 Пустое тело функции.
```

<a id="sym-1151587"></a>

## uba::FilteredLogWriter::BeginScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 86 · function

```
void uba::FilteredLogWriter::BeginScope()
```

Передаёт управление m_writer.BeginScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 86–86

```
86 Вызывает m_writer.BeginScope()
```

<a id="sym-1151588"></a>

## uba::FilteredLogWriter::EndScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 87 · function

```
void uba::FilteredLogWriter::EndScope()
```

Передаёт управление m_writer.EndScope без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 87–87

```
87 Вызывает m_writer.EndScope()
```

<a id="sym-1151589"></a>

## uba::FilteredLogWriter::Log

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 88 · prototype

```
void uba::FilteredLogWriter::Log(LogEntryType type,const tchar * str,u32 strLen,const tchar * prefix=nullptr,u32 prefixLen=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151590"></a>

## uba::BytesToText::BytesToText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 98 · prototype

```
uba::BytesToText::BytesToText(u64 bytes,bool base2=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151591"></a>

## uba::BytesToText::operator const tchar*

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 99 · function

```
uba::BytesToText::operator const tchar*() const
```

Границы Ctags · строки 99–99

```
99 Возвращает str
```

<a id="sym-1151592"></a>

## uba::BytesToText::operator StringView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 100 · prototype

```
uba::BytesToText::operator StringView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151593"></a>

## uba::CountToText::CountToText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 108 · prototype

```
uba::CountToText::CountToText(u64 count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151594"></a>

## uba::CountToText::operator const tchar*

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 109 · function

```
uba::CountToText::operator const tchar*() const
```

Границы Ctags · строки 109–109

```
109 Возвращает str
```

<a id="sym-1151595"></a>

## uba::CountToText::operator StringView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 110 · prototype

```
uba::CountToText::operator StringView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151596"></a>

## uba::TimeToText::TimeToText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 118 · prototype

```
uba::TimeToText::TimeToText(float seconds,bool allowMinutes=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151597"></a>

## uba::TimeToText::TimeToText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 119 · prototype

```
uba::TimeToText::TimeToText(u64 time,bool allowMinutes=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151598"></a>

## uba::TimeToText::TimeToText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 120 · prototype

```
uba::TimeToText::TimeToText(u64 time,bool allowMinutes,u64 frequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151599"></a>

## uba::TimeToText::operator const tchar*

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 121 · function

```
uba::TimeToText::operator const tchar*() const
```

Границы Ctags · строки 121–121

```
121 Возвращает str
```

<a id="sym-1151600"></a>

## uba::TimeToText::operator StringView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 122 · prototype

```
uba::TimeToText::operator StringView() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151601"></a>

## uba::DateToText::DateToText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 128 · prototype

```
uba::DateToText::DateToText(float seconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151602"></a>

## uba::DateToText::DateToText

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 129 · prototype

```
uba::DateToText::DateToText(u64 fileTime)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151603"></a>

## uba::StartDebugLogger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 136 · prototype

```
Logger * uba::StartDebugLogger(Logger & outerLogger,const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151604"></a>

## uba::StopDebugLogger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 137 · prototype

```
Logger * uba::StopDebugLogger(Logger * logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151605"></a>

## uba::ParseCallstackInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 140 · prototype

```
void uba::ParseCallstackInfo(StringBufferBase & out,BinaryReader & reader,const tchar * executable,const StringView * searchPaths,bool writeHeader=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151606"></a>

## uba::PrintContentionSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 141 · prototype

```
void uba::PrintContentionSummary(class Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151607"></a>

## uba::TraverseAllCallstacks

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 144 · prototype

```
void uba::TraverseAllCallstacks(const Function<void (const CallstackInfo &)> & func,const TraverseThreadErrorFunc & errorFunc)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151608"></a>

## uba::PrintAllCallstacks

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 145 · prototype

```
void uba::PrintAllCallstacks(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151609"></a>

## uba::LogStallScope::LogStallScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 151 · prototype

```
uba::LogStallScope::LogStallScope(Logger & logger,LogEntryType type,u64 timeSeconds,const tchar * messageFormat)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151610"></a>

## uba::LogStallScope::~LogStallScope

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 152 · prototype

```
uba::LogStallScope::~LogStallScope()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151611"></a>

## uba::LogStallScope::Leave

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 153 · prototype

```
void uba::LogStallScope::Leave()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151612"></a>

## uba::LogToConsoleNoLineFeed

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 166 · prototype

```
void uba::LogToConsoleNoLineFeed(LogEntryType type,const tchar * str,u32 strLen)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151613"></a>

## uba::GetConsoleLogLineCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaLogger.h, строка 167 · prototype

```
u64 uba::GetConsoleLogLineCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151614"></a>

## uba::StdAllocator::StdAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaMap.h, строка 18 · function

```
uba::StdAllocator::StdAllocator()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1151615"></a>

## uba::StdAllocator::StdAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaMap.h, строка 19 · function

```
uba::StdAllocator::StdAllocator(const StdAllocator & o)
```

AST · строки 19–19

```
19 Пустое тело функции.
```

<a id="sym-1151616"></a>

## uba::StdAllocator::StdAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaMap.h, строка 20 · function

```
uba::StdAllocator::StdAllocator(StdAllocator && o)
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-1151617"></a>

## uba::StdAllocator::operator ==

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaMap.h, строка 21 · function

```
bool uba::StdAllocator::operator ==(const StdAllocator &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 21–21

```
21 Возвращает true
```

<a id="sym-1151618"></a>

## uba::StdAllocator::StdAllocator

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaMap.h, строка 23 · function

```
uba::StdAllocator::StdAllocator(const StdAllocator<_Other> &)
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-1151619"></a>

## uba::StdAllocator::allocate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaMap.h, строка 25 · function

```
value_type * uba::StdAllocator::allocate(u64 n)
```

AST · строки 25–25

```
25 Возвращает (value_type*)mi_malloc_aligned(sizeof(value_type)*n, alignof(value_type))
```

<a id="sym-1151620"></a>

## uba::StdAllocator::deallocate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaMap.h, строка 26 · function

```
void uba::StdAllocator::deallocate(value_type * p,u64 n)
```

AST · строки 26–26

```
26 Вызывает mi_free_size_aligned(p, sizeof(value_type)*n, alignof(value_type))
```

<a id="sym-1151621"></a>

## uba::StdAllocator::try_grow_in_place

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaMap.h, строка 27 · function

```
bool uba::StdAllocator::try_grow_in_place(value_type * p,u64,u64 newCount)
```

AST · строки 27–27

```
27 Возвращает mi_expand(p, sizeof(value_type) * newCount) != nullptr
```

<a id="sym-1151622"></a>

## uba::StdAllocator::max_size

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaMap.h, строка 28 · function

```
u64 uba::StdAllocator::max_size() const
```

AST · строки 28–28

```
28 Возвращает static_cast<size_t>(-1) / sizeof(value_type)
```

<a id="sym-1151623"></a>

## uba::ToString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetwork.h, строка 130 · prototype

```
StringView uba::ToString(SystemMessageType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151624"></a>

## uba::ToString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetwork.h, строка 131 · prototype

```
StringView uba::ToString(StorageMessageType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151625"></a>

## uba::ToString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetwork.h, строка 132 · prototype

```
StringView uba::ToString(SessionMessageType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151626"></a>

## uba::ToString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetwork.h, строка 133 · prototype

```
StringView uba::ToString(CacheMessageType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151627"></a>

## uba::MessageToString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetwork.h, строка 134 · prototype

```
StringView uba::MessageToString(u8 serviceId,u8 messageType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151628"></a>

## uba::TraverseNetworkAddresses

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 20 · prototype

```
void uba::TraverseNetworkAddresses(Logger & logger,const Function<bool (const StringBufferBase & addr)> & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151629"></a>

## uba::TraverseRemoteAddresses

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 21 · prototype

```
bool uba::TraverseRemoteAddresses(Logger & logger,const tchar * addr,u16 port,const Function<bool (const sockaddr & remoteSockaddr)> & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151630"></a>

## uba::NetworkBackend::~NetworkBackend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 26 · function

```
uba::NetworkBackend::~NetworkBackend()
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-1151631"></a>

## uba::NetworkBackend::Shutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 30 · prototype

```
void uba::NetworkBackend::Shutdown(void * connection)
```

Явное объявление · строки 30–30

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151632"></a>

## uba::NetworkBackend::Send

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 40 · prototype

```
bool uba::NetworkBackend::Send(Logger & logger,void * connection,const void * data,u32 dataSize,SendContext & sendContext,const tchar * sendHint)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151633"></a>

## uba::NetworkBackend::SetRecvCallbacks

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 46 · prototype

```
void uba::NetworkBackend::SetRecvCallbacks(void * connection,void * context,u32 headerSize,RecvHeaderCallback * h,RecvBodyCallback * b,const tchar * recvHint)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151634"></a>

## uba::NetworkBackend::SetRecvTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 49 · prototype

```
void uba::NetworkBackend::SetRecvTimeout(void * connection,u32 timeoutMs,void * context,RecvTimeoutCallback * callback)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151635"></a>

## uba::NetworkBackend::SetDataSentCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 54 · function

```
void uba::NetworkBackend::SetDataSentCallback(void * connection,void * context,DataSentCallback * callback)
```

AST · строки 54–54

```
54 Пустое тело функции.
```

<a id="sym-1151636"></a>

## uba::NetworkBackend::SetDataReceivedCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 55 · function

```
void uba::NetworkBackend::SetDataReceivedCallback(void * connection,void * context,DataReceivedCallback * callback)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-1151637"></a>

## uba::NetworkBackend::TraverseConnections

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 56 · function

```
void uba::NetworkBackend::TraverseConnections(const Function<void (void *)> & func)
```

AST · строки 56–56

```
56 Пустое тело функции.
```

<a id="sym-1151638"></a>

## uba::NetworkBackend::SetThreadedSend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 59 · prototype

```
void uba::NetworkBackend::SetThreadedSend(void * connection)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151639"></a>

## uba::NetworkBackend::SetDisconnectCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 63 · prototype

```
void uba::NetworkBackend::SetDisconnectCallback(void * connection,void * context,DisconnectCallback * callback)
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151640"></a>

## uba::NetworkBackend::SetAllowLessThanBodySize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 64 · prototype

```
void uba::NetworkBackend::SetAllowLessThanBodySize(void * connection,bool allow)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151641"></a>

## uba::NetworkBackend::SetPriority

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 67 · prototype

```
void uba::NetworkBackend::SetPriority(void * connection)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151642"></a>

## uba::NetworkBackend::StartListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 71 · prototype

```
bool uba::NetworkBackend::StartListen(Logger & logger,u16 port,const tchar * ip,const ListenConnectedFunc & connectedFunc,bool linger=false)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151643"></a>

## uba::NetworkBackend::StopListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 72 · prototype

```
void uba::NetworkBackend::StopListen()
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151644"></a>

## uba::NetworkBackend::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 76 · prototype

```
bool uba::NetworkBackend::Connect(Logger & logger,const tchar * ip,const ConnectedFunc & connectedFunc,u16 port=DefaultPort,bool * timedOut=nullptr)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151645"></a>

## uba::NetworkBackend::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 77 · prototype

```
bool uba::NetworkBackend::Connect(Logger & logger,const sockaddr & remoteSocketAddr,const ConnectedFunc & connectedFunc,bool * timedOut=nullptr,const tchar * nameHint=nullptr)
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151646"></a>

## uba::NetworkBackend::DeleteConnection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 80 · prototype

```
void uba::NetworkBackend::DeleteConnection(void * connection)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151647"></a>

## uba::NetworkBackend::SetSendBufferSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 83 · prototype

```
void uba::NetworkBackend::SetSendBufferSize(void * connection,u32 bytes)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151648"></a>

## uba::NetworkBackend::SetRecvBufferSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 84 · prototype

```
void uba::NetworkBackend::SetRecvBufferSize(void * connection,u32 bytes)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151649"></a>

## uba::NetworkBackend::GetTotalSendAndRecv

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 86 · prototype

```
void uba::NetworkBackend::GetTotalSendAndRecv(u64 & outSend,u64 & outRecv)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151650"></a>

## uba::NetworkBackend::Validate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 87 · prototype

```
void uba::NetworkBackend::Validate(Logger & logger,const Vector<void * > & connections,bool full)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151651"></a>

## uba::NetworkBackend::SendContext::SendContext

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 98 · function

```
uba::NetworkBackend::SendContext::SendContext(u8 sendFlags=0)
```

AST · строки 98–98

```
98 Инициализирует — : flags(sendFlags)
98 Записывает в *data значение 0
```

<a id="sym-1151652"></a>

## uba::NetworkBackend::SendContext::~SendContext

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 99 · function

```
uba::NetworkBackend::SendContext::~SendContext()
```

AST · строки 99–99

```
99 Пустое тело функции.
```

<a id="sym-1151653"></a>

## uba::HttpConnection::HttpConnection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 105 · prototype

```
uba::HttpConnection::HttpConnection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151654"></a>

## uba::HttpConnection::~HttpConnection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 106 · prototype

```
uba::HttpConnection::~HttpConnection()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151655"></a>

## uba::HttpConnection::Query

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 107 · prototype

```
bool uba::HttpConnection::Query(Logger & logger,const char * type,StringBufferBase & outResponse,u32 & outStatusCode,const char * host,const char * path,const char * header="",u32 timeoutMs=3000)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151656"></a>

## uba::HttpConnection::SetConnectTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 109 · prototype

```
void uba::HttpConnection::SetConnectTimeout(u32 timeOutMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151657"></a>

## uba::HttpConnection::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackend.h, строка 112 · prototype

```
bool uba::HttpConnection::Connect(Logger & logger,const char * host)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151658"></a>

## uba::NetworkBackendMemory::NetworkBackendMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 14 · prototype

```
uba::NetworkBackendMemory::NetworkBackendMemory(LogWriter & writer,const tchar * prefix=TC ("NetworkBackendMemory"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151659"></a>

## uba::NetworkBackendMemory::~NetworkBackendMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 15 · prototype

```
uba::NetworkBackendMemory::~NetworkBackendMemory()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151660"></a>

## uba::NetworkBackendMemory::Shutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 16 · prototype

```
void uba::NetworkBackendMemory::Shutdown(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151661"></a>

## uba::NetworkBackendMemory::Send

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 17 · prototype

```
bool uba::NetworkBackendMemory::Send(Logger & logger,void * connection,const void * data,u32 dataSize,SendContext & sendContext,const tchar * sendHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151662"></a>

## uba::NetworkBackendMemory::SetDataSentCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 18 · prototype

```
void uba::NetworkBackendMemory::SetDataSentCallback(void * connection,void * context,DataSentCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151663"></a>

## uba::NetworkBackendMemory::SetDataReceivedCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 19 · prototype

```
void uba::NetworkBackendMemory::SetDataReceivedCallback(void * connection,void * context,DataReceivedCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151664"></a>

## uba::NetworkBackendMemory::SetRecvCallbacks

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 20 · prototype

```
void uba::NetworkBackendMemory::SetRecvCallbacks(void * connection,void * context,u32 headerSize,RecvHeaderCallback * h,RecvBodyCallback * b,const tchar * recvHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151665"></a>

## uba::NetworkBackendMemory::SetRecvTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 21 · prototype

```
void uba::NetworkBackendMemory::SetRecvTimeout(void * connection,u32 timeoutMs,void * context,RecvTimeoutCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151666"></a>

## uba::NetworkBackendMemory::SetThreadedSend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 22 · prototype

```
void uba::NetworkBackendMemory::SetThreadedSend(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151667"></a>

## uba::NetworkBackendMemory::SetDisconnectCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 23 · prototype

```
void uba::NetworkBackendMemory::SetDisconnectCallback(void * connection,void * context,DisconnectCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151668"></a>

## uba::NetworkBackendMemory::SetAllowLessThanBodySize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 24 · prototype

```
void uba::NetworkBackendMemory::SetAllowLessThanBodySize(void * connection,bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151669"></a>

## uba::NetworkBackendMemory::SetPriority

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 25 · prototype

```
void uba::NetworkBackendMemory::SetPriority(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151670"></a>

## uba::NetworkBackendMemory::StartListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 27 · prototype

```
bool uba::NetworkBackendMemory::StartListen(Logger & logger,u16 port,const tchar * ip,const ListenConnectedFunc & connectedFunc,bool linger=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151671"></a>

## uba::NetworkBackendMemory::StopListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 28 · prototype

```
void uba::NetworkBackendMemory::StopListen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151672"></a>

## uba::NetworkBackendMemory::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 29 · prototype

```
bool uba::NetworkBackendMemory::Connect(Logger & logger,const tchar * ip,const ConnectedFunc & connectedFunc,u16 port=DefaultPort,bool * timedOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151673"></a>

## uba::NetworkBackendMemory::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 30 · prototype

```
bool uba::NetworkBackendMemory::Connect(Logger & logger,const sockaddr & remoteSocketAddr,const ConnectedFunc & connectedFunc,bool * timedOut=nullptr,const tchar * nameHint=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151674"></a>

## uba::NetworkBackendMemory::DeleteConnection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 31 · prototype

```
void uba::NetworkBackendMemory::DeleteConnection(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151675"></a>

## uba::NetworkBackendMemory::SetSendBufferSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 33 · prototype

```
void uba::NetworkBackendMemory::SetSendBufferSize(void * connection,u32 bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151676"></a>

## uba::NetworkBackendMemory::SetRecvBufferSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 34 · prototype

```
void uba::NetworkBackendMemory::SetRecvBufferSize(void * connection,u32 bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151677"></a>

## uba::NetworkBackendMemory::GetTotalSendAndRecv

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 36 · prototype

```
void uba::NetworkBackendMemory::GetTotalSendAndRecv(u64 & outSend,u64 & outRecv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151678"></a>

## uba::NetworkBackendMemory::Validate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendMemory.h, строка 37 · prototype

```
void uba::NetworkBackendMemory::Validate(Logger & logger,const Vector<void * > & connections,bool full)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151679"></a>

## uba::NetworkBackendQuic::NetworkBackendQuic

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 29 · prototype

```
uba::NetworkBackendQuic::NetworkBackendQuic(LogWriter & writer,const wchar_t * prefix=L"NetworkBackendQuic")
```

Реализация для этой записи пока не установлена.

<a id="sym-1151680"></a>

## uba::NetworkBackendQuic::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 30 · prototype

```
bool uba::NetworkBackendQuic::Init(const char * app)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151681"></a>

## uba::NetworkBackendQuic::~NetworkBackendQuic

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 31 · prototype

```
uba::NetworkBackendQuic::~NetworkBackendQuic()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151682"></a>

## uba::NetworkBackendQuic::Shutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 32 · prototype

```
void uba::NetworkBackendQuic::Shutdown(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151683"></a>

## uba::NetworkBackendQuic::Close

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 33 · prototype

```
void uba::NetworkBackendQuic::Close(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151684"></a>

## uba::NetworkBackendQuic::Send

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 34 · prototype

```
bool uba::NetworkBackendQuic::Send(Logger & logger,void * connection,const void * data,u32 dataSize,SendContext & sendContext,const tchar * sendHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151685"></a>

## uba::NetworkBackendQuic::SetDataSentCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 35 · prototype

```
void uba::NetworkBackendQuic::SetDataSentCallback(void * connection,void * context,DataSentCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151686"></a>

## uba::NetworkBackendQuic::SetRecvCallbacks

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 36 · prototype

```
void uba::NetworkBackendQuic::SetRecvCallbacks(void * connection,void * context,u32 headerSize,RecvHeaderCallback * h,RecvBodyCallback * b,const wchar_t * recvHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151687"></a>

## uba::NetworkBackendQuic::SetRecvTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 37 · prototype

```
void uba::NetworkBackendQuic::SetRecvTimeout(void * connection,u32 timeoutMs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151688"></a>

## uba::NetworkBackendQuic::SetThreadedSend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 38 · prototype

```
void uba::NetworkBackendQuic::SetThreadedSend(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151689"></a>

## uba::NetworkBackendQuic::SetDisconnectCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 39 · prototype

```
void uba::NetworkBackendQuic::SetDisconnectCallback(void * connection,void * context,DisconnectCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151690"></a>

## uba::NetworkBackendQuic::StartListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 41 · prototype

```
bool uba::NetworkBackendQuic::StartListen(Logger & logger,u16 port,const wchar_t * ip,const ListenConnectedFunc & connectedFunc,bool linger=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151691"></a>

## uba::NetworkBackendQuic::StopListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 42 · prototype

```
void uba::NetworkBackendQuic::StopListen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151692"></a>

## uba::NetworkBackendQuic::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 44 · prototype

```
bool uba::NetworkBackendQuic::Connect(Logger & logger,const wchar_t * ip,const ConnectedFunc & connectedFunc,u16 port=DefaultPort,bool * timedOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151693"></a>

## uba::NetworkBackendQuic::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 45 · prototype

```
bool uba::NetworkBackendQuic::Connect(Logger & logger,const sockaddr & remoteSocketAddr,const ConnectedFunc & connectedFunc,bool * timedOut=nullptr,const wchar_t * nameHint=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151694"></a>

## uba::NetworkBackendQuic::StreamCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 49 · prototype

```
QUIC_STATUS uba::NetworkBackendQuic::StreamCallback(Connection & connection,HQUIC streamHandle,QUIC_STREAM_EVENT * Event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151695"></a>

## uba::NetworkBackendQuic::Connection::Connection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 71 · prototype

```
uba::NetworkBackendQuic::Connection::Connection(NetworkBackendQuic & b,HQUIC ch)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151696"></a>

## uba::NetworkBackendQuic::Connection::AddRef

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 72 · prototype

```
void uba::NetworkBackendQuic::Connection::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151697"></a>

## uba::NetworkBackendQuic::Connection::Release

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 73 · prototype

```
void uba::NetworkBackendQuic::Connection::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151698"></a>

## uba::NetworkBackendQuic::ConnectionCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 97 · prototype

```
QUIC_STATUS uba::NetworkBackendQuic::ConnectionCallback(HQUIC Connection,QUIC_CONNECTION_EVENT * Event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151699"></a>

## uba::NetworkBackendQuic::ListenerCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 98 · prototype

```
QUIC_STATUS uba::NetworkBackendQuic::ListenerCallback(HQUIC Listener,QUIC_LISTENER_EVENT * Event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151700"></a>

## uba::NetworkBackendQuic::ListenerConnectionCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 99 · prototype

```
QUIC_STATUS uba::NetworkBackendQuic::ListenerConnectionCallback(HQUIC Connection,QUIC_CONNECTION_EVENT * Event)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151701"></a>

## uba::NetworkBackendQuic::StreamCreated

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 100 · prototype

```
void uba::NetworkBackendQuic::StreamCreated(HQUIC conn,HQUIC stream)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151702"></a>

## uba::NetworkBackendQuic::StreamShutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 101 · prototype

```
void uba::NetworkBackendQuic::StreamShutdown(Connection & conn,HQUIC streamHandle)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151703"></a>

## uba::NetworkBackendQuic::CloseConnection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 102 · prototype

```
void uba::NetworkBackendQuic::CloseConnection(HQUIC connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151704"></a>

## uba::NetworkBackendQuic::CloseConnection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 103 · prototype

```
void uba::NetworkBackendQuic::CloseConnection(Connection & connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151705"></a>

## uba::NetworkBackendQuic::InitNetworkSettings

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 104 · prototype

```
void uba::NetworkBackendQuic::InitNetworkSettings(QUIC_SETTINGS & Settings,bool isClient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151706"></a>

## uba::NetworkBackendQuic::LoadCredentials

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendQuic.h, строка 105 · prototype

```
bool uba::NetworkBackendQuic::LoadCredentials(bool isClient)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151707"></a>

## uba::NetworkBackendTcpCreateInfo::NetworkBackendTcpCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 18 · function

```
uba::NetworkBackendTcpCreateInfo::NetworkBackendTcpCreateInfo(LogWriter & w=g_consoleLogWriter)
```

AST · строки 18–18

```
18 Инициализирует — : logWriter(w)
18 Пустое тело функции.
```

<a id="sym-1151708"></a>

## uba::NetworkBackendTcpCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 28 · prototype

```
void uba::NetworkBackendTcpCreateInfo::Apply(const Config & config,const tchar * tableName=TC ("NetworkBackendTcp"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151709"></a>

## uba::NetworkBackendTcp::NetworkBackendTcp

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 36 · prototype

```
uba::NetworkBackendTcp::NetworkBackendTcp(const NetworkBackendTcpCreateInfo & info,const tchar * prefix=TC ("NetworkBackendTcp"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151710"></a>

## uba::NetworkBackendTcp::~NetworkBackendTcp

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 37 · prototype

```
uba::NetworkBackendTcp::~NetworkBackendTcp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151711"></a>

## uba::NetworkBackendTcp::Shutdown

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 38 · prototype

```
void uba::NetworkBackendTcp::Shutdown(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151712"></a>

## uba::NetworkBackendTcp::Send

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 39 · prototype

```
bool uba::NetworkBackendTcp::Send(Logger & logger,void * connection,const void * data,u32 dataSize,SendContext & sendContext,const tchar * sendHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151713"></a>

## uba::NetworkBackendTcp::SetRecvCallbacks

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 40 · prototype

```
void uba::NetworkBackendTcp::SetRecvCallbacks(void * connection,void * context,u32 headerSize,RecvHeaderCallback * h,RecvBodyCallback * b,const tchar * recvHint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151714"></a>

## uba::NetworkBackendTcp::SetRecvTimeout

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 41 · prototype

```
void uba::NetworkBackendTcp::SetRecvTimeout(void * connection,u32 timeoutMs,void * context,RecvTimeoutCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151715"></a>

## uba::NetworkBackendTcp::SetThreadedSend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 42 · prototype

```
void uba::NetworkBackendTcp::SetThreadedSend(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151716"></a>

## uba::NetworkBackendTcp::SetDisconnectCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 43 · prototype

```
void uba::NetworkBackendTcp::SetDisconnectCallback(void * connection,void * context,DisconnectCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151717"></a>

## uba::NetworkBackendTcp::SetAllowLessThanBodySize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 44 · prototype

```
void uba::NetworkBackendTcp::SetAllowLessThanBodySize(void * connection,bool allow)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151718"></a>

## uba::NetworkBackendTcp::SetPriority

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 45 · prototype

```
void uba::NetworkBackendTcp::SetPriority(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151719"></a>

## uba::NetworkBackendTcp::StartListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 47 · prototype

```
bool uba::NetworkBackendTcp::StartListen(Logger & logger,u16 port,const tchar * ip,const ListenConnectedFunc & connectedFunc,bool linger=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151720"></a>

## uba::NetworkBackendTcp::StopListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 48 · prototype

```
void uba::NetworkBackendTcp::StopListen()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151721"></a>

## uba::NetworkBackendTcp::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 49 · prototype

```
bool uba::NetworkBackendTcp::Connect(Logger & logger,const tchar * ip,const ConnectedFunc & connectedFunc,u16 port=DefaultPort,bool * timedOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151722"></a>

## uba::NetworkBackendTcp::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 50 · prototype

```
bool uba::NetworkBackendTcp::Connect(Logger & logger,const sockaddr & remoteSocketAddr,const ConnectedFunc & connectedFunc,bool * timedOut=nullptr,const tchar * nameHint=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151723"></a>

## uba::NetworkBackendTcp::DeleteConnection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 51 · prototype

```
void uba::NetworkBackendTcp::DeleteConnection(void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151724"></a>

## uba::NetworkBackendTcp::SetDataSentCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 53 · prototype

```
void uba::NetworkBackendTcp::SetDataSentCallback(void * connection,void * context,DataSentCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151725"></a>

## uba::NetworkBackendTcp::SetDataReceivedCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 54 · prototype

```
void uba::NetworkBackendTcp::SetDataReceivedCallback(void * connection,void * context,DataReceivedCallback * callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151726"></a>

## uba::NetworkBackendTcp::TraverseConnections

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 55 · prototype

```
void uba::NetworkBackendTcp::TraverseConnections(const Function<void (void *)> & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151727"></a>

## uba::NetworkBackendTcp::SetSendBufferSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 57 · prototype

```
void uba::NetworkBackendTcp::SetSendBufferSize(void * connection,u32 bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151728"></a>

## uba::NetworkBackendTcp::SetRecvBufferSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 58 · prototype

```
void uba::NetworkBackendTcp::SetRecvBufferSize(void * connection,u32 bytes)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151729"></a>

## uba::NetworkBackendTcp::GetTotalSendAndRecv

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 60 · prototype

```
void uba::NetworkBackendTcp::GetTotalSendAndRecv(u64 & outSend,u64 & outRecv)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151730"></a>

## uba::NetworkBackendTcp::Validate

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 61 · prototype

```
void uba::NetworkBackendTcp::Validate(Logger & logger,const Vector<void * > & connections,bool full)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151731"></a>

## uba::NetworkBackendTcp::CheckEnvironment

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 63 · prototype

```
bool uba::NetworkBackendTcp::CheckEnvironment(Logger & logger,bool printTips)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151732"></a>

## uba::NetworkBackendTcp::KillTcpHogs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 64 · prototype

```
bool uba::NetworkBackendTcp::KillTcpHogs(Logger & logger,u16 port)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151733"></a>

## uba::NetworkBackendTcp::EnsureInitialized

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 67 · prototype

```
bool uba::NetworkBackendTcp::EnsureInitialized(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151734"></a>

## uba::NetworkBackendTcp::ThreadListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 72 · prototype

```
bool uba::NetworkBackendTcp::ThreadListen(Logger & logger,ListenEntry & entry)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151735"></a>

## uba::NetworkBackendTcp::ThreadRecv

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 73 · prototype

```
void uba::NetworkBackendTcp::ThreadRecv(Connection & connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151736"></a>

## uba::NetworkBackendTcp::ThreadSend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 74 · prototype

```
void uba::NetworkBackendTcp::ThreadSend(Connection & connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151737"></a>

## uba::NetworkBackendTcp::HandleSendError

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 75 · prototype

```
bool uba::NetworkBackendTcp::HandleSendError(Connection & connection,Logger & logger,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151738"></a>

## uba::NetworkBackendTcp::SendSocket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 76 · prototype

```
bool uba::NetworkBackendTcp::SendSocket(Connection & connection,Logger & logger,const void * b,u64 bufferLen,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151739"></a>

## uba::NetworkBackendTcp::RecvSocket

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 77 · prototype

```
bool uba::NetworkBackendTcp::RecvSocket(Connection & connection,RecvCache & recvCache,void * b,u32 & bufferLen,const tchar * hint,bool isFirstCall,bool allowLess)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151740"></a>

## uba::NetworkBackendTcp::ThreadIocp

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 79 · prototype

```
void uba::NetworkBackendTcp::ThreadIocp()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151741"></a>

## uba::NetworkBackendTcp::PostIocpRead

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 80 · prototype

```
bool uba::NetworkBackendTcp::PostIocpRead(Connection & connection,u8 * data,u32 dataSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151742"></a>

## uba::NetworkBackendTcp::ThreadStatus

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 82 · prototype

```
void uba::NetworkBackendTcp::ThreadStatus(u32 statusUpdateSeconds)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151743"></a>

## uba::NetworkBackendTcp::PrintTcpStatistics

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkBackendTcp.h, строка 83 · prototype

```
void uba::NetworkBackendTcp::PrintTcpStatistics(Logger & logger,u32 statusUpdateSeconds,void * prevStats)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151744"></a>

## uba::NetworkClientCreateInfo::NetworkClientCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 24 · function

```
uba::NetworkClientCreateInfo::NetworkClientCreateInfo(LogWriter & w=g_consoleLogWriter)
```

AST · строки 24–24

```
24 Инициализирует — : logWriter(w)
24 Пустое тело функции.
```

<a id="sym-1151745"></a>

## uba::NetworkClientCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 36 · prototype

```
void uba::NetworkClientCreateInfo::Apply(Config & config,const tchar * tableName=TC ("NetworkClient"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151746"></a>

## uba::NetworkClient::NetworkClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 42 · prototype

```
uba::NetworkClient::NetworkClient(bool & outCtorSuccess,const NetworkClientCreateInfo & info={},const tchar * name=TC ("UbaClient"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151747"></a>

## uba::NetworkClient::~NetworkClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 43 · prototype

```
uba::NetworkClient::~NetworkClient()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151748"></a>

## uba::NetworkClient::Connect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 45 · prototype

```
bool uba::NetworkClient::Connect(NetworkBackend & backend,const tchar * ip,u16 port=DefaultPort,bool * timedOut=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151749"></a>

## uba::NetworkClient::Disconnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 46 · prototype

```
void uba::NetworkClient::Disconnect(bool flushWork=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151750"></a>

## uba::NetworkClient::StartListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 48 · prototype

```
bool uba::NetworkClient::StartListen(NetworkBackend & backend,u16 port=DefaultPort,const tchar * ip=TC ("0.0.0.0"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151751"></a>

## uba::NetworkClient::SetConnectionCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 49 · prototype

```
bool uba::NetworkClient::SetConnectionCount(u32 count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151752"></a>

## uba::NetworkClient::SendKeepAlive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 50 · prototype

```
bool uba::NetworkClient::SendKeepAlive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151753"></a>

## uba::NetworkClient::FetchConfig

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 52 · prototype

```
bool uba::NetworkClient::FetchConfig(Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151754"></a>

## uba::NetworkClient::IsConnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 54 · prototype

```
bool uba::NetworkClient::IsConnected(u32 waitTimeoutMs=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151755"></a>

## uba::NetworkClient::IsOrWasConnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 55 · prototype

```
bool uba::NetworkClient::IsOrWasConnected(u32 waitTimeoutMs=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151756"></a>

## uba::NetworkClient::ValidateNetwork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 57 · prototype

```
void uba::NetworkClient::ValidateNetwork(Logger & logger,bool full)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151757"></a>

## uba::NetworkClient::PrintSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 58 · prototype

```
void uba::NetworkClient::PrintSummary(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151758"></a>

## uba::NetworkClient::RegisterOnConnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 61 · prototype

```
void uba::NetworkClient::RegisterOnConnected(const OnConnectedFunction & function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151759"></a>

## uba::NetworkClient::RegisterOnDisconnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 64 · prototype

```
void uba::NetworkClient::RegisterOnDisconnected(const OnDisconnectedFunction & function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151760"></a>

## uba::NetworkClient::RegisterOnVersionMismatch

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 67 · prototype

```
void uba::NetworkClient::RegisterOnVersionMismatch(OnVersionMismatchFunction && function)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151761"></a>

## uba::NetworkClient::InvokeVersionMismatch

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 68 · prototype

```
void uba::NetworkClient::InvokeVersionMismatch(const CasKey & exeKey,const CasKey & dllKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151762"></a>

## uba::NetworkClient::GetMessageHeaderSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 70 · prototype

```
u64 uba::NetworkClient::GetMessageHeaderSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151763"></a>

## uba::NetworkClient::GetMessageMaxSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 71 · prototype

```
u64 uba::NetworkClient::GetMessageMaxSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151764"></a>

## uba::NetworkClient::GetMessageReceiveHeaderSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 72 · prototype

```
u64 uba::NetworkClient::GetMessageReceiveHeaderSize()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151765"></a>

## uba::NetworkClient::GetUid

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 73 · function

```
const Guid & uba::NetworkClient::GetUid()
```

Границы Ctags · строки 73–73

```
73 Возвращает m_uid
```

<a id="sym-1151766"></a>

## uba::NetworkClient::GetLogWriter

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 74 · function

```
LogWriter & uba::NetworkClient::GetLogWriter()
```

Границы Ctags · строки 74–74

```
74 Возвращает m_logWriter
```

<a id="sym-1151767"></a>

## uba::NetworkClient::GetConnectionCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 75 · function

```
u32 uba::NetworkClient::GetConnectionCount()
```

AST · строки 75–75

```
75 Возвращает m_connectionCount
```

<a id="sym-1151768"></a>

## uba::NetworkClient::GetTotalSentBytes

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 76 · function

```
u64 uba::NetworkClient::GetTotalSentBytes()
```

AST · строки 76–76

```
76 Возвращает m_sendBytes
```

<a id="sym-1151769"></a>

## uba::NetworkClient::GetTotalRecvBytes

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 77 · function

```
u64 uba::NetworkClient::GetTotalRecvBytes()
```

AST · строки 77–77

```
77 Возвращает m_recvBytes
```

<a id="sym-1151770"></a>

## uba::NetworkClient::GetFirstConnectionBackend

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 79 · prototype

```
NetworkBackend * uba::NetworkClient::GetFirstConnectionBackend()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151771"></a>

## uba::NetworkClient::TraverseConnections

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 80 · prototype

```
void uba::NetworkClient::TraverseConnections(const Function<void (NetworkBackend &,void *)> & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151772"></a>

## uba::NetworkClient::AddConnection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 85 · prototype

```
bool uba::NetworkClient::AddConnection(NetworkBackend & backend,void * backendConnection,bool * timedOut)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151773"></a>

## uba::NetworkClient::ConnectedCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 86 · prototype

```
bool uba::NetworkClient::ConnectedCallback(NetworkBackend & backend,void * backendConnection,const Guid & cryptoIV)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151774"></a>

## uba::NetworkClient::DisconnectCallback

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 87 · prototype

```
void uba::NetworkClient::DisconnectCallback(void * context,const Guid & connectionUid,void * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151775"></a>

## uba::NetworkClient::ReceiveResponseHeader

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 88 · prototype

```
bool uba::NetworkClient::ReceiveResponseHeader(void * context,const Guid & connectionUid,u8 * headerData,void * & outBodyContext,u8 * & outBodyData,u32 & outBodySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151776"></a>

## uba::NetworkClient::ReceiveResponseBody

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 89 · prototype

```
bool uba::NetworkClient::ReceiveResponseBody(void * context,bool recvError,u8 * headerData,void * bodyContext,u8 * bodyData,u32 bodySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151777"></a>

## uba::NetworkClient::OnDisconnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 90 · prototype

```
void uba::NetworkClient::OnDisconnected(Connection & connection,u32 reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151778"></a>

## uba::NetworkClient::Send

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 91 · prototype

```
bool uba::NetworkClient::Send(NetworkMessage & message,void * response,u32 responseCapacity,bool async)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151779"></a>

## uba::NetworkClient::SetGetPrefix

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 92 · prototype

```
const tchar * uba::NetworkClient::SetGetPrefix(const tchar * originalPrefix)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151780"></a>

## uba::NetworkClient::NetworkClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 144 · prototype

```
uba::NetworkClient::NetworkClient(const NetworkClient &)
```

Явное объявление · строки 144–144

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151781"></a>

## uba::NetworkClient::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkClient.h, строка 145 · prototype

```
NetworkClient & uba::NetworkClient::operator =(const NetworkClient &)
```

Явное объявление · строки 145–145

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1151782"></a>

## uba::NetworkMessage::NetworkMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 14 · prototype

```
uba::NetworkMessage::NetworkMessage(NetworkClient & client,u8 serviceId,u8 messageType,BinaryWriter & sendWriter,MessagePriority priority=NormalPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151783"></a>

## uba::NetworkMessage::NetworkMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 15 · function

```
uba::NetworkMessage::NetworkMessage()
```

AST · строки 15–15

```
15 Пустое тело функции.
```

<a id="sym-1151784"></a>

## uba::NetworkMessage::~NetworkMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 16 · prototype

```
uba::NetworkMessage::~NetworkMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151785"></a>

## uba::NetworkMessage::Init

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 18 · prototype

```
void uba::NetworkMessage::Init(NetworkClient & client,u8 serviceId,u8 messageType,BinaryWriter & sendWriter,MessagePriority priority=NormalPriority)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151786"></a>

## uba::NetworkMessage::Send

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 20 · prototype

```
bool uba::NetworkMessage::Send(BinaryReader & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151787"></a>

## uba::NetworkMessage::Send

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 21 · prototype

```
bool uba::NetworkMessage::Send(BinaryReader & response,Timer & outTimer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151788"></a>

## uba::NetworkMessage::Send

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 22 · prototype

```
bool uba::NetworkMessage::Send()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151789"></a>

## uba::NetworkMessage::Send

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 23 · prototype

```
bool uba::NetworkMessage::Send(Timer & outTimer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151790"></a>

## uba::NetworkMessage::SendAsync

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 26 · prototype

```
bool uba::NetworkMessage::SendAsync(BinaryReader & response,DoneFunc * func,void * userData)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151791"></a>

## uba::NetworkMessage::ProcessAsyncResults

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 27 · prototype

```
bool uba::NetworkMessage::ProcessAsyncResults(BinaryReader & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151792"></a>

## uba::NetworkMessage::GetError

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 29 · function

```
u32 uba::NetworkMessage::GetError() const
```

AST · строки 29–29

```
29 Возвращает m_error
```

<a id="sym-1151793"></a>

## uba::NetworkMessage::GetServiceId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 30 · prototype

```
u8 uba::NetworkMessage::GetServiceId()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151794"></a>

## uba::NetworkMessage::GetMessageType

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 31 · prototype

```
u8 uba::NetworkMessage::GetMessageType()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151795"></a>

## uba::NetworkMessage::Done

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 34 · prototype

```
void uba::NetworkMessage::Done(bool shouldLock=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151796"></a>

## uba::NetworkMessage::NetworkMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 50 · prototype

```
uba::NetworkMessage::NetworkMessage(const NetworkMessage &)
```

Явное объявление · строки 50–50

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151797"></a>

## uba::NetworkMessage::NetworkMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkMessage.h, строка 51 · prototype

```
uba::NetworkMessage::NetworkMessage(NetworkMessage &&)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151798"></a>

## uba::ConnectionInfo::GetUid

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 25 · prototype

```
const Guid & uba::ConnectionInfo::GetUid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151799"></a>

## uba::ConnectionInfo::GetId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 26 · prototype

```
u32 uba::ConnectionInfo::GetId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151800"></a>

## uba::ConnectionInfo::GetName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 27 · prototype

```
bool uba::ConnectionInfo::GetName(StringBufferBase & out) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151801"></a>

## uba::ConnectionInfo::GetCryptoUserData

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 28 · prototype

```
u64 uba::ConnectionInfo::GetCryptoUserData() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151802"></a>

## uba::ConnectionInfo::ShouldDisconnect

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 29 · prototype

```
bool uba::ConnectionInfo::ShouldDisconnect() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151803"></a>

## uba::ConnectionInfo::SetStorageVersion

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 31 · prototype

```
void uba::ConnectionInfo::SetStorageVersion(u32 version) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151804"></a>

## uba::ConnectionInfo::GetStorageVersion

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 32 · prototype

```
u32 uba::ConnectionInfo::GetStorageVersion() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151805"></a>

## uba::NetworkServerCreateInfo::NetworkServerCreateInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 39 · function

```
uba::NetworkServerCreateInfo::NetworkServerCreateInfo(LogWriter & w=g_consoleLogWriter)
```

AST · строки 39–39

```
39 Инициализирует — : logWriter(w)
39 Пустое тело функции.
```

<a id="sym-1151806"></a>

## uba::NetworkServerCreateInfo::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 41 · prototype

```
void uba::NetworkServerCreateInfo::Apply(Config & config,const tchar * tableName=TC ("NetworkServer"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151807"></a>

## uba::NetworkServer::NetworkServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 66 · prototype

```
uba::NetworkServer::NetworkServer(bool & outCtorSuccess,const NetworkServerCreateInfo & info={},const tchar * name=TC ("UbaServer"))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151808"></a>

## uba::NetworkServer::~NetworkServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 67 · prototype

```
uba::NetworkServer::~NetworkServer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151809"></a>

## uba::NetworkServer::StartListen

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 69 · prototype

```
bool uba::NetworkServer::StartListen(NetworkBackend & backend,u16 port=DefaultPort,const tchar * ip=TC ("0.0.0.0"),bool requiresCrypto=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151810"></a>

## uba::NetworkServer::DisallowNewClients

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 70 · prototype

```
void uba::NetworkServer::DisallowNewClients()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151811"></a>

## uba::NetworkServer::DisconnectClients

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 71 · prototype

```
void uba::NetworkServer::DisconnectClients()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151812"></a>

## uba::NetworkServer::ShutdownActiveConnections

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 72 · prototype

```
void uba::NetworkServer::ShutdownActiveConnections()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151813"></a>

## uba::NetworkServer::RegisterCryptoKey

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 74 · prototype

```
bool uba::NetworkServer::RegisterCryptoKey(const u8 * cryptoKey128,u64 expirationTime=~u64 (0),u64 cryptoUserData=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151814"></a>

## uba::NetworkServer::SetClientsConfig

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 75 · prototype

```
void uba::NetworkServer::SetClientsConfig(const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151815"></a>

## uba::NetworkServer::SetTrace

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 76 · prototype

```
void uba::NetworkServer::SetTrace(Trace * trace)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151816"></a>

## uba::NetworkServer::AddClient

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 78 · prototype

```
bool uba::NetworkServer::AddClient(NetworkBackend & backend,const tchar * ip,u16 port=DefaultPort,const u8 * cryptoKey128=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151817"></a>

## uba::NetworkServer::HasConnectInProgress

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 79 · prototype

```
bool uba::NetworkServer::HasConnectInProgress()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151818"></a>

## uba::NetworkServer::PrintSummary

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 81 · prototype

```
void uba::NetworkServer::PrintSummary(Logger & logger)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151819"></a>

## uba::NetworkServer::RegisterService

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 85 · prototype

```
void uba::NetworkServer::RegisterService(u8 serviceId,const WorkerFunction & function,TypeToNameFunction * typeToNameFunc=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151820"></a>

## uba::NetworkServer::UnregisterService

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 86 · prototype

```
void uba::NetworkServer::UnregisterService(u8 serviceId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151821"></a>

## uba::NetworkServer::RegisterOnClientConnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 89 · prototype

```
void uba::NetworkServer::RegisterOnClientConnected(u8 id,const OnConnectionFunction & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151822"></a>

## uba::NetworkServer::UnregisterOnClientConnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 90 · prototype

```
void uba::NetworkServer::UnregisterOnClientConnected(u8 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151823"></a>

## uba::NetworkServer::RegisterOnClientDisconnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 93 · prototype

```
void uba::NetworkServer::RegisterOnClientDisconnected(u8 id,const OnDisconnectFunction & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151824"></a>

## uba::NetworkServer::UnregisterOnClientDisconnected

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 94 · prototype

```
void uba::NetworkServer::UnregisterOnClientDisconnected(u8 id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151825"></a>

## uba::NetworkServer::AddWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 100 · prototype

```
void uba::NetworkServer::AddWork(WorkFunction && work,u32 count,const tchar * desc,const Color & color=ColorWork,WorkPriority priority=WorkPriority_Normal,Bottleneck * bottleneck=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151826"></a>

## uba::NetworkServer::DoWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 101 · prototype

```
void uba::NetworkServer::DoWork(u32 count=1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151827"></a>

## uba::NetworkServer::GetWorkerCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 102 · prototype

```
u32 uba::NetworkServer::GetWorkerCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151828"></a>

## uba::NetworkServer::FlushWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 103 · prototype

```
bool uba::NetworkServer::FlushWork(u32 timeoutMs=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151829"></a>

## uba::NetworkServer::GetLogger

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 112 · prototype

```
MutableLogger & uba::NetworkServer::GetLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151830"></a>

## uba::NetworkServer::GetTotalSentBytes

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 113 · prototype

```
u64 uba::NetworkServer::GetTotalSentBytes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151831"></a>

## uba::NetworkServer::GetTotalRecvBytes

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 114 · prototype

```
u64 uba::NetworkServer::GetTotalRecvBytes()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151832"></a>

## uba::NetworkServer::GetTotalSentTimer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 115 · prototype

```
Timer & uba::NetworkServer::GetTotalSentTimer()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151833"></a>

## uba::NetworkServer::GetClientCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 116 · prototype

```
u32 uba::NetworkServer::GetClientCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151834"></a>

## uba::NetworkServer::GetConnectionCount

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 117 · prototype

```
u32 uba::NetworkServer::GetConnectionCount()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151835"></a>

## uba::NetworkServer::GetClientStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 118 · prototype

```
void uba::NetworkServer::GetClientStats(ClientStats & out,u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151836"></a>

## uba::NetworkServer::IsConnectedSlow

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 119 · prototype

```
bool uba::NetworkServer::IsConnectedSlow(u32 clientId)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151837"></a>

## uba::NetworkServer::ResetTotalStats

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 120 · prototype

```
void uba::NetworkServer::ResetTotalStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151838"></a>

## uba::NetworkServer::DoAdditionalWork

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 122 · prototype

```
bool uba::NetworkServer::DoAdditionalWork()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151839"></a>

## uba::NetworkServer::SendResponse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 124 · prototype

```
bool uba::NetworkServer::SendResponse(const MessageInfo & info,const u8 * body,u32 bodySize)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151840"></a>

## uba::NetworkServer::SendKeepAlive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 125 · prototype

```
bool uba::NetworkServer::SendKeepAlive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151841"></a>

## uba::NetworkServer::RemoveDisconnectedConnections

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 127 · prototype

```
void uba::NetworkServer::RemoveDisconnectedConnections()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151842"></a>

## uba::NetworkServer::PopWorker

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 135 · prototype

```
Worker * uba::NetworkServer::PopWorker()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151843"></a>

## uba::NetworkServer::PopWorkerNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 136 · prototype

```
Worker * uba::NetworkServer::PopWorkerNoLock()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151844"></a>

## uba::NetworkServer::PushWorker

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 137 · prototype

```
void uba::NetworkServer::PushWorker(Worker * worker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151845"></a>

## uba::NetworkServer::PushWorkerNoLock

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 138 · prototype

```
void uba::NetworkServer::PushWorkerNoLock(Worker * worker)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151846"></a>

## uba::NetworkServer::FlushWorkers

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 139 · prototype

```
void uba::NetworkServer::FlushWorkers()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151847"></a>

## uba::NetworkServer::HandleSystemMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 141 · prototype

```
bool uba::NetworkServer::HandleSystemMessage(const ConnectionInfo & connectionInfo,u8 messageType,BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151848"></a>

## uba::NetworkServer::AddConnection

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 142 · prototype

```
bool uba::NetworkServer::AddConnection(NetworkBackend & backend,void * backendConnection,const sockaddr & remoteSocketAddr,bool requiresCrypto,CryptoKey cryptoKey)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151849"></a>

## uba::NetworkServer::NetworkServer

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 220 · prototype

```
uba::NetworkServer::NetworkServer(const NetworkServer &)
```

Явное объявление · строки 220–220

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151850"></a>

## uba::NetworkServer::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaNetworkServer.h, строка 221 · prototype

```
void uba::NetworkServer::operator =(const NetworkServer &)
```

Явное объявление · строки 221–221

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1151851"></a>

## uba::ObjectFile::OpenAndParse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 46 · prototype

```
ObjectFile * uba::ObjectFile::OpenAndParse(Logger & logger,ObjectFileParseMode parseMode,const tchar * fileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151852"></a>

## uba::ObjectFile::Parse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 47 · prototype

```
ObjectFile * uba::ObjectFile::Parse(Logger & logger,ObjectFileParseMode parseMode,u8 * data,u64 dataSize,const tchar * hint)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151853"></a>

## uba::ObjectFile::CopyMemoryAndClose

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 49 · prototype

```
bool uba::ObjectFile::CopyMemoryAndClose()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151854"></a>

## uba::ObjectFile::WriteImportsAndExports

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 50 · prototype

```
bool uba::ObjectFile::WriteImportsAndExports(Logger & logger,MemoryBlock & memoryBlock,bool verbose,u8 version=SymbolFileVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151855"></a>

## uba::ObjectFile::WriteImportsAndExports

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 51 · prototype

```
bool uba::ObjectFile::WriteImportsAndExports(Logger & logger,const tchar * exportsFilename,bool verbose,u8 version=SymbolFileVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151856"></a>

## uba::ObjectFile::WriteImportsAndExports

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 52 · prototype

```
bool uba::ObjectFile::WriteImportsAndExports(Logger & logger,const WriteFunc & write,bool verbose,u8 version=SymbolFileVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151857"></a>

## uba::ObjectFile::GetLibName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 54 · prototype

```
const char * uba::ObjectFile::GetLibName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151858"></a>

## uba::ObjectFile::GetFileName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 56 · prototype

```
const tchar * uba::ObjectFile::GetFileName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151859"></a>

## uba::ObjectFile::GetImports

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 57 · prototype

```
const UnorderedSymbols & uba::ObjectFile::GetImports() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151860"></a>

## uba::ObjectFile::GetExports

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 58 · prototype

```
const UnorderedExports & uba::ObjectFile::GetExports() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151861"></a>

## uba::ObjectFile::GetExplicitExports

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 59 · prototype

```
const UnorderedExports & uba::ObjectFile::GetExplicitExports() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151862"></a>

## uba::ObjectFile::GetPotentialDuplicates

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 60 · prototype

```
const UnorderedSymbols & uba::ObjectFile::GetPotentialDuplicates() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151863"></a>

## uba::ObjectFile::CreateExtraFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 62 · prototype

```
bool uba::ObjectFile::CreateExtraFile(Logger & logger,const StringView & extraObjFilename,const StringView & moduleName,const StringView & platform,const AllExternalImports & allExternalImports,const AllInternalImports & allInternalImports,const AllExports & allExports,const AllExports & allExplicitExports,const ExtraExports & extraExports,bool includeExportsInFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151864"></a>

## uba::ObjectFile::~ObjectFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 64 · prototype

```
uba::ObjectFile::~ObjectFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151865"></a>

## uba::ObjectFile::RemoveExportedSymbol

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 66 · prototype

```
void uba::ObjectFile::RemoveExportedSymbol(const char * symbol)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151866"></a>

## uba::ObjectFile::GetData

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 67 · function

```
u8 * uba::ObjectFile::GetData()
```

AST · строки 67–67

```
67 Возвращает m_data
```

<a id="sym-1151867"></a>

## uba::ObjectFile::GetDataSize

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 68 · function

```
u64 uba::ObjectFile::GetDataSize()
```

AST · строки 68–68

```
68 Возвращает m_dataSize
```

<a id="sym-1151868"></a>

## uba::ObjectFile::Parse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 71 · prototype

```
bool uba::ObjectFile::Parse(Logger & logger,ObjectFileParseMode parseMode,const tchar * hint)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151869"></a>

## uba::ObjectFile::CreateVersionScript

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 73 · prototype

```
bool uba::ObjectFile::CreateVersionScript(Logger & logger,MemoryBlock & memoryBlock,const AllExternalImports & allExternalImports,const AllInternalImports & allInternalImports,const AllExports & allExports,const ExtraExports & extraExports,bool includeExportsInFile,bool isDynList)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151870"></a>

## uba::ObjectFile::CreateEmdFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 74 · prototype

```
bool uba::ObjectFile::CreateEmdFile(Logger & logger,MemoryBlock & memoryBlock,const StringView & moduleName,const AllExternalImports & allExternalImports,const AllInternalImports & allInternalImports,const AllExports & allExports,bool includeExportsInFile)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151871"></a>

## uba::ObjectFile::CreateExportedSymbolsList

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 75 · prototype

```
bool uba::ObjectFile::CreateExportedSymbolsList(Logger & logger,MemoryBlock & memoryBlock,const AllExternalImports & allExternalImports,const AllInternalImports & allInternalImports,const AllExports & allExports,const ExtraExports & extraExports)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151872"></a>

## uba::ObjectFile::AnsiStringView::operator []

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 94 · function

```
char uba::ObjectFile::AnsiStringView::operator [](u64 pos) const
```

Возвращает результат индексирования strBegin значением pos. Проверка допустимости индекса внутри оператора [] зависит от типа strBegin.

AST · строки 94–97

```
96 Возвращает strBegin[pos]
```

<a id="sym-1151873"></a>

## uba::ObjectFile::AnsiStringView::Length

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 99 · function

```
u32 uba::ObjectFile::AnsiStringView::Length() const
```

Возвращает результат u32 с аргументами strEnd - strBegin. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 99–102

```
101 Возвращает u32(strEnd - strBegin)
```

<a id="sym-1151874"></a>

## uba::ObjectFile::AnsiStringView::StartsWith

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 104 · function

```
bool uba::ObjectFile::AnsiStringView::StartsWith(const char * str,u32 strLen) const
```

AST · строки 104–109

```
106 Если (strLen > Length())
107   Возвращает false
108 Возвращает memcmp(strBegin, str, strLen) == 0
```

<a id="sym-1151875"></a>

## uba::ObjectFile::AnsiStringView::Contains

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 111 · function

```
bool uba::ObjectFile::AnsiStringView::Contains(const char * str,u32 strLen) const
```

AST · строки 111–122

```
113 Объявляет — const char* it = strBegin;
114 Объявляет — const char* itEnd = strEnd - strLen + 1;
115 Цикл с условием — while (it < itEnd)
117   Если (memcmp(it, str, strLen) == 0)
118     Возвращает true
119   Операция — ++it
121 Возвращает false
```

<a id="sym-1151876"></a>

## uba::ObjectFile::AnsiStringView::Equals

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 124 · function

```
bool uba::ObjectFile::AnsiStringView::Equals(const char * str,u32 strLen) const
```

AST · строки 124–129

```
126 Если (strLen != Length())
127   Возвращает false
128 Возвращает memcmp(strBegin, str, strLen) == 0
```

<a id="sym-1151877"></a>

## uba::ObjectFile::AnsiStringView::ToString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 131 · function

```
std::string uba::ObjectFile::AnsiStringView::ToString() const
```

Возвращает результат std::string с аргументами strBegin, strEnd. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 131–134

```
133 Возвращает std::string(strBegin, strEnd)
```

<a id="sym-1151878"></a>

## uba::ObjectFile::AnsiStringView::ToString

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 136 · function

```
std::string & uba::ObjectFile::AnsiStringView::ToString(std::string & out) const
```

Границы Ctags · строки 136–140

```
138 Вызывает out.assign(strBegin, strEnd)
139 Возвращает out
```

<a id="sym-1151879"></a>

## uba::ObjectFile::AnsiStringView::Skip

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 142 · function

```
AnsiStringView uba::ObjectFile::AnsiStringView::Skip(u64 count) const
```

AST · строки 142–142

```
142 Возвращает { strBegin + count, strEnd }
```

<a id="sym-1151880"></a>

## uba::ObjectFile::AnsiStringView::AnsiStringView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 144 · function

```
uba::ObjectFile::AnsiStringView::AnsiStringView(const char * b,const char * e)
```

AST · строки 144–144

```
144 Инициализирует — : strBegin(b), strEnd(e)
144 Пустое тело функции.
```

<a id="sym-1151881"></a>

## uba::ObjectFile::AnsiStringView::AnsiStringView

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 145 · function

```
uba::ObjectFile::AnsiStringView::AnsiStringView(const std::string & s)
```

AST · строки 145–145

```
145 Инициализирует — : strBegin(s.data()), strEnd(strBegin + s.size())
145 Пустое тело функции.
```

<a id="sym-1151882"></a>

## uba::SymbolFile::ParseFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaObjectFile.h, строка 156 · prototype

```
bool uba::SymbolFile::ParseFile(Logger & logger,const tchar * filename)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151883"></a>

## uba::Process::GetStartInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 17 · prototype

```
const ProcessStartInfo & uba::Process::GetStartInfo() const
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151884"></a>

## uba::Process::GetId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 18 · function

```
u32 uba::Process::GetId()
```

AST · строки 18–18

```
18 Вызывает UBA_ASSERT(false)
18 Возвращает 0
```

<a id="sym-1151885"></a>

## uba::Process::GetExitCode

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 19 · function

```
u32 uba::Process::GetExitCode()
```

AST · строки 19–19

```
19 Вызывает UBA_ASSERT(false)
19 Возвращает ~0u
```

<a id="sym-1151886"></a>

## uba::Process::HasExited

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 20 · function

```
bool uba::Process::HasExited()
```

AST · строки 20–20

```
20 Вызывает UBA_ASSERT(false)
20 Возвращает false
```

<a id="sym-1151887"></a>

## uba::Process::WaitForExit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 21 · function

```
bool uba::Process::WaitForExit(u32 millisecondsTimeout)
```

AST · строки 21–21

```
21 Вызывает UBA_ASSERT(false)
21 Возвращает false
```

<a id="sym-1151888"></a>

## uba::Process::GetTotalProcessorTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 22 · function

```
u64 uba::Process::GetTotalProcessorTime() const
```

AST · строки 22–22

```
22 Вызывает UBA_ASSERT(false)
22 Возвращает 0
```

<a id="sym-1151889"></a>

## uba::Process::GetTotalWallTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 23 · function

```
u64 uba::Process::GetTotalWallTime() const
```

AST · строки 23–23

```
23 Вызывает UBA_ASSERT(false)
23 Возвращает 0
```

<a id="sym-1151890"></a>

## uba::Process::GetPeakMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 24 · function

```
u64 uba::Process::GetPeakMemory() const
```

AST · строки 24–24

```
24 Вызывает UBA_ASSERT(false)
24 Возвращает 0
```

<a id="sym-1151891"></a>

## uba::Process::GetLogLines

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 25 · prototype

```
const Vector<ProcessLogLine> & uba::Process::GetLogLines() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151892"></a>

## uba::Process::GetTrackedInputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 26 · prototype

```
const Vector<u8> & uba::Process::GetTrackedInputs() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151893"></a>

## uba::Process::GetTrackedOutputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 27 · prototype

```
const Vector<u8> & uba::Process::GetTrackedOutputs() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1151894"></a>

## uba::Process::Cancel

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 28 · function

```
bool uba::Process::Cancel()
```

AST · строки 28–28

```
28 Вызывает UBA_ASSERT(false)
28 Возвращает false
```

<a id="sym-1151895"></a>

## uba::Process::IsCalledFromThis

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 29 · function

```
bool uba::Process::IsCalledFromThis() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 29–29

```
29 Возвращает false
```

<a id="sym-1151896"></a>

## uba::Process::GetExecutingHost

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 30 · function

```
const tchar * uba::Process::GetExecutingHost() const
```

AST · строки 30–30

```
30 Вызывает UBA_ASSERT(false)
30 Возвращает nullptr
```

<a id="sym-1151897"></a>

## uba::Process::IsRemote

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 31 · function

```
bool uba::Process::IsRemote() const
```

AST · строки 31–31

```
31 Вызывает UBA_ASSERT(false)
31 Возвращает false
```

<a id="sym-1151898"></a>

## uba::Process::GetExecutionType

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 32 · function

```
ProcessExecutionType uba::Process::GetExecutionType() const
```

AST · строки 32–32

```
32 Вызывает UBA_ASSERT(false)
32 Возвращает ProcessExecutionType_Native
```

<a id="sym-1151899"></a>

## uba::Process::IsChild

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 33 · function

```
bool uba::Process::IsChild()
```

AST · строки 33–33

```
33 Вызывает UBA_ASSERT(false)
33 Возвращает false
```

<a id="sym-1151900"></a>

## uba::Process::IsArm

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 34 · function

```
bool uba::Process::IsArm()
```

AST · строки 34–34

```
34 Вызывает UBA_ASSERT(false)
34 Возвращает false
```

<a id="sym-1151901"></a>

## uba::Process::TraverseOutputFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 35 · function

```
void uba::Process::TraverseOutputFiles(const Function<void (StringView file)> & func)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-1151902"></a>

## uba::Process::AddRef

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 38 · prototype

```
void uba::Process::AddRef()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151903"></a>

## uba::Process::Release

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 39 · prototype

```
void uba::Process::Release()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151904"></a>

## uba::Process::~Process

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 40 · function

```
uba::Process::~Process()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-1151905"></a>

## uba::ProcessImpl::GetStartInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 49 · function

```
const ProcessStartInfo & uba::ProcessImpl::GetStartInfo() const
```

Границы Ctags · строки 49–49

```
49 Возвращает m_startInfo
```

<a id="sym-1151906"></a>

## uba::ProcessImpl::GetId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 50 · function

```
u32 uba::ProcessImpl::GetId()
```

AST · строки 50–50

```
50 Возвращает m_id
```

<a id="sym-1151907"></a>

## uba::ProcessImpl::GetExitCode

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 51 · function

```
u32 uba::ProcessImpl::GetExitCode()
```

AST · строки 51–51

```
51 Возвращает m_exitCode
```

<a id="sym-1151908"></a>

## uba::ProcessImpl::HasExited

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 52 · function

```
bool uba::ProcessImpl::HasExited()
```

AST · строки 52–52

```
52 Возвращает m_hasExited
```

<a id="sym-1151909"></a>

## uba::ProcessImpl::WaitForExit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 53 · prototype

```
bool uba::ProcessImpl::WaitForExit(u32 millisecondsTimeout)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151910"></a>

## uba::ProcessImpl::GetTotalProcessorTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 54 · prototype

```
u64 uba::ProcessImpl::GetTotalProcessorTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151911"></a>

## uba::ProcessImpl::GetTotalWallTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 55 · prototype

```
u64 uba::ProcessImpl::GetTotalWallTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151912"></a>

## uba::ProcessImpl::GetPeakMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 56 · prototype

```
u64 uba::ProcessImpl::GetPeakMemory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151913"></a>

## uba::ProcessImpl::GetLogLines

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 57 · function

```
const Vector<ProcessLogLine> & uba::ProcessImpl::GetLogLines() const
```

Границы Ctags · строки 57–57

```
57 Возвращает m_logLines
```

<a id="sym-1151914"></a>

## uba::ProcessImpl::GetTrackedInputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 58 · function

```
const Vector<u8> & uba::ProcessImpl::GetTrackedInputs() const
```

Границы Ctags · строки 58–58

```
58 Возвращает m_trackedInputs
```

<a id="sym-1151915"></a>

## uba::ProcessImpl::GetTrackedOutputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 59 · function

```
const Vector<u8> & uba::ProcessImpl::GetTrackedOutputs() const
```

Границы Ctags · строки 59–59

```
59 Возвращает m_trackedOutputs
```

<a id="sym-1151916"></a>

## uba::ProcessImpl::Cancel

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 60 · prototype

```
bool uba::ProcessImpl::Cancel()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151917"></a>

## uba::ProcessImpl::IsCalledFromThis

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 61 · prototype

```
bool uba::ProcessImpl::IsCalledFromThis() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151918"></a>

## uba::ProcessImpl::GetExecutingHost

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 62 · function

```
const tchar * uba::ProcessImpl::GetExecutingHost() const
```

Возвращает результат TC с аргументами "". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 62–62

```
62 Возвращает TC("")
```

<a id="sym-1151919"></a>

## uba::ProcessImpl::IsRemote

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 63 · function

```
bool uba::ProcessImpl::IsRemote() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 63–63

```
63 Возвращает false
```

<a id="sym-1151920"></a>

## uba::ProcessImpl::GetExecutionType

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 64 · function

```
ProcessExecutionType uba::ProcessImpl::GetExecutionType() const
```

Выбирает возвращаемое выражение по условию m_detourEnabled. При истинном условии вычисляется ProcessExecutionType_Local, при ложном — ProcessExecutionType_Native.

AST · строки 64–64

```
64 Возвращает m_detourEnabled ? ProcessExecutionType_Local : ProcessExecutionType_Native
```

<a id="sym-1151921"></a>

## uba::ProcessImpl::IsChild

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 65 · function

```
bool uba::ProcessImpl::IsChild()
```

Результат определяет оператор != для левого операнда m_parentProcess и правого операнда nullptr.

AST · строки 65–65

```
65 Возвращает m_parentProcess != nullptr
```

<a id="sym-1151922"></a>

## uba::ProcessImpl::IsArm

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 66 · function

```
bool uba::ProcessImpl::IsArm()
```

AST · строки 66–66

```
66 Возвращает m_isArmBinary
```

<a id="sym-1151923"></a>

## uba::ProcessImpl::TraverseOutputFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 67 · prototype

```
void uba::ProcessImpl::TraverseOutputFiles(const Function<void (StringView file)> & func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151924"></a>

## uba::ProcessImpl::ProcessImpl

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 69 · prototype

```
uba::ProcessImpl::ProcessImpl(Session & session,u32 id,ProcessImpl * parent,bool detourEnabled)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151925"></a>

## uba::ProcessImpl::~ProcessImpl

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 70 · prototype

```
uba::ProcessImpl::~ProcessImpl()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151926"></a>

## uba::ProcessImpl::Start

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 74 · prototype

```
bool uba::ProcessImpl::Start(const ProcessStartInfo & startInfo,bool runningRemote,Vector<tchar> & environment,bool async,void * userDataOverride)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151927"></a>

## uba::ProcessImpl::IsActive

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 76 · prototype

```
bool uba::ProcessImpl::IsActive()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151928"></a>

## uba::ProcessImpl::IsCancelled

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 77 · prototype

```
bool uba::ProcessImpl::IsCancelled()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151929"></a>

## uba::ProcessImpl::HasFailedMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 78 · prototype

```
bool uba::ProcessImpl::HasFailedMessage()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151930"></a>

## uba::ProcessImpl::WaitForRead

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 80 · prototype

```
bool uba::ProcessImpl::WaitForRead()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151931"></a>

## uba::ProcessImpl::SetWritten

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 81 · prototype

```
void uba::ProcessImpl::SetWritten()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151932"></a>

## uba::ProcessImpl::ThreadRun

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 83 · prototype

```
void uba::ProcessImpl::ThreadRun(Vector<tchar> & environment)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151933"></a>

## uba::ProcessImpl::ThreadExit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 84 · prototype

```
void uba::ProcessImpl::ThreadExit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151934"></a>

## uba::ProcessImpl::HandleMessage

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 86 · prototype

```
bool uba::ProcessImpl::HandleMessage(BinaryReader & reader,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151935"></a>

## uba::ProcessImpl::HandleSpecialApplication

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 87 · prototype

```
bool uba::ProcessImpl::HandleSpecialApplication()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151936"></a>

## uba::ProcessImpl::HandleGetWrittenFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 88 · prototype

```
bool uba::ProcessImpl::HandleGetWrittenFiles(bool isInit,BinaryWriter & writer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151937"></a>

## uba::ProcessImpl::CallSession

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 89 · prototype

```
void uba::ProcessImpl::CallSession(MessageType type,bool success)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151938"></a>

## uba::ProcessImpl::WriteCreateProcessResponse

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 94 · prototype

```
UBA_PROCESS_MESSAGES bool uba::ProcessImpl::WriteCreateProcessResponse(ProcessHandle h,BinaryWriter & writer,bool isChild)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151939"></a>

## uba::ProcessImpl::LogLine

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 96 · prototype

```
void uba::ProcessImpl::LogLine(bool printInSession,TString && line,LogEntryType logType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151940"></a>

## uba::ProcessImpl::CreateTempFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 97 · prototype

```
bool uba::ProcessImpl::CreateTempFile(BinaryReader & reader,ProcHandle nativeProcessHandle,const tchar * application)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151941"></a>

## uba::ProcessImpl::OpenTempFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 98 · prototype

```
bool uba::ProcessImpl::OpenTempFile(BinaryReader & reader,BinaryWriter & writer,const tchar * application)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151942"></a>

## uba::ProcessImpl::WriteFilesToDisk

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 99 · prototype

```
bool uba::ProcessImpl::WriteFilesToDisk()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151943"></a>

## uba::ProcessImpl::CleanupWrittenFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 100 · prototype

```
void uba::ProcessImpl::CleanupWrittenFiles()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151944"></a>

## uba::ProcessImpl::InternalGetChildLogFile

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 102 · prototype

```
const tchar * uba::ProcessImpl::InternalGetChildLogFile(StringBufferBase & temp)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151945"></a>

## uba::ProcessImpl::PollStdPipes

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 105 · prototype

```
bool uba::ProcessImpl::PollStdPipes(PipeReader & outReader,PipeReader & errReader,int timeoutMs=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151946"></a>

## uba::ProcessImpl::InternalCreateProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 108 · prototype

```
u32 uba::ProcessImpl::InternalCreateProcess(Vector<tchar> & environment,FileMappingHandle communicationHandle,u64 communicationOffset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151947"></a>

## uba::ProcessImpl::InternalExitProcess

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 109 · prototype

```
u32 uba::ProcessImpl::InternalExitProcess(bool cancel)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151948"></a>

## uba::ProcessImpl::InternalLogLine

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 110 · prototype

```
void uba::ProcessImpl::InternalLogLine(bool printInSession,TString && line,LogEntryType logType)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151949"></a>

## uba::ProcessImpl::InternalDestroyEvents

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 111 · prototype

```
void uba::ProcessImpl::InternalDestroyEvents()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151950"></a>

## uba::ProcessImpl::WaitForParent

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 112 · prototype

```
void uba::ProcessImpl::WaitForParent()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151951"></a>

## uba::ProcessImpl::WaitForChildrenExit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 113 · prototype

```
void uba::ProcessImpl::WaitForChildrenExit()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151952"></a>

## uba::ProcessImpl::CancelWithError

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 114 · prototype

```
bool uba::ProcessImpl::CancelWithError(bool dummy=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151953"></a>

## uba::ProcessImpl::CallExitedFunc

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 115 · prototype

```
void uba::ProcessImpl::CallExitedFunc()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151954"></a>

## uba::ProcessImpl::ProcessImpl

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 218 · prototype

```
uba::ProcessImpl::ProcessImpl(const ProcessImpl &)
```

Явное объявление · строки 218–218

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1151955"></a>

## uba::ProcessImpl::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcess.h, строка 219 · prototype

```
void uba::ProcessImpl::operator =(const ProcessImpl &)
```

Явное объявление · строки 219–219

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1151956"></a>

## uba::ProcessHandle::IsValid

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 38 · prototype

```
bool uba::ProcessHandle::IsValid() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151957"></a>

## uba::ProcessHandle::GetStartInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 39 · prototype

```
const ProcessStartInfo & uba::ProcessHandle::GetStartInfo() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151958"></a>

## uba::ProcessHandle::GetId

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 40 · prototype

```
u32 uba::ProcessHandle::GetId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151959"></a>

## uba::ProcessHandle::GetExitCode

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 41 · prototype

```
u32 uba::ProcessHandle::GetExitCode() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151960"></a>

## uba::ProcessHandle::HasExited

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 42 · prototype

```
bool uba::ProcessHandle::HasExited() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151961"></a>

## uba::ProcessHandle::WaitForExit

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 43 · prototype

```
bool uba::ProcessHandle::WaitForExit(u32 millisecondsTimeout) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151962"></a>

## uba::ProcessHandle::GetLogLines

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 44 · prototype

```
const Vector<ProcessLogLine> & uba::ProcessHandle::GetLogLines() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151963"></a>

## uba::ProcessHandle::GetTrackedInputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 45 · prototype

```
const Vector<u8> & uba::ProcessHandle::GetTrackedInputs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151964"></a>

## uba::ProcessHandle::GetTrackedOutputs

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 46 · prototype

```
const Vector<u8> & uba::ProcessHandle::GetTrackedOutputs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151965"></a>

## uba::ProcessHandle::GetTotalProcessorTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 47 · prototype

```
u64 uba::ProcessHandle::GetTotalProcessorTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151966"></a>

## uba::ProcessHandle::GetTotalWallTime

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 48 · prototype

```
u64 uba::ProcessHandle::GetTotalWallTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151967"></a>

## uba::ProcessHandle::GetPeakMemory

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 49 · prototype

```
u64 uba::ProcessHandle::GetPeakMemory() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151968"></a>

## uba::ProcessHandle::Cancel

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 50 · prototype

```
bool uba::ProcessHandle::Cancel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151969"></a>

## uba::ProcessHandle::GetExecutingHost

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 51 · prototype

```
const tchar * uba::ProcessHandle::GetExecutingHost() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151970"></a>

## uba::ProcessHandle::IsRemote

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 52 · prototype

```
bool uba::ProcessHandle::IsRemote() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151971"></a>

## uba::ProcessHandle::GetExecutionType

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 53 · prototype

```
ProcessExecutionType uba::ProcessHandle::GetExecutionType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151972"></a>

## uba::ProcessHandle::TraverseOutputFiles

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 55 · prototype

```
void uba::ProcessHandle::TraverseOutputFiles(const Function<void (StringView file)> & func) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151973"></a>

## uba::ProcessHandle::ProcessHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 57 · prototype

```
uba::ProcessHandle::ProcessHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151974"></a>

## uba::ProcessHandle::ProcessHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 58 · prototype

```
uba::ProcessHandle::ProcessHandle(const ProcessHandle & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151975"></a>

## uba::ProcessHandle::ProcessHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 59 · prototype

```
uba::ProcessHandle::ProcessHandle(ProcessHandle && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151976"></a>

## uba::ProcessHandle::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 60 · prototype

```
ProcessHandle & uba::ProcessHandle::operator =(const ProcessHandle & o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151977"></a>

## uba::ProcessHandle::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 61 · prototype

```
ProcessHandle & uba::ProcessHandle::operator =(ProcessHandle && o)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151978"></a>

## uba::ProcessHandle::~ProcessHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 62 · prototype

```
uba::ProcessHandle::~ProcessHandle()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151979"></a>

## uba::ProcessHandle::operator ==

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 63 · function

```
bool uba::ProcessHandle::operator ==(const ProcessHandle & o) const
```

Результат определяет оператор == для левого операнда m_process и правого операнда o.m_process.

AST · строки 63–63

```
63 Возвращает m_process == o.m_process
```

<a id="sym-1151980"></a>

## uba::ProcessHandle::GetHash

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 64 · function

```
u64 uba::ProcessHandle::GetHash() const
```

Возвращает результат u64 с аргументами m_process. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 64–64

```
64 Возвращает u64(m_process)
```

<a id="sym-1151981"></a>

## uba::ProcessHandle::ProcessHandle

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessHandle.h, строка 66 · prototype

```
uba::ProcessHandle::ProcessHandle(Process * process)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151982"></a>

## uba::ProcessStartInfo::ProcessStartInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfo.h, строка 17 · prototype

```
UBA_API uba::ProcessStartInfo::ProcessStartInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151983"></a>

## uba::ProcessStartInfo::~ProcessStartInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfo.h, строка 18 · prototype

```
UBA_API uba::ProcessStartInfo::~ProcessStartInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151984"></a>

## uba::ProcessStartInfo::ProcessStartInfo

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfo.h, строка 19 · prototype

```
UBA_API uba::ProcessStartInfo::ProcessStartInfo(const ProcessStartInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151985"></a>

## uba::ProcessStartInfo::GetDescription

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfo.h, строка 21 · prototype

```
UBA_API const tchar * uba::ProcessStartInfo::GetDescription() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1151986"></a>

## uba::FixFileName

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 14 · function

```
void uba::FixFileName(StringBufferBase & out,const tchar * fileName,const tchar * workingDir)
```

AST · строки 14–23

```
16 Объявляет — tchar buffer[1024];
17 Объявляет — u32 charLen;
18 Объявляет — u64 workingDirLen = 0;
19 Если (workingDir)
20   Записывает в workingDirLen значение TStrlen(workingDir)
21 Вызывает FixPath2(fileName, ~0u, workingDir, workingDirLen, buffer, sizeof_array(buffer), &charLen)
22 Вызывает out.Append(buffer)
```

<a id="sym-1151987"></a>

## uba::ProcessStartInfoHolder::ProcessStartInfoHolder

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 27 · prototype

```
uba::ProcessStartInfoHolder::ProcessStartInfoHolder()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1151988"></a>

## uba::ProcessStartInfoHolder::ProcessStartInfoHolder

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 29 · function

```
uba::ProcessStartInfoHolder::ProcessStartInfoHolder(const ProcessStartInfo & si)
```

AST · строки 29–57

```
31 Записывает в *(ProcessStartInfo*)this значение si
33 Объявляет — StringBuffer<512> temp;
34 Вызывает FixFileName(temp, si.workingDir, nullptr)
35 Вызывает temp.EnsureEndsWithSlash()
36 Записывает в workingDirStr значение temp.data
37 Записывает в workingDir значение workingDirStr.c_str()
39 Записывает в applicationStr значение si.application
40 Записывает в application значение applicationStr.c_str()
42 Записывает в argumentsStr значение si.arguments
43 Записывает в arguments значение argumentsStr.c_str()
45 Если (si.description)
46   Записывает в descriptionStr значение si.description
47 Записывает в description значение descriptionStr.c_str()
49 Записывает в logFileStr значение si.logFile
50 Записывает в logFile значение logFileStr.c_str()
52 Записывает в breadcrumbsStr значение si.breadcrumbs
53 Записывает в breadcrumbs значение breadcrumbsStr.c_str()
55 Записывает в overlayFilesStr значение si.overlayFiles
56 Записывает в overlayFiles значение overlayFilesStr.c_str()
```

<a id="sym-1151989"></a>

## uba::ProcessStartInfoHolder::Write

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 59 · function

```
void uba::ProcessStartInfoHolder::Write(BinaryWriter & writer,const StringView & applicationOverride)
```

AST · строки 59–74

```
61 Вызывает writer.WriteString(descriptionStr)
62 Если (applicationOverride.count)
63   Вызывает writer.WriteString(applicationOverride)
64 Иначе
65   Вызывает writer.WriteString(applicationStr)
66 Вызывает writer.WriteLongString(argumentsStr, 1000)
67 Вызывает writer.WriteString(workingDirStr)
68 Вызывает writer.WriteString(logFileStr)
70 Вызывает writer.WriteU32(*(u32*)&weight)
71 Вызывает writer.WriteBool(trackInputs)
72 Вызывает writer.WriteBool(writeOutputFilesOnFail)
73 Вызывает writer.WriteU64(rootsHandle)
```

<a id="sym-1151990"></a>

## uba::ProcessStartInfoHolder::Read

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 76 · function

```
void uba::ProcessStartInfoHolder::Read(BinaryReader & reader)
```

AST · строки 76–103

```
78 Записывает в descriptionStr значение reader.ReadString()
79 Записывает в applicationStr значение reader.ReadString()
80 Записывает в argumentsStr значение reader.ReadLongString()
81 Записывает в workingDirStr значение reader.ReadString()
82 Записывает в logFileStr значение reader.ReadString()
85 Вызывает Replace(applicationStr.data(), '/', PathSeparator)
87 Объявляет — u32 weight32 = reader.ReadU32();
88 Записывает в weight значение *(float*)&weight32
90 Записывает в trackInputs значение reader.ReadBool()
91 Записывает в writeOutputFilesOnFail значение reader.ReadBool()
92 Записывает в rootsHandle значение reader.ReadU64()
94 Записывает в description значение descriptionStr.c_str()
95 Записывает в application значение applicationStr.c_str()
96 Записывает в arguments значение argumentsStr.c_str()
97 Записывает в workingDir значение workingDirStr.c_str()
98 Записывает в logFile значение logFileStr.c_str()
102 Записывает в expanded значение true
```

<a id="sym-1151991"></a>

## uba::ProcessStartInfoHolder::ProcessStartInfoHolder

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 105 · function

```
uba::ProcessStartInfoHolder::ProcessStartInfoHolder(const ProcessStartInfoHolder & o)
```

AST · строки 105–108

```
107 Записывает в *this значение o
```

<a id="sym-1151992"></a>

## uba::ProcessStartInfoHolder::operator =

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 110 · function

```
void uba::ProcessStartInfoHolder::operator =(const ProcessStartInfoHolder & o)
```

AST · строки 110–136

```
112 Записывает в *(ProcessStartInfo*)this значение o
114 Записывает в workingDirStr значение o.workingDirStr
115 Записывает в workingDir значение workingDirStr.c_str()
116 Записывает в applicationStr значение o.applicationStr
117 Записывает в application значение applicationStr.c_str()
118 Записывает в argumentsStr значение o.argumentsStr
119 Записывает в arguments значение argumentsStr.c_str()
120 Записывает в descriptionStr значение o.descriptionStr
121 Записывает в description значение descriptionStr.c_str()
122 Записывает в logFileStr значение o.logFileStr
123 Записывает в logFile значение logFileStr.c_str()
124 Записывает в breadcrumbsStr значение o.breadcrumbsStr
125 Записывает в breadcrumbs значение breadcrumbsStr.c_str()
126 Записывает в overlayFilesStr значение o.overlayFiles
127 Записывает в overlayFiles значение overlayFilesStr.c_str()
129 Записывает в weight значение o.weight
135 Записывает в expanded значение o.expanded
```

<a id="sym-1151993"></a>

## uba::ProcessStartInfoHolder::Expand

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 138 · prototype

```
bool uba::ProcessStartInfoHolder::Expand()
```

Реализация для этой записи пока не установлена.

<a id="sym-1151994"></a>

## uba::ProcessStartInfoHolder::Apply

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 140 · prototype

```
void uba::ProcessStartInfoHolder::Apply(const Config & config,const uba::tchar * configTable=TC (""))
```

Реализация для этой записи пока не установлена.

<a id="sym-1151995"></a>

## uba::ProcessStartInfoHolder::InternalExpand

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaProcessStartInfoHolder.h, строка 151 · prototype

```
bool uba::ProcessStartInfoHolder::InternalExpand(const tchar * firstArgBegin,const tchar * firstArgEnd)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151996"></a>

## uba::RootPaths::RegisterRoot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 16 · prototype

```
bool uba::RootPaths::RegisterRoot(Logger & logger,const tchar * rootPath,bool includeInKey=true,u8 id=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151997"></a>

## uba::RootPaths::RegisterSystemRoots

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 17 · prototype

```
bool uba::RootPaths::RegisterSystemRoots(Logger & logger,u8 startId=0)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151998"></a>

## uba::RootPaths::RegisterIgnoredRoot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 18 · prototype

```
bool uba::RootPaths::RegisterIgnoredRoot(Logger & logger,const tchar * rootPath)
```

Реализация для этой записи пока не установлена.

<a id="sym-1151999"></a>

## uba::RootPaths::IsEmpty

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 20 · prototype

```
bool uba::RootPaths::IsEmpty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1152000"></a>

## uba::RootPaths::FindRoot

Source/Programs/UnrealBuildAccelerator/Common/Public/UbaRootPaths.h, строка 30 · prototype

```
const Root * uba::RootPaths::FindRoot(const StringView & path) const
```

Реализация для этой записи пока не установлена.

