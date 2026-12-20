# Записи 1935001–1936000

[По модулям](README.md) · [Предыдущий том](symbols-1935.md) · [Следующий том](symbols-1937.md)

<a id="sym-1935001"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1230 · prototype

```
void llvm::yaml::ScalarTraits::output(const Hex16 &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935002"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1231 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,Hex16 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935003"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1232 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1232–1232

```
1232 Возвращает false
```

<a id="sym-1935004"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1237 · prototype

```
void llvm::yaml::ScalarTraits::output(const Hex32 &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935005"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1238 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,Hex32 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935006"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1239 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1239–1239

```
1239 Возвращает false
```

<a id="sym-1935007"></a>

## llvm::yaml::ScalarTraits::output

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1244 · prototype

```
void llvm::yaml::ScalarTraits::output(const Hex64 &,void *,llvm::raw_ostream &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935008"></a>

## llvm::yaml::ScalarTraits::input

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1245 · prototype

```
StringRef llvm::yaml::ScalarTraits::input(StringRef,void *,Hex64 &)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935009"></a>

## llvm::yaml::ScalarTraits::mustQuote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1246 · function

```
bool llvm::yaml::ScalarTraits::mustQuote(StringRef)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1246–1246

```
1246 Возвращает false
```

<a id="sym-1935010"></a>

## llvm::yaml::operator >>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1254 · function

```
std::enable_if<has_DocumentListTraits<T>::value,Input &>::type llvm::yaml::operator >>(Input & yin,T & docList)
```

AST · строки 1254–1264

```
1255 Объявляет — int i = 0;
1256 Цикл с условием — while ( yin.setCurrentDocument() )
1257   Вызывает yamlize(yin, DocumentListTraits<T>::element(yin, docList, i), true)
1258   Если ( yin.error() )
1259     Возвращает yin
1260   Вызывает yin.nextDocument()
1261   Операция — ++i
1263 Возвращает yin
```

<a id="sym-1935011"></a>

## llvm::yaml::operator >>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1270 · function

```
std::enable_if<has_MappingTraits<T>::value,Input &>::type llvm::yaml::operator >>(Input & yin,T & docMap)
```

AST · строки 1270–1274

```
1271 Вызывает yin.setCurrentDocument()
1272 Вызывает yamlize(yin, docMap, true)
1273 Возвращает yin
```

<a id="sym-1935012"></a>

## llvm::yaml::operator >>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1281 · function

```
std::enable_if<has_SequenceTraits<T>::value,Input &>::type llvm::yaml::operator >>(Input & yin,T & docSeq)
```

AST · строки 1281–1285

```
1282 Если (yin.setCurrentDocument())
1283   Вызывает yamlize(yin, docSeq, true)
1284 Возвращает yin
```

<a id="sym-1935013"></a>

## llvm::yaml::operator >>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1291 · function

```
std::enable_if<has_BlockScalarTraits<T>::value,Input &>::type llvm::yaml::operator >>(Input & In,T & Val)
```

AST · строки 1291–1295

```
1292 Если (In.setCurrentDocument())
1293   Вызывает yamlize(In, Val, true)
1294 Возвращает In
```

<a id="sym-1935014"></a>

## llvm::yaml::operator >>

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1301 · function

```
std::enable_if<missingTraits<T>::value,Input &>::type llvm::yaml::operator >>(Input & yin,T & docSeq)
```

AST · строки 1301–1304

```
1302 Объявляет — char missing_yaml_trait_for_type[sizeof(MissingTrait<T>)];
1303 Возвращает yin
```

<a id="sym-1935015"></a>

## llvm::yaml::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1311 · function

```
std::enable_if<has_DocumentListTraits<T>::value,Output &>::type llvm::yaml::operator <<(Output & yout,T & docList)
```

AST · строки 1311–1322

```
1312 Вызывает yout.beginDocuments()
1313 Объявляет — const size_t count = DocumentListTraits<T>::size(yout, docList);
1314 Цикл — for(size_t i=0; i < count; ++i)
1315   Если ( yout.preflightDocument(i) )
1316     Вызывает yamlize(yout, DocumentListTraits<T>::element(yout, docList, i), true)
1317     Вызывает yout.postflightDocument()
1320 Вызывает yout.endDocuments()
1321 Возвращает yout
```

<a id="sym-1935016"></a>

## llvm::yaml::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1328 · function

```
std::enable_if<has_MappingTraits<T>::value,Output &>::type llvm::yaml::operator <<(Output & yout,T & map)
```

AST · строки 1328–1336

```
1329 Вызывает yout.beginDocuments()
1330 Если ( yout.preflightDocument(0) )
1331   Вызывает yamlize(yout, map, true)
1332   Вызывает yout.postflightDocument()
1334 Вызывает yout.endDocuments()
1335 Возвращает yout
```

<a id="sym-1935017"></a>

## llvm::yaml::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1342 · function

```
std::enable_if<has_SequenceTraits<T>::value,Output &>::type llvm::yaml::operator <<(Output & yout,T & seq)
```

AST · строки 1342–1350

```
1343 Вызывает yout.beginDocuments()
1344 Если ( yout.preflightDocument(0) )
1345   Вызывает yamlize(yout, seq, true)
1346   Вызывает yout.postflightDocument()
1348 Вызывает yout.endDocuments()
1349 Возвращает yout
```

<a id="sym-1935018"></a>

## llvm::yaml::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1356 · function

```
std::enable_if<has_BlockScalarTraits<T>::value,Output &>::type llvm::yaml::operator <<(Output & Out,T & Val)
```

AST · строки 1356–1364

```
1357 Вызывает Out.beginDocuments()
1358 Если (Out.preflightDocument(0))
1359   Вызывает yamlize(Out, Val, true)
1360   Вызывает Out.postflightDocument()
1362 Вызывает Out.endDocuments()
1363 Возвращает Out
```

<a id="sym-1935019"></a>

## llvm::yaml::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/YAMLTraits.h, строка 1370 · function

```
std::enable_if<missingTraits<T>::value,Output &>::type llvm::yaml::operator <<(Output & yout,T & seq)
```

AST · строки 1370–1373

```
1371 Объявляет — char missing_yaml_trait_for_type[sizeof(MissingTrait<T>)];
1372 Возвращает yout
```

<a id="sym-1935020"></a>

## llvm::circular_raw_ostream::flushBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/circular_raw_ostream.h, строка 74 · function

```
void llvm::circular_raw_ostream::flushBuffer()
```

AST · строки 74–82

```
75 Если (Filled)
77   Вызывает TheStream->write(Cur, BufferArray + BufferSize - Cur)
79 Вызывает TheStream->write(BufferArray, Cur - BufferArray)
80 Записывает в Cur значение BufferArray
81 Записывает в Filled значение false
```

<a id="sym-1935021"></a>

## llvm::circular_raw_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/circular_raw_ostream.h, строка 84 · prototype

```
void llvm::circular_raw_ostream::write_impl(const char * Ptr,size_t Size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935022"></a>

## llvm::circular_raw_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/circular_raw_ostream.h, строка 89 · function

```
uint64_t llvm::circular_raw_ostream::current_pos() const
```

AST · строки 89–93

```
92 Возвращает TheStream->tell() - TheStream->GetNumBytesInBuffer()
```

<a id="sym-1935023"></a>

## llvm::circular_raw_ostream::circular_raw_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/circular_raw_ostream.h, строка 109 · function

```
llvm::circular_raw_ostream::circular_raw_ostream(raw_ostream & Stream,const char * Header,size_t BuffSize=0,bool Owns=REFERENCE_ONLY)
```

AST · строки 109–118

```
111 Инициализирует — : raw_ostream(/*unbuffered*/ true), TheStream(nullptr), OwnsStream(Owns), BufferSize(BuffSize), BufferArray(nullptr), Filled(false), Banner(Header)
114 Если (BufferSize != 0)
115   Записывает в BufferArray значение new char[BufferSize]
116 Записывает в Cur значение BufferArray
117 Вызывает setStream(Stream, Owns)
```

<a id="sym-1935024"></a>

## llvm::circular_raw_ostream::~circular_raw_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/circular_raw_ostream.h, строка 120 · function

```
llvm::circular_raw_ostream::~circular_raw_ostream()
```

AST · строки 120–125

```
121 Вызывает flush()
122 Вызывает flushBufferWithBanner()
123 Вызывает releaseStream()
124 Операция — delete[] BufferArray
```

<a id="sym-1935025"></a>

## llvm::circular_raw_ostream::setStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/circular_raw_ostream.h, строка 132 · function

```
void llvm::circular_raw_ostream::setStream(raw_ostream & Stream,bool Owns=REFERENCE_ONLY)
```

AST · строки 132–136

```
133 Вызывает releaseStream()
134 Записывает в TheStream значение &Stream
135 Записывает в OwnsStream значение Owns
```

<a id="sym-1935026"></a>

## llvm::circular_raw_ostream::flushBufferWithBanner

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/circular_raw_ostream.h, строка 141 · prototype

```
void llvm::circular_raw_ostream::flushBufferWithBanner()
```

Комментарий исходника

```
flushBufferWithBanner - Force output of the buffer along with
a small header.
```

<a id="sym-1935027"></a>

## llvm::circular_raw_ostream::releaseStream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/circular_raw_ostream.h, строка 148 · function

```
void llvm::circular_raw_ostream::releaseStream()
```

AST · строки 148–153

```
149 Если (!TheStream)
150   Завершает вызов без значения
151 Если (OwnsStream)
152   Операция — delete TheStream
```

<a id="sym-1935028"></a>

## llvm::raw_os_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_os_ostream.h, строка 29 · prototype

```
void llvm::raw_os_ostream::write_impl(const char * Ptr,size_t Size)
```

Комментарий исходника

```
write_impl - See raw_ostream::write_impl.
```

<a id="sym-1935029"></a>

## llvm::raw_os_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_os_ostream.h, строка 33 · prototype

```
uint64_t llvm::raw_os_ostream::current_pos() const
```

Комментарий исходника

```
current_pos - Return the current position within the stream, not
counting the bytes currently in the buffer.
```

<a id="sym-1935030"></a>

## llvm::raw_os_ostream::raw_os_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_os_ostream.h, строка 36 · function

```
llvm::raw_os_ostream::raw_os_ostream(std::ostream & O)
```

AST · строки 36–36

```
36 Инициализирует — : OS(O)
36 Пустое тело функции.
```

<a id="sym-1935031"></a>

## llvm::raw_ostream::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 40 · prototype

```
void llvm::raw_ostream::operator =(const raw_ostream &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935032"></a>

## llvm::raw_ostream::raw_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 41 · prototype

```
llvm::raw_ostream::raw_ostream(const raw_ostream &)
```

Явное объявление · строки 41–41

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935033"></a>

## llvm::raw_ostream::raw_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 87 · function

```
llvm::raw_ostream::raw_ostream(bool unbuffered=false)
```

AST · строки 87–92

```
88 Инициализирует — : BufferMode(unbuffered ? Unbuffered : InternalBuffer)
90 Записывает в OutBufStart значение OutBufEnd = OutBufCur = nullptr
91 Записывает в writeBase значение 10
```

<a id="sym-1935034"></a>

## llvm::raw_ostream::~raw_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 94 · prototype

```
llvm::raw_ostream::~raw_ostream()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935035"></a>

## llvm::raw_ostream::tell

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 97 · function

```
uint64_t llvm::raw_ostream::tell() const
```

AST · строки 97–97

```
97 Возвращает current_pos() + GetNumBytesInBuffer()
```

<a id="sym-1935036"></a>

## llvm::raw_ostream::close

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 100 · function

```
void llvm::raw_ostream::close()
```

Передаёт управление flush без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 100–100

```
100 Вызывает flush()
```

<a id="sym-1935037"></a>

## llvm::raw_ostream::has_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 101 · function

```
bool llvm::raw_ostream::has_error() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 101–101

```
101 Возвращает false
```

<a id="sym-1935038"></a>

## llvm::raw_ostream::clear_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 102 · function

```
void llvm::raw_ostream::clear_error()
```

AST · строки 102–102

```
102 Пустое тело функции.
```

<a id="sym-1935039"></a>

## llvm::raw_ostream::SetBuffered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 112 · prototype

```
void llvm::raw_ostream::SetBuffered()
```

Комментарий исходника

```
Set the stream to be buffered, with an automatically determined buffer
size.
```

<a id="sym-1935040"></a>

## llvm::raw_ostream::SetBufferSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 115 · function

```
void llvm::raw_ostream::SetBufferSize(size_t Size)
```

AST · строки 115–118

```
116 Вызывает flush()
117 Вызывает SetBufferAndMode(new char[Size], Size, InternalBuffer)
```

<a id="sym-1935041"></a>

## llvm::raw_ostream::GetBufferSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 120 · function

```
size_t llvm::raw_ostream::GetBufferSize() const
```

AST · строки 120–128

```
123 Если (BufferMode != Unbuffered && OutBufStart == nullptr)
124   Возвращает preferred_buffer_size()
127 Возвращает OutBufEnd - OutBufStart
```

<a id="sym-1935042"></a>

## llvm::raw_ostream::SetUnbuffered

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 133 · function

```
void llvm::raw_ostream::SetUnbuffered()
```

AST · строки 133–136

```
134 Вызывает flush()
135 Вызывает SetBufferAndMode(nullptr, 0, Unbuffered)
```

<a id="sym-1935043"></a>

## llvm::raw_ostream::GetNumBytesInBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 138 · function

```
size_t llvm::raw_ostream::GetNumBytesInBuffer() const
```

AST · строки 138–140

```
139 Возвращает OutBufCur - OutBufStart
```

<a id="sym-1935044"></a>

## llvm::raw_ostream::flush

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 146 · function

```
void llvm::raw_ostream::flush()
```

AST · строки 146–149

```
147 Если (OutBufCur != OutBufStart)
148   Вызывает flush_nonempty()
```

<a id="sym-1935045"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 151 · function

```
raw_ostream & llvm::raw_ostream::operator <<(char C)
```

Границы Ctags · строки 151–156

```
152 Если (OutBufCur >= OutBufEnd)
153   Возвращает write(C)
154 Записывает в *OutBufCur++ значение C
155 Возвращает *this
```

<a id="sym-1935046"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 158 · function

```
raw_ostream & llvm::raw_ostream::operator <<(unsigned char C)
```

Границы Ctags · строки 158–163

```
159 Если (OutBufCur >= OutBufEnd)
160   Возвращает write(C)
161 Записывает в *OutBufCur++ значение C
162 Возвращает *this
```

<a id="sym-1935047"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 165 · function

```
raw_ostream & llvm::raw_ostream::operator <<(signed char C)
```

Границы Ctags · строки 165–170

```
166 Если (OutBufCur >= OutBufEnd)
167   Возвращает write(C)
168 Записывает в *OutBufCur++ значение C
169 Возвращает *this
```

<a id="sym-1935048"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 172 · function

```
raw_ostream & llvm::raw_ostream::operator <<(StringRef Str)
```

Границы Ctags · строки 172–185

```
174 Объявляет — size_t Size = Str.size();
177 Если (Size > (size_t)(OutBufEnd - OutBufCur))
178   Возвращает write(Str.data(), Size)
180 Если (Size)
181   Вызывает memcpy(OutBufCur, Str.data(), Size)
182   Обновляет OutBufCur операцией += с Size
184 Возвращает *this
```

<a id="sym-1935049"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 187 · function

```
raw_ostream & llvm::raw_ostream::operator <<(const char * Str)
```

Границы Ctags с фрагментами · строки 187–192

```
191 Возвращает this->operator<<(StringRef(Str))
```

<a id="sym-1935050"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 194 · function

```
raw_ostream & llvm::raw_ostream::operator <<(const std::string & Str)
```

Границы Ctags · строки 194–197

```
196 Возвращает write(Str.data(), Str.length())
```

<a id="sym-1935051"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 199 · function

```
raw_ostream & llvm::raw_ostream::operator <<(const llvm::SmallVectorImpl<char> & Str)
```

Границы Ctags · строки 199–201

```
200 Возвращает write(Str.data(), Str.size())
```

<a id="sym-1935052"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 203 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(unsigned long N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935053"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 204 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(long N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935054"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 205 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(unsigned long long N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935055"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 206 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(long long N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935056"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 207 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(const void * P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935057"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 208 · function

```
raw_ostream & llvm::raw_ostream::operator <<(unsigned int N)
```

Границы Ctags с фрагментами · строки 208–210

```
209 Возвращает this->operator<<(static_cast<unsigned long>(N))
```

<a id="sym-1935058"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 212 · function

```
raw_ostream & llvm::raw_ostream::operator <<(int N)
```

Границы Ctags с фрагментами · строки 212–214

```
213 Возвращает this->operator<<(static_cast<long>(N))
```

<a id="sym-1935059"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 216 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(double N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935060"></a>

## llvm::raw_ostream::write_hex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 219 · prototype

```
raw_ostream & llvm::raw_ostream::write_hex(unsigned long long N)
```

Комментарий исходника

```
Output \p N in hexadecimal, without any prefix or padding.
```

<a id="sym-1935061"></a>

## llvm::raw_ostream::write_base

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 222 · prototype

```
raw_ostream & llvm::raw_ostream::write_base(unsigned long long N)
```

Комментарий исходника

```
Output \p N in writeBase, without any prefix or padding.
```

<a id="sym-1935062"></a>

## llvm::raw_ostream::write_escaped

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 226 · prototype

```
raw_ostream & llvm::raw_ostream::write_escaped(StringRef Str,bool UseHexEscapes=false)
```

Комментарий исходника

```
Output \p Str, turning '\\', '\t', '\n', '"', and anything that doesn't
satisfy std::isprint into an escape sequence.
```

<a id="sym-1935063"></a>

## llvm::raw_ostream::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 228 · prototype

```
raw_ostream & llvm::raw_ostream::write(unsigned char C)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 153](symbols-1936.md#sym-1935045) · [строка 160](symbols-1936.md#sym-1935046) · [строка 167](symbols-1936.md#sym-1935047) · [строка 178](symbols-1936.md#sym-1935048)

<a id="sym-1935064"></a>

## llvm::raw_ostream::write

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 229 · prototype

```
raw_ostream & llvm::raw_ostream::write(const char * Ptr,size_t Size)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 153](symbols-1936.md#sym-1935045) · [строка 160](symbols-1936.md#sym-1935046) · [строка 167](symbols-1936.md#sym-1935047) · [строка 178](symbols-1936.md#sym-1935048)

<a id="sym-1935065"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 232 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(const format_object_base & Fmt)
```

Комментарий исходника

```
Formatted output, see the format() function in Support/Format.h.
```

<a id="sym-1935066"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 235 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(const FormattedString &)
```

Комментарий исходника

```
Formatted output, see the leftJustify() function in Support/Format.h.
```

<a id="sym-1935067"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 238 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(const FormattedNumber &)
```

Комментарий исходника

```
Formatted output, see the formatHex() function in Support/Format.h.
```

<a id="sym-1935068"></a>

## llvm::raw_ostream::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 241 · prototype

```
raw_ostream & llvm::raw_ostream::operator <<(std::ios_base & (__cdecl * iomanip)(std::ios_base &))
```

Реализация для этой записи пока не установлена.

<a id="sym-1935069"></a>

## llvm::raw_ostream::indent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 244 · prototype

```
raw_ostream & llvm::raw_ostream::indent(unsigned NumSpaces)
```

Комментарий исходника

```
indent - Insert 'NumSpaces' spaces.
```

<a id="sym-1935070"></a>

## llvm::raw_ostream::changeColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 254 · function

```
raw_ostream & llvm::raw_ostream::changeColor(enum Colors Color,bool Bold=false,bool BG=false)
```

Границы Ctags · строки 254–261

```
257 Операция — (void)Color
258 Операция — (void)Bold
259 Операция — (void)BG
260 Возвращает *this
```

<a id="sym-1935071"></a>

## llvm::raw_ostream::resetColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 265 · function

```
raw_ostream & llvm::raw_ostream::resetColor()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 265–265

```
265 Возвращает *this
```

<a id="sym-1935072"></a>

## llvm::raw_ostream::reverseColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 268 · function

```
raw_ostream & llvm::raw_ostream::reverseColor()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 268–268

```
268 Возвращает *this
```

<a id="sym-1935073"></a>

## llvm::raw_ostream::is_displayed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 273 · function

```
bool llvm::raw_ostream::is_displayed() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–273

```
273 Возвращает false
```

<a id="sym-1935074"></a>

## llvm::raw_ostream::has_colors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 276 · function

```
bool llvm::raw_ostream::has_colors() const
```

Возвращает результат is_displayed без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 276–276

```
276 Возвращает is_displayed()
```

<a id="sym-1935075"></a>

## llvm::raw_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 296 · prototype

```
void llvm::raw_ostream::write_impl(const char * Ptr,size_t Size)
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935076"></a>

## llvm::raw_ostream::handle

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 299 · prototype

```
void llvm::raw_ostream::handle()
```

Комментарий исходника

```
An out of line virtual method to provide a home for the class vtable.
```

<a id="sym-1935077"></a>

## llvm::raw_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 303 · prototype

```
uint64_t llvm::raw_ostream::current_pos() const
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935078"></a>

## llvm::raw_ostream::SetBuffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 309 · function

```
void llvm::raw_ostream::SetBuffer(char * BufferStart,size_t Size)
```

Передаёт управление SetBufferAndMode с аргументами BufferStart, Size, ExternalBuffer. Сам вызов записан как отдельная инструкция.

AST · строки 309–311

```
310 Вызывает SetBufferAndMode(BufferStart, Size, ExternalBuffer)
```

<a id="sym-1935079"></a>

## llvm::raw_ostream::preferred_buffer_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 314 · prototype

```
size_t llvm::raw_ostream::preferred_buffer_size() const
```

Комментарий исходника

```
Return an efficient buffer size for the underlying output mechanism.
```

<a id="sym-1935080"></a>

## llvm::raw_ostream::getBufferStart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 318 · function

```
const char * llvm::raw_ostream::getBufferStart() const
```

AST · строки 318–318

```
318 Возвращает OutBufStart
```

<a id="sym-1935081"></a>

## llvm::raw_ostream::SetBufferAndMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 325 · prototype

```
void llvm::raw_ostream::SetBufferAndMode(char * BufferStart,size_t Size,BufferKind Mode)
```

Комментарий исходника

```
Install the given buffer and mode.
```

<a id="sym-1935082"></a>

## llvm::raw_ostream::flush_nonempty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 329 · prototype

```
void llvm::raw_ostream::flush_nonempty()
```

Комментарий исходника

```
Flush the current buffer, which is known to be non-empty. This outputs the
currently buffered data and resets the buffer to empty.
```

<a id="sym-1935083"></a>

## llvm::raw_ostream::copy_to_buffer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 333 · prototype

```
void llvm::raw_ostream::copy_to_buffer(const char * Ptr,size_t Size)
```

Комментарий исходника

```
Copy data into the buffer. Size must not be greater than the number of
unused bytes in the buffer.
```

<a id="sym-1935084"></a>

## llvm::raw_pwrite_stream::pwrite_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 340 · prototype

```
void llvm::raw_pwrite_stream::pwrite_impl(const char * Ptr,size_t Size,uint64_t Offset)
```

Явное объявление · строки 340–340

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935085"></a>

## llvm::raw_pwrite_stream::raw_pwrite_stream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 343 · function

```
llvm::raw_pwrite_stream::raw_pwrite_stream(bool Unbuffered=false)
```

AST · строки 343–344

```
344 Инициализирует — : raw_ostream(Unbuffered)
344 Пустое тело функции.
```

<a id="sym-1935086"></a>

## llvm::raw_pwrite_stream::pwrite

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 345 · function

```
void llvm::raw_pwrite_stream::pwrite(const char * Ptr,size_t Size,uint64_t Offset)
```

AST · строки 345–354

```
346 Ветка препроцессора — #ifndef NDBEBUG
347   Объявляет — uint64_t Pos = tell();
350   Если (Pos)
351     Вызывает assert(Size + Offset <= Pos && "We don't support extending the stream")
353 Вызывает pwrite_impl(Ptr, Size, Offset)
```

<a id="sym-1935087"></a>

## llvm::raw_fd_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 380 · prototype

```
void llvm::raw_fd_ostream::write_impl(const char * Ptr,size_t Size)
```

Комментарий исходника

```
See raw_ostream::write_impl.
```

<a id="sym-1935088"></a>

## llvm::raw_fd_ostream::pwrite_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 382 · prototype

```
void llvm::raw_fd_ostream::pwrite_impl(const char * Ptr,size_t Size,uint64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935089"></a>

## llvm::raw_fd_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 386 · function

```
uint64_t llvm::raw_fd_ostream::current_pos() const
```

AST · строки 386–386

```
386 Возвращает pos
```

<a id="sym-1935090"></a>

## llvm::raw_fd_ostream::preferred_buffer_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 389 · prototype

```
size_t llvm::raw_fd_ostream::preferred_buffer_size() const
```

Комментарий исходника

```
Determine an efficient buffer size.
```

<a id="sym-1935091"></a>

## llvm::raw_fd_ostream::error_detected

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 392 · function

```
void llvm::raw_fd_ostream::error_detected()
```

Выполняет присваивание Error из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 392–392

```
392 Записывает в Error значение true
```

<a id="sym-1935092"></a>

## llvm::raw_fd_ostream::raw_fd_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 405 · prototype

```
llvm::raw_fd_ostream::raw_fd_ostream(StringRef Filename,std::error_code & EC,sys::fs::OpenFlags Flags)
```

Комментарий исходника

```
Open the specified file for writing. If an error occurs, information
about the error is put into EC, and the stream should be immediately
destroyed;
\p Flags allows optional flags to control how the file will be opened.

As a special case, if Filename is "-", then the stream will use
STDOUT_FILENO instead of opening a file. Note that it will still consider
itself to own the file descriptor. In particular, it will close the
file descriptor when it is done (this is necessary to detect
output errors).
```

<a id="sym-1935093"></a>

## llvm::raw_fd_ostream::raw_fd_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 410 · prototype

```
llvm::raw_fd_ostream::raw_fd_ostream(int fd,bool shouldClose,bool unbuffered=false)
```

Комментарий исходника

```
FD is the file descriptor that this writes to.  If ShouldClose is true,
this closes the file when the stream is destroyed.
```

<a id="sym-1935094"></a>

## llvm::raw_fd_ostream::close

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 416 · prototype

```
void llvm::raw_fd_ostream::close()
```

Комментарий исходника

```
Manually flush the stream and close the file. Note that this does not call
fsync.
```

<a id="sym-1935095"></a>

## llvm::raw_fd_ostream::supportsSeeking

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 418 · function

```
bool llvm::raw_fd_ostream::supportsSeeking()
```

AST · строки 418–418

```
418 Возвращает SupportsSeeking
```

<a id="sym-1935096"></a>

## llvm::raw_fd_ostream::seek

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 422 · prototype

```
uint64_t llvm::raw_fd_ostream::seek(uint64_t off)
```

Комментарий исходника

```
Flushes the stream and repositions the underlying file descriptor position
to the offset specified from the beginning of the file.
```

<a id="sym-1935097"></a>

## llvm::raw_fd_ostream::SetUseAtomicWrites

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 430 · function

```
void llvm::raw_fd_ostream::SetUseAtomicWrites(bool Value)
```

Выполняет присваивание UseAtomicWrites из Value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 430–432

```
431 Записывает в UseAtomicWrites значение Value
```

<a id="sym-1935098"></a>

## llvm::raw_fd_ostream::changeColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 434 · prototype

```
raw_ostream & llvm::raw_fd_ostream::changeColor(enum Colors colors,bool bold=false,bool bg=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935099"></a>

## llvm::raw_fd_ostream::resetColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 436 · prototype

```
raw_ostream & llvm::raw_fd_ostream::resetColor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935100"></a>

## llvm::raw_fd_ostream::reverseColor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 438 · prototype

```
raw_ostream & llvm::raw_fd_ostream::reverseColor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935101"></a>

## llvm::raw_fd_ostream::is_displayed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 440 · prototype

```
bool llvm::raw_fd_ostream::is_displayed() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935102"></a>

## llvm::raw_fd_ostream::has_colors

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 442 · prototype

```
bool llvm::raw_fd_ostream::has_colors() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935103"></a>

## llvm::raw_fd_ostream::has_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 448 · function

```
bool llvm::raw_fd_ostream::has_error() const
```

AST · строки 448–450

```
449 Возвращает Error
```

<a id="sym-1935104"></a>

## llvm::raw_fd_ostream::clear_error

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 461 · function

```
void llvm::raw_fd_ostream::clear_error()
```

Выполняет присваивание Error из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 461–463

```
462 Записывает в Error значение false
```

<a id="sym-1935105"></a>

## llvm::outs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 468 · prototype

```
raw_ostream & llvm::outs()
```

Комментарий исходника

```
This returns a reference to a raw_ostream for standard output. Use it like:
outs() << "foo" << "bar";
```

<a id="sym-1935106"></a>

## llvm::errs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 472 · prototype

```
raw_ostream & llvm::errs()
```

Комментарий исходника

```
This returns a reference to a raw_ostream for standard error. Use it like:
errs() << "foo" << "bar";
```

<a id="sym-1935107"></a>

## llvm::nulls

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 475 · prototype

```
raw_ostream & llvm::nulls()
```

Комментарий исходника

```
This returns a reference to a raw_ostream which simply discards output.
```

<a id="sym-1935108"></a>

## llvm::STDStreamCloser::~STDStreamCloser

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 489 · function

```
llvm::STDStreamCloser::~STDStreamCloser()
```

AST · строки 489–498

```
491 Объявляет — llvm::raw_fd_ostream& fo = static_cast<llvm::raw_fd_ostream&>(llvm::outs());
492 Объявляет — llvm::raw_fd_ostream& fe = static_cast<llvm::raw_fd_ostream&>(llvm::errs());
493 Вызывает fo.flush()
494 Вызывает fe.flush()
495 Вызывает fo.close()
```

<a id="sym-1935109"></a>

## llvm::raw_string_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 513 · prototype

```
void llvm::raw_string_ostream::write_impl(const char * Ptr,size_t Size)
```

Комментарий исходника

```
See raw_ostream::write_impl.
```

<a id="sym-1935110"></a>

## llvm::raw_string_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 517 · function

```
uint64_t llvm::raw_string_ostream::current_pos() const
```

Возвращает результат OS.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 517–517

```
517 Возвращает OS.size()
```

<a id="sym-1935111"></a>

## llvm::raw_string_ostream::raw_string_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 519 · function

```
llvm::raw_string_ostream::raw_string_ostream(std::string & O)
```

AST · строки 519–519

```
519 Инициализирует — : OS(O)
519 Вызывает SetUnbuffered()
```

<a id="sym-1935112"></a>

## llvm::raw_string_ostream::str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 524 · function

```
std::string & llvm::raw_string_ostream::str()
```

Границы Ctags · строки 524–527

```
525 Вызывает flush()
526 Возвращает OS
```

<a id="sym-1935113"></a>

## llvm::raw_svector_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 536 · prototype

```
void llvm::raw_svector_ostream::write_impl(const char * Ptr,size_t Size)
```

Комментарий исходника

```
See raw_ostream::write_impl.
```

<a id="sym-1935114"></a>

## llvm::raw_svector_ostream::pwrite_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 538 · prototype

```
void llvm::raw_svector_ostream::pwrite_impl(const char * Ptr,size_t Size,uint64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935115"></a>

## llvm::raw_svector_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 542 · prototype

```
uint64_t llvm::raw_svector_ostream::current_pos() const
```

Комментарий исходника

```
Return the current position within the stream, not counting the bytes
currently in the buffer.
```

<a id="sym-1935116"></a>

## llvm::raw_svector_ostream::raw_svector_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 546 · prototype

```
llvm::raw_svector_ostream::raw_svector_ostream(SmallVectorImpl<char> & O,unsigned)
```

Комментарий исходника

```
Like the regular constructor, but doesn't call init.
```

<a id="sym-1935117"></a>

## llvm::raw_svector_ostream::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 547 · prototype

```
void llvm::raw_svector_ostream::init()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935118"></a>

## llvm::raw_svector_ostream::raw_svector_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 554 · prototype

```
llvm::raw_svector_ostream::raw_svector_ostream(SmallVectorImpl<char> & O)
```

Комментарий исходника

```
Construct a new raw_svector_ostream.

\param O The vector to write to; this should generally have at least 128
bytes free to avoid any extraneous memory overhead.
```

<a id="sym-1935119"></a>

## llvm::raw_svector_ostream::resync

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 561 · prototype

```
void llvm::raw_svector_ostream::resync()
```

Комментарий исходника

```
This is called when the SmallVector we're appending to is changed outside
of the raw_svector_ostream's control.  It is only safe to do this if the
raw_svector_ostream has previously been flushed.
```

<a id="sym-1935120"></a>

## llvm::raw_svector_ostream::str

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 565 · prototype

```
StringRef llvm::raw_svector_ostream::str()
```

Комментарий исходника

```
Flushes the stream contents to the target vector and return a StringRef
for the vector contents.
```

<a id="sym-1935121"></a>

## llvm::raw_null_ostream::write_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 571 · prototype

```
void llvm::raw_null_ostream::write_impl(const char * Ptr,size_t size)
```

Комментарий исходника

```
See raw_ostream::write_impl.
```

<a id="sym-1935122"></a>

## llvm::raw_null_ostream::pwrite_impl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 572 · prototype

```
void llvm::raw_null_ostream::pwrite_impl(const char * Ptr,size_t Size,uint64_t Offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935123"></a>

## llvm::raw_null_ostream::current_pos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 576 · prototype

```
uint64_t llvm::raw_null_ostream::current_pos() const
```

Комментарий исходника

```
Return the current position within the stream, not counting the bytes
currently in the buffer.
```

<a id="sym-1935124"></a>

## llvm::raw_null_ostream::raw_null_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 579 · function

```
llvm::raw_null_ostream::raw_null_ostream()
```

AST · строки 579–579

```
579 Пустое тело функции.
```

<a id="sym-1935125"></a>

## llvm::buffer_ostream::buffer_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 588 · function

```
llvm::buffer_ostream::buffer_ostream(raw_ostream & OS)
```

AST · строки 588–590

```
588 Инициализирует — : raw_svector_ostream(Buffer, 0), OS(OS)
589 Вызывает init()
```

<a id="sym-1935126"></a>

## llvm::buffer_ostream::~buffer_ostream

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Support/raw_ostream.h, строка 591 · function

```
llvm::buffer_ostream::~buffer_ostream()
```

AST · строки 591–591

```
591 Операция — OS << str()
```

<a id="sym-1935127"></a>

## llvm::PrintWarning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Error.h, строка 22 · prototype

```
void llvm::PrintWarning(ArrayRef<SMLoc> WarningLoc,const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935128"></a>

## llvm::PrintWarning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Error.h, строка 23 · prototype

```
void llvm::PrintWarning(const char * Loc,const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935129"></a>

## llvm::PrintWarning

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Error.h, строка 24 · prototype

```
void llvm::PrintWarning(const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935130"></a>

## llvm::PrintError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Error.h, строка 26 · prototype

```
void llvm::PrintError(ArrayRef<SMLoc> ErrorLoc,const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935131"></a>

## llvm::PrintError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Error.h, строка 27 · prototype

```
void llvm::PrintError(const char * Loc,const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935132"></a>

## llvm::PrintError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Error.h, строка 28 · prototype

```
void llvm::PrintError(const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935133"></a>

## llvm::PrintFatalError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Error.h, строка 30 · prototype

```
LLVM_ATTRIBUTE_NORETURN void llvm::PrintFatalError(const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935134"></a>

## llvm::PrintFatalError

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Error.h, строка 31 · prototype

```
LLVM_ATTRIBUTE_NORETURN void llvm::PrintFatalError(ArrayRef<SMLoc> ErrorLoc,const Twine & Msg)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935135"></a>

## llvm::TableGenMain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Main.h, строка 33 · prototype

```
int llvm::TableGenMain(char * argv0,TableGenMainFn * MainFn)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935136"></a>

## llvm::RecTy::getRecTyKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 58 · function

```
RecTyKind llvm::RecTy::getRecTyKind() const
```

AST · строки 58–58

```
58 Возвращает Kind
```

<a id="sym-1935137"></a>

## llvm::RecTy::RecTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 60 · function

```
llvm::RecTy::RecTy(RecTyKind K)
```

AST · строки 60–60

```
60 Инициализирует — : Kind(K)
60 Пустое тело функции.
```

<a id="sym-1935138"></a>

## llvm::RecTy::~RecTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 61 · function

```
llvm::RecTy::~RecTy()
```

AST · строки 61–61

```
61 Пустое тело функции.
```

<a id="sym-1935139"></a>

## llvm::RecTy::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 63 · prototype

```
std::string llvm::RecTy::getAsString() const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935140"></a>

## llvm::RecTy::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 64 · function

```
void llvm::RecTy::print(raw_ostream & OS) const
```

AST · строки 64–64

```
64 Операция — OS << getAsString()
```

<a id="sym-1935141"></a>

## llvm::RecTy::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 65 · prototype

```
void llvm::RecTy::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935142"></a>

## llvm::RecTy::typeIsConvertibleTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 69 · prototype

```
bool llvm::RecTy::typeIsConvertibleTo(const RecTy * RHS) const
```

Комментарий исходника

```
typeIsConvertibleTo - Return true if all values of 'this' type can be
converted to the specified type.
```

<a id="sym-1935143"></a>

## llvm::RecTy::getListTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 72 · prototype

```
ListRecTy * llvm::RecTy::getListTy()
```

Комментарий исходника

```
getListTy - Returns the type representing list<this>.
```

<a id="sym-1935144"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 75 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const RecTy & Ty)
```

Границы Ctags · строки 75–78

```
76 Вызывает Ty.print(OS)
77 Возвращает OS
```

<a id="sym-1935145"></a>

## llvm::BitRecTy::BitRecTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 84 · function

```
llvm::BitRecTy::BitRecTy()
```

AST · строки 84–84

```
84 Инициализирует — : RecTy(BitRecTyKind)
84 Пустое тело функции.
```

<a id="sym-1935146"></a>

## llvm::BitRecTy::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 87 · function

```
bool llvm::BitRecTy::classof(const RecTy * RT)
```

AST · строки 87–89

```
88 Возвращает RT->getRecTyKind() == BitRecTyKind
```

<a id="sym-1935147"></a>

## llvm::BitRecTy::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 91 · function

```
BitRecTy * llvm::BitRecTy::get()
```

Применяет унарный оператор & к Shared и возвращает результат.

AST · строки 91–91

```
91 Возвращает &Shared
```

<a id="sym-1935148"></a>

## llvm::BitRecTy::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 93 · function

```
std::string llvm::BitRecTy::getAsString() const
```

AST · строки 93–93

```
93 Возвращает "bit"
```

<a id="sym-1935149"></a>

## llvm::BitRecTy::typeIsConvertibleTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 95 · prototype

```
bool llvm::BitRecTy::typeIsConvertibleTo(const RecTy * RHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935150"></a>

## llvm::BitsRecTy::BitsRecTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 102 · function

```
llvm::BitsRecTy::BitsRecTy(unsigned Sz)
```

AST · строки 102–102

```
102 Инициализирует — : RecTy(BitsRecTyKind), Size(Sz)
102 Пустое тело функции.
```

<a id="sym-1935151"></a>

## llvm::BitsRecTy::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 105 · function

```
bool llvm::BitsRecTy::classof(const RecTy * RT)
```

AST · строки 105–107

```
106 Возвращает RT->getRecTyKind() == BitsRecTyKind
```

<a id="sym-1935152"></a>

## llvm::BitsRecTy::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 109 · prototype

```
BitsRecTy * llvm::BitsRecTy::get(unsigned Sz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935153"></a>

## llvm::BitsRecTy::getNumBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 111 · function

```
unsigned llvm::BitsRecTy::getNumBits() const
```

AST · строки 111–111

```
111 Возвращает Size
```

<a id="sym-1935154"></a>

## llvm::BitsRecTy::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 113 · prototype

```
std::string llvm::BitsRecTy::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935155"></a>

## llvm::BitsRecTy::typeIsConvertibleTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 115 · prototype

```
bool llvm::BitsRecTy::typeIsConvertibleTo(const RecTy * RHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935156"></a>

## llvm::IntRecTy::IntRecTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 122 · function

```
llvm::IntRecTy::IntRecTy()
```

AST · строки 122–122

```
122 Инициализирует — : RecTy(IntRecTyKind)
122 Пустое тело функции.
```

<a id="sym-1935157"></a>

## llvm::IntRecTy::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 125 · function

```
bool llvm::IntRecTy::classof(const RecTy * RT)
```

AST · строки 125–127

```
126 Возвращает RT->getRecTyKind() == IntRecTyKind
```

<a id="sym-1935158"></a>

## llvm::IntRecTy::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 129 · function

```
IntRecTy * llvm::IntRecTy::get()
```

Применяет унарный оператор & к Shared и возвращает результат.

AST · строки 129–129

```
129 Возвращает &Shared
```

<a id="sym-1935159"></a>

## llvm::IntRecTy::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 131 · function

```
std::string llvm::IntRecTy::getAsString() const
```

AST · строки 131–131

```
131 Возвращает "int"
```

<a id="sym-1935160"></a>

## llvm::IntRecTy::typeIsConvertibleTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 133 · prototype

```
bool llvm::IntRecTy::typeIsConvertibleTo(const RecTy * RHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935161"></a>

## llvm::StringRecTy::StringRecTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 140 · function

```
llvm::StringRecTy::StringRecTy()
```

AST · строки 140–140

```
140 Инициализирует — : RecTy(StringRecTyKind)
140 Пустое тело функции.
```

<a id="sym-1935162"></a>

## llvm::StringRecTy::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 143 · function

```
bool llvm::StringRecTy::classof(const RecTy * RT)
```

AST · строки 143–145

```
144 Возвращает RT->getRecTyKind() == StringRecTyKind
```

<a id="sym-1935163"></a>

## llvm::StringRecTy::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 147 · function

```
StringRecTy * llvm::StringRecTy::get()
```

Применяет унарный оператор & к Shared и возвращает результат.

AST · строки 147–147

```
147 Возвращает &Shared
```

<a id="sym-1935164"></a>

## llvm::StringRecTy::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 149 · prototype

```
std::string llvm::StringRecTy::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935165"></a>

## llvm::ListRecTy::ListRecTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 157 · function

```
llvm::ListRecTy::ListRecTy(RecTy * T)
```

AST · строки 157–157

```
157 Инициализирует — : RecTy(ListRecTyKind), Ty(T)
157 Пустое тело функции.
```

<a id="sym-1935166"></a>

## llvm::ListRecTy::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 161 · function

```
bool llvm::ListRecTy::classof(const RecTy * RT)
```

AST · строки 161–163

```
162 Возвращает RT->getRecTyKind() == ListRecTyKind
```

<a id="sym-1935167"></a>

## llvm::ListRecTy::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 165 · function

```
ListRecTy * llvm::ListRecTy::get(RecTy * T)
```

Возвращает результат T->getListTy без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 165–165

```
165 Возвращает T->getListTy()
```

<a id="sym-1935168"></a>

## llvm::ListRecTy::getElementType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 166 · function

```
RecTy * llvm::ListRecTy::getElementType() const
```

AST · строки 166–166

```
166 Возвращает Ty
```

<a id="sym-1935169"></a>

## llvm::ListRecTy::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 168 · prototype

```
std::string llvm::ListRecTy::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935170"></a>

## llvm::ListRecTy::typeIsConvertibleTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 170 · prototype

```
bool llvm::ListRecTy::typeIsConvertibleTo(const RecTy * RHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935171"></a>

## llvm::DagRecTy::DagRecTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 177 · function

```
llvm::DagRecTy::DagRecTy()
```

AST · строки 177–177

```
177 Инициализирует — : RecTy(DagRecTyKind)
177 Пустое тело функции.
```

<a id="sym-1935172"></a>

## llvm::DagRecTy::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 180 · function

```
bool llvm::DagRecTy::classof(const RecTy * RT)
```

AST · строки 180–182

```
181 Возвращает RT->getRecTyKind() == DagRecTyKind
```

<a id="sym-1935173"></a>

## llvm::DagRecTy::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 184 · function

```
DagRecTy * llvm::DagRecTy::get()
```

Применяет унарный оператор & к Shared и возвращает результат.

AST · строки 184–184

```
184 Возвращает &Shared
```

<a id="sym-1935174"></a>

## llvm::DagRecTy::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 186 · prototype

```
std::string llvm::DagRecTy::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935175"></a>

## llvm::RecordRecTy::RecordRecTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 194 · function

```
llvm::RecordRecTy::RecordRecTy(Record * R)
```

AST · строки 194–194

```
194 Инициализирует — : RecTy(RecordRecTyKind), Rec(R)
194 Пустое тело функции.
```

<a id="sym-1935176"></a>

## llvm::RecordRecTy::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 198 · function

```
bool llvm::RecordRecTy::classof(const RecTy * RT)
```

AST · строки 198–200

```
199 Возвращает RT->getRecTyKind() == RecordRecTyKind
```

<a id="sym-1935177"></a>

## llvm::RecordRecTy::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 202 · prototype

```
RecordRecTy * llvm::RecordRecTy::get(Record * R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935178"></a>

## llvm::RecordRecTy::getRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 204 · function

```
Record * llvm::RecordRecTy::getRecord() const
```

AST · строки 204–204

```
204 Возвращает Rec
```

<a id="sym-1935179"></a>

## llvm::RecordRecTy::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 206 · prototype

```
std::string llvm::RecordRecTy::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935180"></a>

## llvm::RecordRecTy::typeIsConvertibleTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 208 · prototype

```
bool llvm::RecordRecTy::typeIsConvertibleTo(const RecTy * RHS) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935181"></a>

## llvm::resolveTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 214 · prototype

```
RecTy * llvm::resolveTypes(RecTy * T1,RecTy * T2)
```

Комментарий исходника

```
resolveTypes - Find a common type that T1 and T2 convert to.
Return 0 if no such type exists.
```

<a id="sym-1935182"></a>

## llvm::Init::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 259 · prototype

```
llvm::Init::Init(const Init &)
```

Явное объявление · строки 259–259

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935183"></a>

## llvm::Init::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 260 · prototype

```
Init & llvm::Init::operator =(const Init &)
```

Явное объявление · строки 260–260

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935184"></a>

## llvm::Init::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 261 · prototype

```
void llvm::Init::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935185"></a>

## llvm::Init::getKind

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 264 · function

```
InitKind llvm::Init::getKind() const
```

AST · строки 264–264

```
264 Возвращает Kind
```

<a id="sym-1935186"></a>

## llvm::Init::Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 267 · function

```
llvm::Init::Init(InitKind K)
```

AST · строки 267–267

```
267 Инициализирует — : Kind(K)
267 Пустое тело функции.
```

<a id="sym-1935187"></a>

## llvm::Init::~Init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 270 · function

```
llvm::Init::~Init()
```

AST · строки 270–270

```
270 Пустое тело функции.
```

<a id="sym-1935188"></a>

## llvm::Init::isComplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 274 · function

```
bool llvm::Init::isComplete() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 274–274

```
274 Возвращает true
```

<a id="sym-1935189"></a>

## llvm::Init::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 277 · function

```
void llvm::Init::print(raw_ostream & OS) const
```

AST · строки 277–277

```
277 Операция — OS << getAsString()
```

<a id="sym-1935190"></a>

## llvm::Init::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 280 · prototype

```
std::string llvm::Init::getAsString() const
```

Явное объявление · строки 280–280

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935191"></a>

## llvm::Init::getAsUnquotedString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 285 · function

```
std::string llvm::Init::getAsUnquotedString() const
```

Возвращает результат getAsString без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 285–285

```
285 Возвращает getAsString()
```

<a id="sym-1935192"></a>

## llvm::Init::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 289 · prototype

```
void llvm::Init::dump() const
```

Комментарий исходника

```
dump - Debugging method that may be called through a debugger, just
invokes print on stderr.
```

<a id="sym-1935193"></a>

## llvm::Init::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 293 · prototype

```
Init * llvm::Init::convertInitializerTo(RecTy * Ty) const
```

Явное объявление · строки 293–293

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935194"></a>

## llvm::Init::convertInitializerBitRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 301 · function

```
Init * llvm::Init::convertInitializerBitRange(const std::vector<unsigned> & Bits) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 301–303

```
302 Возвращает nullptr
```

<a id="sym-1935195"></a>

## llvm::Init::convertInitListSlice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 311 · function

```
Init * llvm::Init::convertInitListSlice(const std::vector<unsigned> & Elements) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 311–313

```
312 Возвращает nullptr
```

<a id="sym-1935196"></a>

## llvm::Init::getFieldType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 319 · function

```
RecTy * llvm::Init::getFieldType(const std::string & FieldName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 319–321

```
320 Возвращает nullptr
```

<a id="sym-1935197"></a>

## llvm::Init::getFieldInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 327 · function

```
Init * llvm::Init::getFieldInit(Record & R,const RecordVal * RV,const std::string & FieldName) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 327–330

```
329 Возвращает nullptr
```

<a id="sym-1935198"></a>

## llvm::Init::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 337 · function

```
Init * llvm::Init::resolveReferences(Record & R,const RecordVal * RV) const
```

AST · строки 337–339

```
338 Возвращает const_cast<Init *>(this)
```

<a id="sym-1935199"></a>

## llvm::Init::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 343 · prototype

```
Init * llvm::Init::getBit(unsigned Bit) const
```

Явное объявление · строки 343–343

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935200"></a>

## llvm::Init::getBitVar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 347 · function

```
Init * llvm::Init::getBitVar() const
```

AST · строки 347–347

```
347 Возвращает const_cast<Init*>(this)
```

<a id="sym-1935201"></a>

## llvm::Init::getBitNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 351 · function

```
unsigned llvm::Init::getBitNum() const
```

AST · строки 351–351

```
351 Возвращает 0
```

<a id="sym-1935202"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 354 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const Init & I)
```

Границы Ctags · строки 354–356

```
355 Вызывает I.print(OS)
355 Возвращает OS
```

<a id="sym-1935203"></a>

## llvm::TypedInit::TypedInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 364 · prototype

```
llvm::TypedInit::TypedInit(const TypedInit & Other)
```

Явное объявление · строки 364–364

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935204"></a>

## llvm::TypedInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 365 · prototype

```
TypedInit & llvm::TypedInit::operator =(const TypedInit & Other)
```

Явное объявление · строки 365–365

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935205"></a>

## llvm::TypedInit::TypedInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 368 · function

```
llvm::TypedInit::TypedInit(InitKind K,RecTy * T)
```

AST · строки 368–368

```
368 Инициализирует — : Init(K), Ty(T)
368 Пустое тело функции.
```

<a id="sym-1935206"></a>

## llvm::TypedInit::~TypedInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 369 · function

```
llvm::TypedInit::~TypedInit()
```

AST · строки 369–373

```
371 Если (getKind() == IK_DefInit)
372   Операция — delete Ty
```

<a id="sym-1935207"></a>

## llvm::TypedInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 376 · function

```
bool llvm::TypedInit::classof(const Init * I)
```

AST · строки 376–379

```
377 Возвращает I->getKind() >= IK_FirstTypedInit && I->getKind() <= IK_LastTypedInit
```

<a id="sym-1935208"></a>

## llvm::TypedInit::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 380 · function

```
RecTy * llvm::TypedInit::getType() const
```

AST · строки 380–380

```
380 Возвращает Ty
```

<a id="sym-1935209"></a>

## llvm::TypedInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 382 · prototype

```
Init * llvm::TypedInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935210"></a>

## llvm::TypedInit::convertInitializerBitRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 385 · prototype

```
Init * llvm::TypedInit::convertInitializerBitRange(const std::vector<unsigned> & Bits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935211"></a>

## llvm::TypedInit::convertInitListSlice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 387 · prototype

```
Init * llvm::TypedInit::convertInitListSlice(const std::vector<unsigned> & Elements) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935212"></a>

## llvm::TypedInit::getFieldType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 393 · prototype

```
RecTy * llvm::TypedInit::getFieldType(const std::string & FieldName) const
```

Комментарий исходника

```
getFieldType - This method is used to implement the FieldInit class.
Implementors of this method should return the type of the named field if
they are of record type.
```

<a id="sym-1935213"></a>

## llvm::TypedInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 398 · prototype

```
Init * llvm::TypedInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935214"></a>

## llvm::UnsetInit::UnsetInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 405 · function

```
llvm::UnsetInit::UnsetInit()
```

AST · строки 405–405

```
405 Инициализирует — : Init(IK_UnsetInit)
405 Пустое тело функции.
```

<a id="sym-1935215"></a>

## llvm::UnsetInit::UnsetInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 406 · prototype

```
llvm::UnsetInit::UnsetInit(const UnsetInit &)
```

Явное объявление · строки 406–406

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935216"></a>

## llvm::UnsetInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 407 · prototype

```
UnsetInit & llvm::UnsetInit::operator =(const UnsetInit & Other)
```

Явное объявление · строки 407–407

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935217"></a>

## llvm::UnsetInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 410 · function

```
bool llvm::UnsetInit::classof(const Init * I)
```

AST · строки 410–412

```
411 Возвращает I->getKind() == IK_UnsetInit
```

<a id="sym-1935218"></a>

## llvm::UnsetInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 413 · prototype

```
UnsetInit * llvm::UnsetInit::get()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935219"></a>

## llvm::UnsetInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 415 · prototype

```
Init * llvm::UnsetInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935220"></a>

## llvm::UnsetInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 417 · function

```
Init * llvm::UnsetInit::getBit(unsigned Bit) const
```

AST · строки 417–419

```
418 Возвращает const_cast<UnsetInit*>(this)
```

<a id="sym-1935221"></a>

## llvm::UnsetInit::isComplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 421 · function

```
bool llvm::UnsetInit::isComplete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 421–421

```
421 Возвращает false
```

<a id="sym-1935222"></a>

## llvm::UnsetInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 422 · function

```
std::string llvm::UnsetInit::getAsString() const
```

AST · строки 422–422

```
422 Возвращает "?"
```

<a id="sym-1935223"></a>

## llvm::BitInit::BitInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 430 · function

```
llvm::BitInit::BitInit(bool V)
```

AST · строки 430–430

```
430 Инициализирует — : Init(IK_BitInit), Value(V)
430 Пустое тело функции.
```

<a id="sym-1935224"></a>

## llvm::BitInit::BitInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 431 · prototype

```
llvm::BitInit::BitInit(const BitInit & Other)
```

Явное объявление · строки 431–431

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935225"></a>

## llvm::BitInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 432 · prototype

```
BitInit & llvm::BitInit::operator =(BitInit & Other)
```

Явное объявление · строки 432–432

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935226"></a>

## llvm::BitInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 435 · function

```
bool llvm::BitInit::classof(const Init * I)
```

AST · строки 435–437

```
436 Возвращает I->getKind() == IK_BitInit
```

<a id="sym-1935227"></a>

## llvm::BitInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 438 · prototype

```
BitInit * llvm::BitInit::get(bool V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935228"></a>

## llvm::BitInit::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 440 · function

```
bool llvm::BitInit::getValue() const
```

AST · строки 440–440

```
440 Возвращает Value
```

<a id="sym-1935229"></a>

## llvm::BitInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 442 · prototype

```
Init * llvm::BitInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935230"></a>

## llvm::BitInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 444 · function

```
Init * llvm::BitInit::getBit(unsigned Bit) const
```

AST · строки 444–447

```
445 Вызывает assert(Bit < 1 && "Bit index out of range!")
446 Возвращает const_cast<BitInit*>(this)
```

<a id="sym-1935231"></a>

## llvm::BitInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 449 · function

```
std::string llvm::BitInit::getAsString() const
```

AST · строки 449–449

```
449 Возвращает Value ? "1" : "0"
```

<a id="sym-1935232"></a>

## llvm::BitsInit::BitsInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 458 · function

```
llvm::BitsInit::BitsInit(ArrayRef<Init * > Range)
```

AST · строки 458–460

```
459 Инициализирует — : TypedInit(IK_BitsInit, BitsRecTy::get(Range.size())), Bits(Range.begin(), Range.end())
460 Пустое тело функции.
```

<a id="sym-1935233"></a>

## llvm::BitsInit::BitsInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 462 · prototype

```
llvm::BitsInit::BitsInit(const BitsInit & Other)
```

Явное объявление · строки 462–462

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935234"></a>

## llvm::BitsInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 463 · prototype

```
BitsInit & llvm::BitsInit::operator =(const BitsInit & Other)
```

Явное объявление · строки 463–463

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935235"></a>

## llvm::BitsInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 466 · function

```
bool llvm::BitsInit::classof(const Init * I)
```

AST · строки 466–468

```
467 Возвращает I->getKind() == IK_BitsInit
```

<a id="sym-1935236"></a>

## llvm::BitsInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 469 · prototype

```
BitsInit * llvm::BitsInit::get(ArrayRef<Init * > Range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935237"></a>

## llvm::BitsInit::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 471 · prototype

```
void llvm::BitsInit::Profile(FoldingSetNodeID & ID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935238"></a>

## llvm::BitsInit::getNumBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 473 · function

```
unsigned llvm::BitsInit::getNumBits() const
```

Возвращает результат Bits.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 473–473

```
473 Возвращает Bits.size()
```

<a id="sym-1935239"></a>

## llvm::BitsInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 475 · prototype

```
Init * llvm::BitsInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935240"></a>

## llvm::BitsInit::convertInitializerBitRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 477 · prototype

```
Init * llvm::BitsInit::convertInitializerBitRange(const std::vector<unsigned> & Bits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935241"></a>

## llvm::BitsInit::isComplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 479 · function

```
bool llvm::BitsInit::isComplete() const
```

AST · строки 479–483

```
480 Цикл — for (unsigned i = 0; i != getNumBits(); ++i)
481   Если (!getBit(i)->isComplete())
481     Возвращает false
482 Возвращает true
```

<a id="sym-1935242"></a>

## llvm::BitsInit::allInComplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 484 · function

```
bool llvm::BitsInit::allInComplete() const
```

AST · строки 484–488

```
485 Цикл — for (unsigned i = 0; i != getNumBits(); ++i)
486   Если (getBit(i)->isComplete())
486     Возвращает false
487 Возвращает true
```

<a id="sym-1935243"></a>

## llvm::BitsInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 489 · prototype

```
std::string llvm::BitsInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935244"></a>

## llvm::BitsInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 494 · function

```
Init * llvm::BitsInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Передаёт управление llvm_unreachable с аргументами "Illegal element reference off bits<n>". Сам вызов записан как отдельная инструкция.

AST · строки 494–497

```
496 Вызывает llvm_unreachable("Illegal element reference off bits<n>")
```

<a id="sym-1935245"></a>

## llvm::BitsInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 499 · prototype

```
Init * llvm::BitsInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935246"></a>

## llvm::BitsInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 501 · function

```
Init * llvm::BitsInit::getBit(unsigned Bit) const
```

AST · строки 501–504

```
502 Вызывает assert(Bit < Bits.size() && "Bit index out of range!")
503 Возвращает Bits[Bit]
```

<a id="sym-1935247"></a>

## llvm::IntInit::IntInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 512 · function

```
llvm::IntInit::IntInit(int64_t V)
```

AST · строки 512–513

```
513 Инициализирует — : TypedInit(IK_IntInit, IntRecTy::get()), Value(V)
513 Пустое тело функции.
```

<a id="sym-1935248"></a>

## llvm::IntInit::IntInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 515 · prototype

```
llvm::IntInit::IntInit(const IntInit & Other)
```

Явное объявление · строки 515–515

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935249"></a>

## llvm::IntInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 516 · prototype

```
IntInit & llvm::IntInit::operator =(const IntInit & Other)
```

Явное объявление · строки 516–516

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935250"></a>

## llvm::IntInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 519 · function

```
bool llvm::IntInit::classof(const Init * I)
```

AST · строки 519–521

```
520 Возвращает I->getKind() == IK_IntInit
```

<a id="sym-1935251"></a>

## llvm::IntInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 522 · prototype

```
IntInit * llvm::IntInit::get(int64_t V)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935252"></a>

## llvm::IntInit::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 524 · function

```
int64_t llvm::IntInit::getValue() const
```

AST · строки 524–524

```
524 Возвращает Value
```

<a id="sym-1935253"></a>

## llvm::IntInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 526 · prototype

```
Init * llvm::IntInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935254"></a>

## llvm::IntInit::convertInitializerBitRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 528 · prototype

```
Init * llvm::IntInit::convertInitializerBitRange(const std::vector<unsigned> & Bits) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935255"></a>

## llvm::IntInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 530 · prototype

```
std::string llvm::IntInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935256"></a>

## llvm::IntInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 535 · function

```
Init * llvm::IntInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Передаёт управление llvm_unreachable с аргументами "Illegal element reference off int". Сам вызов записан как отдельная инструкция.

AST · строки 535–538

```
537 Вызывает llvm_unreachable("Illegal element reference off int")
```

<a id="sym-1935257"></a>

## llvm::IntInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 540 · function

```
Init * llvm::IntInit::getBit(unsigned Bit) const
```

AST · строки 540–542

```
541 Возвращает BitInit::get((Value & (1ULL << Bit)) != 0)
```

<a id="sym-1935258"></a>

## llvm::StringInit::StringInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 550 · function

```
llvm::StringInit::StringInit(const std::string & V)
```

AST · строки 550–551

```
551 Инициализирует — : TypedInit(IK_StringInit, StringRecTy::get()), Value(V)
551 Пустое тело функции.
```

<a id="sym-1935259"></a>

## llvm::StringInit::StringInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 553 · prototype

```
llvm::StringInit::StringInit(const StringInit & Other)
```

Явное объявление · строки 553–553

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935260"></a>

## llvm::StringInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 554 · prototype

```
StringInit & llvm::StringInit::operator =(const StringInit & Other)
```

Явное объявление · строки 554–554

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935261"></a>

## llvm::StringInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 557 · function

```
bool llvm::StringInit::classof(const Init * I)
```

AST · строки 557–559

```
558 Возвращает I->getKind() == IK_StringInit
```

<a id="sym-1935262"></a>

## llvm::StringInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 560 · prototype

```
StringInit * llvm::StringInit::get(StringRef)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935263"></a>

## llvm::StringInit::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 562 · function

```
const std::string & llvm::StringInit::getValue() const
```

Границы Ctags · строки 562–562

```
562 Возвращает Value
```

<a id="sym-1935264"></a>

## llvm::StringInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 564 · prototype

```
Init * llvm::StringInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935265"></a>

## llvm::StringInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 566 · function

```
std::string llvm::StringInit::getAsString() const
```

AST · строки 566–566

```
566 Возвращает "\"" + Value + "\""
```

<a id="sym-1935266"></a>

## llvm::StringInit::getAsUnquotedString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 567 · function

```
std::string llvm::StringInit::getAsUnquotedString() const
```

AST · строки 567–567

```
567 Возвращает Value
```

<a id="sym-1935267"></a>

## llvm::StringInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 572 · function

```
Init * llvm::StringInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Передаёт управление llvm_unreachable с аргументами "Illegal element reference off string". Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает llvm_unreachable("Illegal element reference off string")
```

<a id="sym-1935268"></a>

## llvm::StringInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 577 · function

```
Init * llvm::StringInit::getBit(unsigned Bit) const
```

Передаёт управление llvm_unreachable с аргументами "Illegal bit reference off string". Сам вызов записан как отдельная инструкция.

AST · строки 577–579

```
578 Вызывает llvm_unreachable("Illegal bit reference off string")
```

<a id="sym-1935269"></a>

## llvm::ListInit::ListInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 591 · function

```
llvm::ListInit::ListInit(ArrayRef<Init * > Range,RecTy * EltTy)
```

AST · строки 591–593

```
592 Инициализирует — : TypedInit(IK_ListInit, ListRecTy::get(EltTy)), Values(Range.begin(), Range.end())
593 Пустое тело функции.
```

<a id="sym-1935270"></a>

## llvm::ListInit::ListInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 595 · prototype

```
llvm::ListInit::ListInit(const ListInit & Other)
```

Явное объявление · строки 595–595

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935271"></a>

## llvm::ListInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 596 · prototype

```
ListInit & llvm::ListInit::operator =(const ListInit & Other)
```

Явное объявление · строки 596–596

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935272"></a>

## llvm::ListInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 599 · function

```
bool llvm::ListInit::classof(const Init * I)
```

AST · строки 599–601

```
600 Возвращает I->getKind() == IK_ListInit
```

<a id="sym-1935273"></a>

## llvm::ListInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 602 · prototype

```
ListInit * llvm::ListInit::get(ArrayRef<Init * > Range,RecTy * EltTy)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935274"></a>

## llvm::ListInit::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 604 · prototype

```
void llvm::ListInit::Profile(FoldingSetNodeID & ID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935275"></a>

## llvm::ListInit::getElement

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 606 · function

```
Init * llvm::ListInit::getElement(unsigned i) const
```

AST · строки 606–609

```
607 Вызывает assert(i < Values.size() && "List element index out of range!")
608 Возвращает Values[i]
```

<a id="sym-1935276"></a>

## llvm::ListInit::getElementAsRecord

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 611 · prototype

```
Record * llvm::ListInit::getElementAsRecord(unsigned i) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935277"></a>

## llvm::ListInit::convertInitListSlice

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 614 · prototype

```
Init * llvm::ListInit::convertInitListSlice(const std::vector<unsigned> & Elements) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935278"></a>

## llvm::ListInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 616 · prototype

```
Init * llvm::ListInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935279"></a>

## llvm::ListInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 623 · prototype

```
Init * llvm::ListInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Комментарий исходника

```
resolveReferences - This method is used by classes that refer to other
variables which may not be defined at the time they expression is formed.
If a value is set for the variable later, this method will be called on
users of the value to allow the value to propagate out.
```

<a id="sym-1935280"></a>

## llvm::ListInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 625 · prototype

```
std::string llvm::ListInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935281"></a>

## llvm::ListInit::getValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 627 · function

```
ArrayRef<Init * > llvm::ListInit::getValues() const
```

AST · строки 627–627

```
627 Возвращает Values
```

<a id="sym-1935282"></a>

## llvm::ListInit::begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 629 · function

```
const_iterator llvm::ListInit::begin() const
```

Возвращает результат Values.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 629–629

```
629 Возвращает Values.begin()
```

<a id="sym-1935283"></a>

## llvm::ListInit::end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 630 · function

```
const_iterator llvm::ListInit::end() const
```

Возвращает результат Values.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 630–630

```
630 Возвращает Values.end()
```

<a id="sym-1935284"></a>

## llvm::ListInit::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 632 · function

```
size_t llvm::ListInit::size() const
```

Возвращает результат Values.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 632–632

```
632 Возвращает Values.size()
```

<a id="sym-1935285"></a>

## llvm::ListInit::empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 633 · function

```
bool llvm::ListInit::empty() const
```

Возвращает результат Values.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–633

```
633 Возвращает Values.empty()
```

<a id="sym-1935286"></a>

## llvm::ListInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 638 · prototype

```
Init * llvm::ListInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Комментарий исходника

```
resolveListElementReference - This method is used to implement
VarListElementInit::resolveReferences.  If the list element is resolvable
now, we return the resolved value, otherwise we return null.
```

<a id="sym-1935287"></a>

## llvm::ListInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 641 · function

```
Init * llvm::ListInit::getBit(unsigned Bit) const
```

Передаёт управление llvm_unreachable с аргументами "Illegal bit reference off list". Сам вызов записан как отдельная инструкция.

AST · строки 641–643

```
642 Вызывает llvm_unreachable("Illegal bit reference off list")
```

<a id="sym-1935288"></a>

## llvm::OpInit::OpInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 649 · prototype

```
llvm::OpInit::OpInit(const OpInit & Other)
```

Явное объявление · строки 649–649

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935289"></a>

## llvm::OpInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 650 · prototype

```
OpInit & llvm::OpInit::operator =(OpInit & Other)
```

Явное объявление · строки 650–650

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935290"></a>

## llvm::OpInit::OpInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 653 · function

```
llvm::OpInit::OpInit(InitKind K,RecTy * Type)
```

AST · строки 653–653

```
653 Инициализирует — : TypedInit(K, Type)
653 Пустое тело функции.
```

<a id="sym-1935291"></a>

## llvm::OpInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 656 · function

```
bool llvm::OpInit::classof(const Init * I)
```

AST · строки 656–659

```
657 Возвращает I->getKind() >= IK_FirstOpInit && I->getKind() <= IK_LastOpInit
```

<a id="sym-1935292"></a>

## llvm::OpInit::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 661 · prototype

```
OpInit * llvm::OpInit::clone(std::vector<Init * > & Operands) const
```

Явное объявление · строки 661–661

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935293"></a>

## llvm::OpInit::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 663 · prototype

```
unsigned llvm::OpInit::getNumOperands() const
```

Явное объявление · строки 663–663

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935294"></a>

## llvm::OpInit::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 664 · prototype

```
Init * llvm::OpInit::getOperand(unsigned i) const
```

Явное объявление · строки 664–664

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935295"></a>

## llvm::OpInit::Fold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 668 · prototype

```
Init * llvm::OpInit::Fold(Record * CurRec,MultiClass * CurMultiClass) const
```

Явное объявление · строки 668–668

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935296"></a>

## llvm::OpInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 670 · prototype

```
Init * llvm::OpInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935297"></a>

## llvm::OpInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 673 · prototype

```
Init * llvm::OpInit::getBit(unsigned Bit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935298"></a>

## llvm::UnOpInit::UnOpInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 686 · function

```
llvm::UnOpInit::UnOpInit(UnaryOp opc,Init * lhs,RecTy * Type)
```

AST · строки 686–687

```
687 Инициализирует — : OpInit(IK_UnOpInit, Type), Opc(opc), LHS(lhs)
687 Пустое тело функции.
```

<a id="sym-1935299"></a>

## llvm::UnOpInit::UnOpInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 689 · prototype

```
llvm::UnOpInit::UnOpInit(const UnOpInit & Other)
```

Явное объявление · строки 689–689

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935300"></a>

## llvm::UnOpInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 690 · prototype

```
UnOpInit & llvm::UnOpInit::operator =(const UnOpInit & Other)
```

Явное объявление · строки 690–690

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935301"></a>

## llvm::UnOpInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 693 · function

```
bool llvm::UnOpInit::classof(const Init * I)
```

AST · строки 693–695

```
694 Возвращает I->getKind() == IK_UnOpInit
```

<a id="sym-1935302"></a>

## llvm::UnOpInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 696 · prototype

```
UnOpInit * llvm::UnOpInit::get(UnaryOp opc,Init * lhs,RecTy * Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935303"></a>

## llvm::UnOpInit::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 699 · function

```
OpInit * llvm::UnOpInit::clone(std::vector<Init * > & Operands) const
```

AST · строки 699–703

```
700 Вызывает assert(Operands.size() == 1 && "Wrong number of operands for unary operation")
702 Возвращает UnOpInit::get(getOpcode(), *Operands.begin(), getType())
```

<a id="sym-1935304"></a>

## llvm::UnOpInit::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 705 · function

```
unsigned llvm::UnOpInit::getNumOperands() const
```

AST · строки 705–705

```
705 Возвращает 1
```

<a id="sym-1935305"></a>

## llvm::UnOpInit::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 706 · function

```
Init * llvm::UnOpInit::getOperand(unsigned i) const
```

AST · строки 706–709

```
707 Вызывает assert(i == 0 && "Invalid operand id for unary operator")
708 Возвращает getOperand()
```

<a id="sym-1935306"></a>

## llvm::UnOpInit::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 711 · function

```
UnaryOp llvm::UnOpInit::getOpcode() const
```

AST · строки 711–711

```
711 Возвращает Opc
```

<a id="sym-1935307"></a>

## llvm::UnOpInit::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 712 · function

```
Init * llvm::UnOpInit::getOperand() const
```

AST · строки 712–712

```
712 Возвращает LHS
```

<a id="sym-1935308"></a>

## llvm::UnOpInit::Fold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 716 · prototype

```
Init * llvm::UnOpInit::Fold(Record * CurRec,MultiClass * CurMultiClass) const
```

Комментарий исходника

```
Fold - If possible, fold this to a simpler init.  Return this if not
possible to fold.
```

<a id="sym-1935309"></a>

## llvm::UnOpInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 718 · prototype

```
Init * llvm::UnOpInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935310"></a>

## llvm::UnOpInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 720 · prototype

```
std::string llvm::UnOpInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935311"></a>

## llvm::BinOpInit::BinOpInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 733 · function

```
llvm::BinOpInit::BinOpInit(BinaryOp opc,Init * lhs,Init * rhs,RecTy * Type)
```

AST · строки 733–734

```
733 Инициализирует — : OpInit(IK_BinOpInit, Type), Opc(opc), LHS(lhs), RHS(rhs)
734 Пустое тело функции.
```

<a id="sym-1935312"></a>

## llvm::BinOpInit::BinOpInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 736 · prototype

```
llvm::BinOpInit::BinOpInit(const BinOpInit & Other)
```

Явное объявление · строки 736–736

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935313"></a>

## llvm::BinOpInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 737 · prototype

```
BinOpInit & llvm::BinOpInit::operator =(const BinOpInit & Other)
```

Явное объявление · строки 737–737

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935314"></a>

## llvm::BinOpInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 740 · function

```
bool llvm::BinOpInit::classof(const Init * I)
```

AST · строки 740–742

```
741 Возвращает I->getKind() == IK_BinOpInit
```

<a id="sym-1935315"></a>

## llvm::BinOpInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 743 · prototype

```
BinOpInit * llvm::BinOpInit::get(BinaryOp opc,Init * lhs,Init * rhs,RecTy * Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935316"></a>

## llvm::BinOpInit::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 747 · function

```
OpInit * llvm::BinOpInit::clone(std::vector<Init * > & Operands) const
```

AST · строки 747–751

```
748 Вызывает assert(Operands.size() == 2 && "Wrong number of operands for binary operation")
750 Возвращает BinOpInit::get(getOpcode(), Operands[0], Operands[1], getType())
```

<a id="sym-1935317"></a>

## llvm::BinOpInit::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 753 · function

```
unsigned llvm::BinOpInit::getNumOperands() const
```

AST · строки 753–753

```
753 Возвращает 2
```

<a id="sym-1935318"></a>

## llvm::BinOpInit::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 754 · function

```
Init * llvm::BinOpInit::getOperand(unsigned i) const
```

AST · строки 754–760

```
755 Выбор ветви — switch (i)
756   Ветка default
756     Вызывает llvm_unreachable("Invalid operand id for binary operator")
757   Ветка 0
757     Возвращает getLHS()
758   Ветка 1
758     Возвращает getRHS()
```

<a id="sym-1935319"></a>

## llvm::BinOpInit::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 762 · function

```
BinaryOp llvm::BinOpInit::getOpcode() const
```

AST · строки 762–762

```
762 Возвращает Opc
```

<a id="sym-1935320"></a>

## llvm::BinOpInit::getLHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 763 · function

```
Init * llvm::BinOpInit::getLHS() const
```

AST · строки 763–763

```
763 Возвращает LHS
```

<a id="sym-1935321"></a>

## llvm::BinOpInit::getRHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 764 · function

```
Init * llvm::BinOpInit::getRHS() const
```

AST · строки 764–764

```
764 Возвращает RHS
```

<a id="sym-1935322"></a>

## llvm::BinOpInit::Fold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 768 · prototype

```
Init * llvm::BinOpInit::Fold(Record * CurRec,MultiClass * CurMultiClass) const
```

Комментарий исходника

```
Fold - If possible, fold this to a simpler init.  Return this if not
possible to fold.
```

<a id="sym-1935323"></a>

## llvm::BinOpInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 770 · prototype

```
Init * llvm::BinOpInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935324"></a>

## llvm::BinOpInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 772 · prototype

```
std::string llvm::BinOpInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935325"></a>

## llvm::TernOpInit::TernOpInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 785 · function

```
llvm::TernOpInit::TernOpInit(TernaryOp opc,Init * lhs,Init * mhs,Init * rhs,RecTy * Type)
```

AST · строки 785–787

```
786 Инициализирует — : OpInit(IK_TernOpInit, Type), Opc(opc), LHS(lhs), MHS(mhs), RHS(rhs)
787 Пустое тело функции.
```

<a id="sym-1935326"></a>

## llvm::TernOpInit::TernOpInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 789 · prototype

```
llvm::TernOpInit::TernOpInit(const TernOpInit & Other)
```

Явное объявление · строки 789–789

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935327"></a>

## llvm::TernOpInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 790 · prototype

```
TernOpInit & llvm::TernOpInit::operator =(const TernOpInit & Other)
```

Явное объявление · строки 790–790

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935328"></a>

## llvm::TernOpInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 793 · function

```
bool llvm::TernOpInit::classof(const Init * I)
```

AST · строки 793–795

```
794 Возвращает I->getKind() == IK_TernOpInit
```

<a id="sym-1935329"></a>

## llvm::TernOpInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 796 · prototype

```
TernOpInit * llvm::TernOpInit::get(TernaryOp opc,Init * lhs,Init * mhs,Init * rhs,RecTy * Type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935330"></a>

## llvm::TernOpInit::clone

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 801 · function

```
OpInit * llvm::TernOpInit::clone(std::vector<Init * > & Operands) const
```

AST · строки 801–806

```
802 Вызывает assert(Operands.size() == 3 && "Wrong number of operands for ternary operation")
804 Возвращает TernOpInit::get(getOpcode(), Operands[0], Operands[1], Operands[2], getType())
```

<a id="sym-1935331"></a>

## llvm::TernOpInit::getNumOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 808 · function

```
unsigned llvm::TernOpInit::getNumOperands() const
```

AST · строки 808–808

```
808 Возвращает 3
```

<a id="sym-1935332"></a>

## llvm::TernOpInit::getOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 809 · function

```
Init * llvm::TernOpInit::getOperand(unsigned i) const
```

AST · строки 809–816

```
810 Выбор ветви — switch (i)
811   Ветка default
811     Вызывает llvm_unreachable("Invalid operand id for ternary operator")
812   Ветка 0
812     Возвращает getLHS()
813   Ветка 1
813     Возвращает getMHS()
814   Ветка 2
814     Возвращает getRHS()
```

<a id="sym-1935333"></a>

## llvm::TernOpInit::getOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 818 · function

```
TernaryOp llvm::TernOpInit::getOpcode() const
```

AST · строки 818–818

```
818 Возвращает Opc
```

<a id="sym-1935334"></a>

## llvm::TernOpInit::getLHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 819 · function

```
Init * llvm::TernOpInit::getLHS() const
```

AST · строки 819–819

```
819 Возвращает LHS
```

<a id="sym-1935335"></a>

## llvm::TernOpInit::getMHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 820 · function

```
Init * llvm::TernOpInit::getMHS() const
```

AST · строки 820–820

```
820 Возвращает MHS
```

<a id="sym-1935336"></a>

## llvm::TernOpInit::getRHS

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 821 · function

```
Init * llvm::TernOpInit::getRHS() const
```

AST · строки 821–821

```
821 Возвращает RHS
```

<a id="sym-1935337"></a>

## llvm::TernOpInit::Fold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 825 · prototype

```
Init * llvm::TernOpInit::Fold(Record * CurRec,MultiClass * CurMultiClass) const
```

Комментарий исходника

```
Fold - If possible, fold this to a simpler init.  Return this if not
possible to fold.
```

<a id="sym-1935338"></a>

## llvm::TernOpInit::isComplete

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 827 · function

```
bool llvm::TernOpInit::isComplete() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 827–827

```
827 Возвращает false
```

<a id="sym-1935339"></a>

## llvm::TernOpInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 829 · prototype

```
Init * llvm::TernOpInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935340"></a>

## llvm::TernOpInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 831 · prototype

```
std::string llvm::TernOpInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935341"></a>

## llvm::VarInit::VarInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 839 · function

```
llvm::VarInit::VarInit(const std::string & VN,RecTy * T)
```

AST · строки 839–840

```
840 Инициализирует — : TypedInit(IK_VarInit, T), VarName(StringInit::get(VN))
840 Пустое тело функции.
```

<a id="sym-1935342"></a>

## llvm::VarInit::VarInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 841 · function

```
llvm::VarInit::VarInit(Init * VN,RecTy * T)
```

AST · строки 841–842

```
842 Инициализирует — : TypedInit(IK_VarInit, T), VarName(VN)
842 Пустое тело функции.
```

<a id="sym-1935343"></a>

## llvm::VarInit::VarInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 844 · prototype

```
llvm::VarInit::VarInit(const VarInit & Other)
```

Явное объявление · строки 844–844

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935344"></a>

## llvm::VarInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 845 · prototype

```
VarInit & llvm::VarInit::operator =(const VarInit & Other)
```

Явное объявление · строки 845–845

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935345"></a>

## llvm::VarInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 848 · function

```
bool llvm::VarInit::classof(const Init * I)
```

AST · строки 848–850

```
849 Возвращает I->getKind() == IK_VarInit
```

<a id="sym-1935346"></a>

## llvm::VarInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 851 · prototype

```
VarInit * llvm::VarInit::get(const std::string & VN,RecTy * T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935347"></a>

## llvm::VarInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 852 · prototype

```
VarInit * llvm::VarInit::get(Init * VN,RecTy * T)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935348"></a>

## llvm::VarInit::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 854 · prototype

```
const std::string & llvm::VarInit::getName() const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 876](symbols-1936.md#sym-1935356)

<a id="sym-1935349"></a>

## llvm::VarInit::getNameInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 855 · function

```
Init * llvm::VarInit::getNameInit() const
```

AST · строки 855–855

```
855 Возвращает VarName
```

<a id="sym-1935350"></a>

## llvm::VarInit::getNameInitAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 856 · function

```
std::string llvm::VarInit::getNameInitAsString() const
```

AST · строки 856–858

```
857 Возвращает getNameInit()->getAsUnquotedString()
```

<a id="sym-1935351"></a>

## llvm::VarInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 860 · prototype

```
Init * llvm::VarInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935352"></a>

## llvm::VarInit::getFieldType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 863 · prototype

```
RecTy * llvm::VarInit::getFieldType(const std::string & FieldName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935353"></a>

## llvm::VarInit::getFieldInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 864 · prototype

```
Init * llvm::VarInit::getFieldInit(Record & R,const RecordVal * RV,const std::string & FieldName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935354"></a>

## llvm::VarInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 872 · prototype

```
Init * llvm::VarInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Комментарий исходника

```
resolveReferences - This method is used by classes that refer to other
variables which may not be defined at the time they expression is formed.
If a value is set for the variable later, this method will be called on
users of the value to allow the value to propagate out.
```

<a id="sym-1935355"></a>

## llvm::VarInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 874 · prototype

```
Init * llvm::VarInit::getBit(unsigned Bit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935356"></a>

## llvm::VarInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 876 · function

```
std::string llvm::VarInit::getAsString() const
```

Возвращает результат getName без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 876–876

```
876 Возвращает getName()
```

<a id="sym-1935357"></a>

## llvm::VarBitInit::VarBitInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 885 · function

```
llvm::VarBitInit::VarBitInit(TypedInit * T,unsigned B)
```

AST · строки 885–891

```
885 Инициализирует — : Init(IK_VarBitInit), TI(T), Bit(B)
886 Вызывает assert(T->getType() && (isa<IntRecTy>(T->getType()) || (isa<BitsRecTy>(T->getType()) && cast<BitsRecTy>(T->getType())->getNumBits() > B)) && "Illegal VarBitInit expression!")
```

<a id="sym-1935358"></a>

## llvm::VarBitInit::VarBitInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 893 · prototype

```
llvm::VarBitInit::VarBitInit(const VarBitInit & Other)
```

Явное объявление · строки 893–893

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935359"></a>

## llvm::VarBitInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 894 · prototype

```
VarBitInit & llvm::VarBitInit::operator =(const VarBitInit & Other)
```

Явное объявление · строки 894–894

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935360"></a>

## llvm::VarBitInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 897 · function

```
bool llvm::VarBitInit::classof(const Init * I)
```

AST · строки 897–899

```
898 Возвращает I->getKind() == IK_VarBitInit
```

<a id="sym-1935361"></a>

## llvm::VarBitInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 900 · prototype

```
VarBitInit * llvm::VarBitInit::get(TypedInit * T,unsigned B)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935362"></a>

## llvm::VarBitInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 902 · prototype

```
Init * llvm::VarBitInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935363"></a>

## llvm::VarBitInit::getBitVar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 904 · function

```
Init * llvm::VarBitInit::getBitVar() const
```

AST · строки 904–904

```
904 Возвращает TI
```

<a id="sym-1935364"></a>

## llvm::VarBitInit::getBitNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 905 · function

```
unsigned llvm::VarBitInit::getBitNum() const
```

AST · строки 905–905

```
905 Возвращает Bit
```

<a id="sym-1935365"></a>

## llvm::VarBitInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 907 · prototype

```
std::string llvm::VarBitInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935366"></a>

## llvm::VarBitInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 908 · prototype

```
Init * llvm::VarBitInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935367"></a>

## llvm::VarBitInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 910 · function

```
Init * llvm::VarBitInit::getBit(unsigned B) const
```

AST · строки 910–913

```
911 Вызывает assert(B < 1 && "Bit index out of range!")
912 Возвращает const_cast<VarBitInit*>(this)
```

<a id="sym-1935368"></a>

## llvm::VarListElementInit::VarListElementInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 922 · function

```
llvm::VarListElementInit::VarListElementInit(TypedInit * T,unsigned E)
```

AST · строки 922–928

```
923 Инициализирует — : TypedInit(IK_VarListElementInit, cast<ListRecTy>(T->getType())->getElementType()), TI(T), Element(E)
926 Вызывает assert(T->getType() && isa<ListRecTy>(T->getType()) && "Illegal VarBitInit expression!")
```

<a id="sym-1935369"></a>

## llvm::VarListElementInit::VarListElementInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 930 · prototype

```
llvm::VarListElementInit::VarListElementInit(const VarListElementInit & Other)
```

Явное объявление · строки 930–930

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935370"></a>

## llvm::VarListElementInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 931 · prototype

```
void llvm::VarListElementInit::operator =(const VarListElementInit & Other)
```

Явное объявление · строки 931–931

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935371"></a>

## llvm::VarListElementInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 934 · function

```
bool llvm::VarListElementInit::classof(const Init * I)
```

AST · строки 934–936

```
935 Возвращает I->getKind() == IK_VarListElementInit
```

<a id="sym-1935372"></a>

## llvm::VarListElementInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 937 · prototype

```
VarListElementInit * llvm::VarListElementInit::get(TypedInit * T,unsigned E)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935373"></a>

## llvm::VarListElementInit::getVariable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 939 · function

```
TypedInit * llvm::VarListElementInit::getVariable() const
```

AST · строки 939–939

```
939 Возвращает TI
```

<a id="sym-1935374"></a>

## llvm::VarListElementInit::getElementNum

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 940 · function

```
unsigned llvm::VarListElementInit::getElementNum() const
```

AST · строки 940–940

```
940 Возвращает Element
```

<a id="sym-1935375"></a>

## llvm::VarListElementInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 945 · prototype

```
Init * llvm::VarListElementInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Комментарий исходника

```
resolveListElementReference - This method is used to implement
VarListElementInit::resolveReferences.  If the list element is resolvable
now, we return the resolved value, otherwise we return null.
```

<a id="sym-1935376"></a>

## llvm::VarListElementInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 948 · prototype

```
std::string llvm::VarListElementInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935377"></a>

## llvm::VarListElementInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 949 · prototype

```
Init * llvm::VarListElementInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935378"></a>

## llvm::VarListElementInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 951 · prototype

```
Init * llvm::VarListElementInit::getBit(unsigned Bit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935379"></a>

## llvm::DefInit::DefInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 959 · function

```
llvm::DefInit::DefInit(Record * D,RecordRecTy * T)
```

AST · строки 959–959

```
959 Инициализирует — : TypedInit(IK_DefInit, T), Def(D)
959 Пустое тело функции.
```

<a id="sym-1935380"></a>

## llvm::DefInit::DefInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 962 · prototype

```
llvm::DefInit::DefInit(const DefInit & Other)
```

Явное объявление · строки 962–962

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935381"></a>

## llvm::DefInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 963 · prototype

```
DefInit & llvm::DefInit::operator =(const DefInit & Other)
```

Явное объявление · строки 963–963

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935382"></a>

## llvm::DefInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 966 · function

```
bool llvm::DefInit::classof(const Init * I)
```

AST · строки 966–968

```
967 Возвращает I->getKind() == IK_DefInit
```

<a id="sym-1935383"></a>

## llvm::DefInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 969 · prototype

```
DefInit * llvm::DefInit::get(Record *)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935384"></a>

## llvm::DefInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 971 · prototype

```
Init * llvm::DefInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935385"></a>

## llvm::DefInit::getDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 973 · function

```
Record * llvm::DefInit::getDef() const
```

AST · строки 973–973

```
973 Возвращает Def
```

<a id="sym-1935386"></a>

## llvm::DefInit::getFieldType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 977 · prototype

```
RecTy * llvm::DefInit::getFieldType(const std::string & FieldName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935387"></a>

## llvm::DefInit::getFieldInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 978 · prototype

```
Init * llvm::DefInit::getFieldInit(Record & R,const RecordVal * RV,const std::string & FieldName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935388"></a>

## llvm::DefInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 981 · prototype

```
std::string llvm::DefInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935389"></a>

## llvm::DefInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 983 · function

```
Init * llvm::DefInit::getBit(unsigned Bit) const
```

Передаёт управление llvm_unreachable с аргументами "Illegal bit reference off def". Сам вызов записан как отдельная инструкция.

AST · строки 983–985

```
984 Вызывает llvm_unreachable("Illegal bit reference off def")
```

<a id="sym-1935390"></a>

## llvm::DefInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 990 · function

```
Init * llvm::DefInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Передаёт управление llvm_unreachable с аргументами "Illegal element reference off def". Сам вызов записан как отдельная инструкция.

AST · строки 990–993

```
992 Вызывает llvm_unreachable("Illegal element reference off def")
```

<a id="sym-1935391"></a>

## llvm::FieldInit::FieldInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1002 · function

```
llvm::FieldInit::FieldInit(Init * R,const std::string & FN)
```

AST · строки 1002–1005

```
1003 Инициализирует — : TypedInit(IK_FieldInit, R->getFieldType(FN)), Rec(R), FieldName(FN)
1004 Вызывает assert(getType() && "FieldInit with non-record type!")
```

<a id="sym-1935392"></a>

## llvm::FieldInit::FieldInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1007 · prototype

```
llvm::FieldInit::FieldInit(const FieldInit & Other)
```

Явное объявление · строки 1007–1007

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935393"></a>

## llvm::FieldInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1008 · prototype

```
FieldInit & llvm::FieldInit::operator =(const FieldInit & Other)
```

Явное объявление · строки 1008–1008

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935394"></a>

## llvm::FieldInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1011 · function

```
bool llvm::FieldInit::classof(const Init * I)
```

AST · строки 1011–1013

```
1012 Возвращает I->getKind() == IK_FieldInit
```

<a id="sym-1935395"></a>

## llvm::FieldInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1014 · prototype

```
FieldInit * llvm::FieldInit::get(Init * R,const std::string & FN)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935396"></a>

## llvm::FieldInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1016 · prototype

```
Init * llvm::FieldInit::getBit(unsigned Bit) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935397"></a>

## llvm::FieldInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1018 · prototype

```
Init * llvm::FieldInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935398"></a>

## llvm::FieldInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1021 · prototype

```
Init * llvm::FieldInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935399"></a>

## llvm::FieldInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1023 · function

```
std::string llvm::FieldInit::getAsString() const
```

AST · строки 1023–1025

```
1024 Возвращает Rec->getAsString() + "." + FieldName
```

<a id="sym-1935400"></a>

## llvm::DagInit::DagInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1038 · function

```
llvm::DagInit::DagInit(Init * V,const std::string & VN,ArrayRef<Init * > ArgRange,ArrayRef<std::string> NameRange)
```

AST · строки 1038–1043

```
1041 Инициализирует — : TypedInit(IK_DagInit, DagRecTy::get()), Val(V), ValName(VN), Args(ArgRange.begin(), ArgRange.end()), ArgNames(NameRange.begin(), NameRange.end())
1043 Пустое тело функции.
```

<a id="sym-1935401"></a>

## llvm::DagInit::DagInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1045 · prototype

```
llvm::DagInit::DagInit(const DagInit & Other)
```

Явное объявление · строки 1045–1045

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935402"></a>

## llvm::DagInit::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1046 · prototype

```
DagInit & llvm::DagInit::operator =(const DagInit & Other)
```

Явное объявление · строки 1046–1046

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935403"></a>

## llvm::DagInit::classof

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1049 · function

```
bool llvm::DagInit::classof(const Init * I)
```

AST · строки 1049–1051

```
1050 Возвращает I->getKind() == IK_DagInit
```

<a id="sym-1935404"></a>

## llvm::DagInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1052 · prototype

```
DagInit * llvm::DagInit::get(Init * V,const std::string & VN,ArrayRef<Init * > ArgRange,ArrayRef<std::string> NameRange)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935405"></a>

## llvm::DagInit::get

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1055 · prototype

```
DagInit * llvm::DagInit::get(Init * V,const std::string & VN,const std::vector<std::pair<Init *,std::string>> & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935406"></a>

## llvm::DagInit::Profile

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1059 · prototype

```
void llvm::DagInit::Profile(FoldingSetNodeID & ID) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935407"></a>

## llvm::DagInit::convertInitializerTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1061 · prototype

```
Init * llvm::DagInit::convertInitializerTo(RecTy * Ty) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935408"></a>

## llvm::DagInit::getOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1063 · function

```
Init * llvm::DagInit::getOperator() const
```

AST · строки 1063–1063

```
1063 Возвращает Val
```

<a id="sym-1935409"></a>

## llvm::DagInit::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1065 · function

```
const std::string & llvm::DagInit::getName() const
```

Границы Ctags · строки 1065–1065

```
1065 Возвращает ValName
```

<a id="sym-1935410"></a>

## llvm::DagInit::getNumArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1067 · function

```
unsigned llvm::DagInit::getNumArgs() const
```

Возвращает результат Args.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1067–1067

```
1067 Возвращает Args.size()
```

<a id="sym-1935411"></a>

## llvm::DagInit::getArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1068 · function

```
Init * llvm::DagInit::getArg(unsigned Num) const
```

AST · строки 1068–1071

```
1069 Вызывает assert(Num < Args.size() && "Arg number out of range!")
1070 Возвращает Args[Num]
```

<a id="sym-1935412"></a>

## llvm::DagInit::getArgName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1072 · function

```
const std::string & llvm::DagInit::getArgName(unsigned Num) const
```

Границы Ctags · строки 1072–1075

```
1073 Вызывает assert(Num < ArgNames.size() && "Arg number out of range!")
1074 Возвращает ArgNames[Num]
```

<a id="sym-1935413"></a>

## llvm::DagInit::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1077 · prototype

```
Init * llvm::DagInit::resolveReferences(Record & R,const RecordVal * RV) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935414"></a>

## llvm::DagInit::getAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1079 · prototype

```
std::string llvm::DagInit::getAsString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935415"></a>

## llvm::DagInit::arg_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1084 · function

```
const_arg_iterator llvm::DagInit::arg_begin() const
```

Возвращает результат Args.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1084–1084

```
1084 Возвращает Args.begin()
```

<a id="sym-1935416"></a>

## llvm::DagInit::arg_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1085 · function

```
const_arg_iterator llvm::DagInit::arg_end() const
```

Возвращает результат Args.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1085–1085

```
1085 Возвращает Args.end()
```

<a id="sym-1935417"></a>

## llvm::DagInit::arg_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1087 · function

```
size_t llvm::DagInit::arg_size() const
```

Возвращает результат Args.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1087–1087

```
1087 Возвращает Args.size()
```

<a id="sym-1935418"></a>

## llvm::DagInit::arg_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1088 · function

```
bool llvm::DagInit::arg_empty() const
```

Возвращает результат Args.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1088–1088

```
1088 Возвращает Args.empty()
```

<a id="sym-1935419"></a>

## llvm::DagInit::name_begin

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1090 · function

```
const_name_iterator llvm::DagInit::name_begin() const
```

Возвращает результат ArgNames.begin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1090–1090

```
1090 Возвращает ArgNames.begin()
```

<a id="sym-1935420"></a>

## llvm::DagInit::name_end

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1091 · function

```
const_name_iterator llvm::DagInit::name_end() const
```

Возвращает результат ArgNames.end без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1091–1091

```
1091 Возвращает ArgNames.end()
```

<a id="sym-1935421"></a>

## llvm::DagInit::name_size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1093 · function

```
size_t llvm::DagInit::name_size() const
```

Возвращает результат ArgNames.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1093–1093

```
1093 Возвращает ArgNames.size()
```

<a id="sym-1935422"></a>

## llvm::DagInit::name_empty

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1094 · function

```
bool llvm::DagInit::name_empty() const
```

Возвращает результат ArgNames.empty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1094–1094

```
1094 Возвращает ArgNames.empty()
```

<a id="sym-1935423"></a>

## llvm::DagInit::getBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1096 · function

```
Init * llvm::DagInit::getBit(unsigned Bit) const
```

Передаёт управление llvm_unreachable с аргументами "Illegal bit reference off dag". Сам вызов записан как отдельная инструкция.

AST · строки 1096–1098

```
1097 Вызывает llvm_unreachable("Illegal bit reference off dag")
```

<a id="sym-1935424"></a>

## llvm::DagInit::resolveListElementReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1100 · function

```
Init * llvm::DagInit::resolveListElementReference(Record & R,const RecordVal * RV,unsigned Elt) const
```

Передаёт управление llvm_unreachable с аргументами "Illegal element reference off dag". Сам вызов записан как отдельная инструкция.

AST · строки 1100–1103

```
1102 Вызывает llvm_unreachable("Illegal element reference off dag")
```

<a id="sym-1935425"></a>

## llvm::RecordVal::RecordVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1117 · prototype

```
llvm::RecordVal::RecordVal(Init * N,RecTy * T,bool P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935426"></a>

## llvm::RecordVal::RecordVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1118 · prototype

```
llvm::RecordVal::RecordVal(const std::string & N,RecTy * T,bool P)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935427"></a>

## llvm::RecordVal::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1120 · prototype

```
const std::string & llvm::RecordVal::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935428"></a>

## llvm::RecordVal::getNameInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1121 · function

```
const Init * llvm::RecordVal::getNameInit() const
```

Возвращает результат NameAndPrefix.getPointer без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1121–1121

```
1121 Возвращает NameAndPrefix.getPointer()
```

<a id="sym-1935429"></a>

## llvm::RecordVal::getNameInitAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1122 · function

```
std::string llvm::RecordVal::getNameInitAsString() const
```

AST · строки 1122–1124

```
1123 Возвращает getNameInit()->getAsUnquotedString()
```

<a id="sym-1935430"></a>

## llvm::RecordVal::getPrefix

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1126 · function

```
bool llvm::RecordVal::getPrefix() const
```

Возвращает результат NameAndPrefix.getInt без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1126–1126

```
1126 Возвращает NameAndPrefix.getInt()
```

<a id="sym-1935431"></a>

## llvm::RecordVal::getType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1127 · function

```
RecTy * llvm::RecordVal::getType() const
```

AST · строки 1127–1127

```
1127 Возвращает Ty
```

<a id="sym-1935432"></a>

## llvm::RecordVal::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1128 · function

```
Init * llvm::RecordVal::getValue() const
```

AST · строки 1128–1128

```
1128 Возвращает Value
```

<a id="sym-1935433"></a>

## llvm::RecordVal::setValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1130 · function

```
bool llvm::RecordVal::setValue(Init * V)
```

AST · строки 1130–1137

```
1131 Если (V)
1132   Записывает в Value значение V->convertInitializerTo(Ty)
1133   Возвращает Value == nullptr
1135 Записывает в Value значение nullptr
1136 Возвращает false
```

<a id="sym-1935434"></a>

## llvm::RecordVal::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1139 · prototype

```
void llvm::RecordVal::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935435"></a>

## llvm::RecordVal::print

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1140 · prototype

```
void llvm::RecordVal::print(raw_ostream & OS,bool PrintSem=true) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935436"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1143 · function

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const RecordVal & RV)
```

Границы Ctags · строки 1143–1146

```
1144 Вызывает RV.print(OS << "  ")
1145 Возвращает OS
```

<a id="sym-1935437"></a>

## llvm::Record::init

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1180 · prototype

```
void llvm::Record::init()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 1189](symbols-1936.md#sym-1935439)

<a id="sym-1935438"></a>

## llvm::Record::checkName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1181 · prototype

```
void llvm::Record::checkName()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935439"></a>

## llvm::Record::Record

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1185 · function

```
llvm::Record::Record(Init * N,ArrayRef<SMLoc> locs,RecordKeeper & records,bool Anonymous=false)
```

AST · строки 1185–1190

```
1186 Инициализирует — : ID(LastID++), Name(N), Locs(locs.begin(), locs.end()), TrackedRecords(records), IsAnonymous(Anonymous), ResolveFirst(false)
1189 Вызывает init()
```

<a id="sym-1935440"></a>

## llvm::Record::Record

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1191 · function

```
llvm::Record::Record(const std::string & N,ArrayRef<SMLoc> locs,RecordKeeper & records,bool Anonymous=false)
```

AST · строки 1191–1193

```
1193 Инициализирует — : Record(StringInit::get(N), locs, records, Anonymous)
1193 Пустое тело функции.
```

<a id="sym-1935441"></a>

## llvm::Record::Record

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1199 · function

```
llvm::Record::Record(const Record & O)
```

AST · строки 1199–1204

```
1199 Инициализирует — : ID(LastID++), Name(O.Name), Locs(O.Locs), TemplateArgs(O.TemplateArgs), Values(O.Values), SuperClasses(O.SuperClasses), SuperClassRanges(O.SuperClassRanges), TrackedRecords(O.TrackedRecords), IsAnonymous(O.IsAnonymous), ResolveFirst(O.ResolveFirst)
1204 Пустое тело функции.
```

<a id="sym-1935442"></a>

## llvm::Record::getNewUID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1206 · function

```
unsigned llvm::Record::getNewUID()
```

AST · строки 1206–1206

```
1206 Возвращает LastID++
```

<a id="sym-1935443"></a>

## llvm::Record::getID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1208 · function

```
unsigned llvm::Record::getID() const
```

AST · строки 1208–1208

```
1208 Возвращает ID
```

<a id="sym-1935444"></a>

## llvm::Record::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1210 · prototype

```
const std::string & llvm::Record::getName() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935445"></a>

## llvm::Record::getNameInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1211 · function

```
Init * llvm::Record::getNameInit() const
```

AST · строки 1211–1213

```
1212 Возвращает Name
```

<a id="sym-1935446"></a>

## llvm::Record::getNameInitAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1214 · function

```
const std::string llvm::Record::getNameInitAsString() const
```

AST · строки 1214–1216

```
1215 Возвращает getNameInit()->getAsUnquotedString()
```

<a id="sym-1935447"></a>

## llvm::Record::setName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1218 · prototype

```
void llvm::Record::setName(Init * Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935448"></a>

## llvm::Record::setName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1219 · prototype

```
void llvm::Record::setName(const std::string & Name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935449"></a>

## llvm::Record::getLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1221 · function

```
ArrayRef<SMLoc> llvm::Record::getLoc() const
```

AST · строки 1221–1221

```
1221 Возвращает Locs
```

<a id="sym-1935450"></a>

## llvm::Record::getDefInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1224 · prototype

```
DefInit * llvm::Record::getDefInit()
```

Комментарий исходника

```
get the corresponding DefInit.
```

<a id="sym-1935451"></a>

## llvm::Record::getTemplateArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1226 · function

```
ArrayRef<Init * > llvm::Record::getTemplateArgs() const
```

AST · строки 1226–1228

```
1227 Возвращает TemplateArgs
```

<a id="sym-1935452"></a>

## llvm::Record::getValues

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1229 · function

```
ArrayRef<RecordVal> llvm::Record::getValues() const
```

AST · строки 1229–1229

```
1229 Возвращает Values
```

<a id="sym-1935453"></a>

## llvm::Record::getSuperClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1230 · function

```
ArrayRef<Record * > llvm::Record::getSuperClasses() const
```

AST · строки 1230–1230

```
1230 Возвращает SuperClasses
```

<a id="sym-1935454"></a>

## llvm::Record::getSuperClassRanges

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1231 · function

```
ArrayRef<SMRange> llvm::Record::getSuperClassRanges() const
```

AST · строки 1231–1231

```
1231 Возвращает SuperClassRanges
```

<a id="sym-1935455"></a>

## llvm::Record::isTemplateArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1233 · function

```
bool llvm::Record::isTemplateArg(Init * Name) const
```

AST · строки 1233–1237

```
1234 Перебор — for (Init *TA : TemplateArgs)
1235   Если (TA == Name)
1235     Возвращает true
1236 Возвращает false
```

<a id="sym-1935456"></a>

## llvm::Record::isTemplateArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1238 · function

```
bool llvm::Record::isTemplateArg(StringRef Name) const
```

AST · строки 1238–1240

```
1239 Возвращает isTemplateArg(StringInit::get(Name))
```

<a id="sym-1935457"></a>

## llvm::Record::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1242 · function

```
const RecordVal * llvm::Record::getValue(const Init * Name) const
```

AST · строки 1242–1246

```
1243 Перебор — for (const RecordVal &Val : Values)
1244   Если (Val.getNameInit() == Name)
1244     Возвращает &Val
1245 Возвращает nullptr
```

<a id="sym-1935458"></a>

## llvm::Record::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1247 · function

```
const RecordVal * llvm::Record::getValue(StringRef Name) const
```

AST · строки 1247–1249

```
1248 Возвращает getValue(StringInit::get(Name))
```

<a id="sym-1935459"></a>

## llvm::Record::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1250 · function

```
RecordVal * llvm::Record::getValue(const Init * Name)
```

AST · строки 1250–1254

```
1251 Перебор — for (RecordVal &Val : Values)
1252   Если (Val.getNameInit() == Name)
1252     Возвращает &Val
1253 Возвращает nullptr
```

<a id="sym-1935460"></a>

## llvm::Record::getValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1255 · function

```
RecordVal * llvm::Record::getValue(StringRef Name)
```

AST · строки 1255–1257

```
1256 Возвращает getValue(StringInit::get(Name))
```

<a id="sym-1935461"></a>

## llvm::Record::addTemplateArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1259 · function

```
void llvm::Record::addTemplateArg(Init * Name)
```

AST · строки 1259–1262

```
1260 Вызывает assert(!isTemplateArg(Name) && "Template arg already defined!")
1261 Вызывает TemplateArgs.push_back(Name)
```

<a id="sym-1935462"></a>

## llvm::Record::addTemplateArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1263 · function

```
void llvm::Record::addTemplateArg(StringRef Name)
```

AST · строки 1263–1265

```
1264 Вызывает addTemplateArg(StringInit::get(Name))
```

<a id="sym-1935463"></a>

## llvm::Record::addValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1267 · function

```
void llvm::Record::addValue(const RecordVal & RV)
```

AST · строки 1267–1277

```
1268 Вызывает assert(getValue(RV.getNameInit()) == nullptr && "Value already added!")
1269 Вызывает Values.push_back(RV)
1270 Если (Values.size() > 1)
1276   Вызывает std::swap(Values[Values.size() - 2], Values[Values.size() - 1])
```

<a id="sym-1935464"></a>

## llvm::Record::removeValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1279 · function

```
void llvm::Record::removeValue(Init * Name)
```

AST · строки 1279–1286

```
1280 Цикл — for (unsigned i = 0, e = Values.size(); i != e; ++i)
1281   Если (Values[i].getNameInit() == Name)
1282     Вызывает Values.erase(Values.begin()+i)
1283     Завершает вызов без значения
1285 Вызывает llvm_unreachable("Cannot remove an entry that does not exist!")
```

<a id="sym-1935465"></a>

## llvm::Record::removeValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1288 · function

```
void llvm::Record::removeValue(StringRef Name)
```

AST · строки 1288–1290

```
1289 Вызывает removeValue(StringInit::get(Name))
```

<a id="sym-1935466"></a>

## llvm::Record::isSubClassOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1292 · function

```
bool llvm::Record::isSubClassOf(const Record * R) const
```

AST · строки 1292–1297

```
1293 Перебор — for (const Record *SC : SuperClasses)
1294   Если (SC == R)
1295     Возвращает true
1296 Возвращает false
```

<a id="sym-1935467"></a>

## llvm::Record::isSubClassOf

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1299 · function

```
bool llvm::Record::isSubClassOf(StringRef Name) const
```

AST · строки 1299–1304

```
1300 Перебор — for (const Record *SC : SuperClasses)
1301   Если (SC->getNameInitAsString() == Name)
1302     Возвращает true
1303 Возвращает false
```

<a id="sym-1935468"></a>

## llvm::Record::addSuperClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1306 · function

```
void llvm::Record::addSuperClass(Record * R,SMRange Range)
```

AST · строки 1306–1310

```
1307 Вызывает assert(!isSubClassOf(R) && "Already subclassing record!")
1308 Вызывает SuperClasses.push_back(R)
1309 Вызывает SuperClassRanges.push_back(Range)
```

<a id="sym-1935469"></a>

## llvm::Record::resolveReferences

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1315 · function

```
void llvm::Record::resolveReferences()
```

Передаёт управление resolveReferencesTo с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1315–1315

```
1315 Вызывает resolveReferencesTo(nullptr)
```

<a id="sym-1935470"></a>

## llvm::Record::resolveReferencesTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1320 · prototype

```
void llvm::Record::resolveReferencesTo(const RecordVal * RV)
```

Комментарий исходника

```
resolveReferencesTo - If anything in this record refers to RV, replace the
reference to RV with the RHS of RV.  If RV is null, we resolve all
possible references.
```

<a id="sym-1935471"></a>

## llvm::Record::getRecords

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1322 · function

```
RecordKeeper & llvm::Record::getRecords() const
```

Границы Ctags · строки 1322–1324

```
1323 Возвращает TrackedRecords
```

<a id="sym-1935472"></a>

## llvm::Record::isAnonymous

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1326 · function

```
bool llvm::Record::isAnonymous() const
```

AST · строки 1326–1328

```
1327 Возвращает IsAnonymous
```

<a id="sym-1935473"></a>

## llvm::Record::isResolveFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1330 · function

```
bool llvm::Record::isResolveFirst() const
```

AST · строки 1330–1332

```
1331 Возвращает ResolveFirst
```

<a id="sym-1935474"></a>

## llvm::Record::setResolveFirst

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1334 · function

```
void llvm::Record::setResolveFirst(bool b)
```

Выполняет присваивание ResolveFirst из b. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1334–1336

```
1335 Записывает в ResolveFirst значение b
```

<a id="sym-1935475"></a>

## llvm::Record::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1338 · prototype

```
void llvm::Record::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935476"></a>

## llvm::Record::getValueInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1347 · prototype

```
Init * llvm::Record::getValueInit(StringRef FieldName) const
```

Комментарий исходника

```
getValueInit - Return the initializer for a value with the specified name,
or throw an exception if the field does not exist.
```

<a id="sym-1935477"></a>

## llvm::Record::isValueUnset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1350 · function

```
bool llvm::Record::isValueUnset(StringRef FieldName) const
```

AST · строки 1350–1352

```
1351 Возвращает isa<UnsetInit>(getValueInit(FieldName))
```

<a id="sym-1935478"></a>

## llvm::Record::getValueAsString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1358 · prototype

```
std::string llvm::Record::getValueAsString(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsString - This method looks up the specified field and returns
its value as a string, throwing an exception if the field does not exist
or if the value is not a string.
```

<a id="sym-1935479"></a>

## llvm::Record::getValueAsBitsInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1364 · prototype

```
BitsInit * llvm::Record::getValueAsBitsInit(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsBitsInit - This method looks up the specified field and returns
its value as a BitsInit, throwing an exception if the field does not exist
or if the value is not the right type.
```

<a id="sym-1935480"></a>

## llvm::Record::getValueAsListInit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1370 · prototype

```
ListInit * llvm::Record::getValueAsListInit(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsListInit - This method looks up the specified field and returns
its value as a ListInit, throwing an exception if the field does not exist
or if the value is not the right type.
```

<a id="sym-1935481"></a>

## llvm::Record::getValueAsListOfDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1376 · prototype

```
std::vector<Record * > llvm::Record::getValueAsListOfDefs(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsListOfDefs - This method looks up the specified field and
returns its value as a vector of records, throwing an exception if the
field does not exist or if the value is not the right type.
```

<a id="sym-1935482"></a>

## llvm::Record::getValueAsListOfInts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1382 · prototype

```
std::vector<int64_t> llvm::Record::getValueAsListOfInts(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsListOfInts - This method looks up the specified field and
returns its value as a vector of integers, throwing an exception if the
field does not exist or if the value is not the right type.
```

<a id="sym-1935483"></a>

## llvm::Record::getValueAsListOfStrings

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1388 · prototype

```
std::vector<std::string> llvm::Record::getValueAsListOfStrings(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsListOfStrings - This method looks up the specified field and
returns its value as a vector of strings, throwing an exception if the
field does not exist or if the value is not the right type.
```

<a id="sym-1935484"></a>

## llvm::Record::getValueAsDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1394 · prototype

```
Record * llvm::Record::getValueAsDef(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsDef - This method looks up the specified field and returns its
value as a Record, throwing an exception if the field does not exist or if
the value is not the right type.
```

<a id="sym-1935485"></a>

## llvm::Record::getValueAsBit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1400 · prototype

```
bool llvm::Record::getValueAsBit(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsBit - This method looks up the specified field and returns its
value as a bit, throwing an exception if the field does not exist or if
the value is not the right type.
```

<a id="sym-1935486"></a>

## llvm::Record::getValueAsBitOrUnset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1406 · prototype

```
bool llvm::Record::getValueAsBitOrUnset(StringRef FieldName,bool & Unset) const
```

Комментарий исходника

```
getValueAsBitOrUnset - This method looks up the specified field and
returns its value as a bit. If the field is unset, sets Unset to true and
returns false.
```

<a id="sym-1935487"></a>

## llvm::Record::getValueAsInt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1412 · prototype

```
int64_t llvm::Record::getValueAsInt(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsInt - This method looks up the specified field and returns its
value as an int64_t, throwing an exception if the field does not exist or
if the value is not the right type.
```

<a id="sym-1935488"></a>

## llvm::Record::getValueAsDag

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1418 · prototype

```
DagInit * llvm::Record::getValueAsDag(StringRef FieldName) const
```

Комментарий исходника

```
getValueAsDag - This method looks up the specified field and returns its
value as an Dag, throwing an exception if the field does not exist or if
the value is not the right type.
```

<a id="sym-1935489"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1421 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const Record & R)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935490"></a>

## llvm::MultiClass::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1428 · prototype

```
void llvm::MultiClass::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935491"></a>

## llvm::MultiClass::MultiClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1430 · function

```
llvm::MultiClass::MultiClass(const std::string & Name,SMLoc Loc,RecordKeeper & Records)
```

AST · строки 1430–1431

```
1430 Инициализирует — : Rec(Name, Loc, Records)
1431 Пустое тело функции.
```

<a id="sym-1935492"></a>

## llvm::RecordKeeper::getClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1439 · function

```
const RecordMap & llvm::RecordKeeper::getClasses() const
```

Границы Ctags · строки 1439–1439

```
1439 Возвращает Classes
```

<a id="sym-1935493"></a>

## llvm::RecordKeeper::getDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1440 · function

```
const RecordMap & llvm::RecordKeeper::getDefs() const
```

Границы Ctags · строки 1440–1440

```
1440 Возвращает Defs
```

<a id="sym-1935494"></a>

## llvm::RecordKeeper::getClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1442 · function

```
Record * llvm::RecordKeeper::getClass(const std::string & Name) const
```

AST · строки 1442–1445

```
1443 Объявляет — auto I = Classes.find(Name);
1444 Возвращает I == Classes.end() ? nullptr : I->second.get()
```

<a id="sym-1935495"></a>

## llvm::RecordKeeper::getDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1446 · function

```
Record * llvm::RecordKeeper::getDef(const std::string & Name) const
```

AST · строки 1446–1449

```
1447 Объявляет — auto I = Defs.find(Name);
1448 Возвращает I == Defs.end() ? nullptr : I->second.get()
```

<a id="sym-1935496"></a>

## llvm::RecordKeeper::addClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1450 · function

```
void llvm::RecordKeeper::addClass(std::unique_ptr<Record> R)
```

AST · строки 1450–1455

```
1451 Объявляет — bool Ins = Classes.insert(std::make_pair(R->getName(), std::move(R))).second;
1453 Операция — (void)Ins
1454 Вызывает assert(Ins && "Class already exists")
```

<a id="sym-1935497"></a>

## llvm::RecordKeeper::addDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1456 · function

```
void llvm::RecordKeeper::addDef(std::unique_ptr<Record> R)
```

AST · строки 1456–1461

```
1457 Объявляет — bool Ins = Defs.insert(std::make_pair(R->getName(), std::move(R))).second;
1459 Операция — (void)Ins
1460 Вызывает assert(Ins && "Record already exists")
```

<a id="sym-1935498"></a>

## llvm::RecordKeeper::getAllDerivedDefinitions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1470 · prototype

```
std::vector<Record * > llvm::RecordKeeper::getAllDerivedDefinitions(const std::string & ClassName) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935499"></a>

## llvm::RecordKeeper::dump

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1472 · prototype

```
void llvm::RecordKeeper::dump() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935500"></a>

## llvm::LessRecord::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1478 · function

```
bool llvm::LessRecord::operator ()(const Record * Rec1,const Record * Rec2) const
```

AST · строки 1478–1480

```
1479 Возвращает StringRef(Rec1->getName()).compare_numeric(Rec2->getName()) < 0
```

<a id="sym-1935501"></a>

## llvm::LessRecordByID::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1488 · function

```
bool llvm::LessRecordByID::operator ()(const Record * LHS,const Record * RHS) const
```

AST · строки 1488–1490

```
1489 Возвращает LHS->getID() < RHS->getID()
```

<a id="sym-1935502"></a>

## llvm::LessRecordFieldName::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1497 · function

```
bool llvm::LessRecordFieldName::operator ()(const Record * Rec1,const Record * Rec2) const
```

AST · строки 1497–1499

```
1498 Возвращает Rec1->getValueAsString("Name") < Rec2->getValueAsString("Name")
```

<a id="sym-1935503"></a>

## llvm::LessRecordRegister::ascii_isdigit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1503 · function

```
bool llvm::LessRecordRegister::ascii_isdigit(char x)
```

AST · строки 1503–1503

```
1503 Возвращает x >= '0' && x <= '9'
```

<a id="sym-1935504"></a>

## llvm::LessRecordRegister::RecordParts::RecordParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1508 · function

```
llvm::LessRecordRegister::RecordParts::RecordParts(StringRef Rec)
```

AST · строки 1508–1527

```
1509 Если (Rec.empty())
1510   Завершает вызов без значения
1512 Объявляет — size_t Len = 0;
1513 Объявляет — const char *Start = Rec.data();
1514 Объявляет — const char *Curr = Start;
1515 Объявляет — bool isDigitPart = ascii_isdigit(Curr[0]);
1516 Цикл — for (size_t I = 0, E = Rec.size(); I != E; ++I, ++Len)
1517   Объявляет — bool isDigit = ascii_isdigit(Curr[I]);
1518   Если (isDigit != isDigitPart)
1519     Вызывает Parts.push_back(std::make_pair(isDigitPart, StringRef(Start, Len)))
1520     Записывает в Len значение 0
1521     Записывает в Start значение &Curr[I]
1522     Записывает в isDigitPart значение ascii_isdigit(Curr[I])
1526 Вызывает Parts.push_back(std::make_pair(isDigitPart, StringRef(Start, Len)))
```

<a id="sym-1935505"></a>

## llvm::LessRecordRegister::RecordParts::size

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1529 · function

```
size_t llvm::LessRecordRegister::RecordParts::size()
```

Возвращает результат Parts.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1529–1529

```
1529 Возвращает Parts.size()
```

<a id="sym-1935506"></a>

## llvm::LessRecordRegister::RecordParts::getPart

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1531 · function

```
std::pair<bool,StringRef> llvm::LessRecordRegister::RecordParts::getPart(size_t i)
```

AST · строки 1531–1534

```
1532 Вызывает assert (i < Parts.size() && "Invalid idx!")
1533 Возвращает Parts[i]
```

<a id="sym-1935507"></a>

## llvm::LessRecordRegister::operator ()

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1537 · function

```
bool llvm::LessRecordRegister::operator ()(const Record * Rec1,const Record * Rec2) const
```

AST · строки 1537–1578

```
1538 Объявляет — RecordParts LHSParts(StringRef(Rec1->getName()));
1539 Объявляет — RecordParts RHSParts(StringRef(Rec2->getName()));
1541 Объявляет — size_t LHSNumParts = LHSParts.size();
1542 Объявляет — size_t RHSNumParts = RHSParts.size();
1543 Вызывает assert (LHSNumParts && RHSNumParts && "Expected at least one part!")
1545 Если (LHSNumParts != RHSNumParts)
1546   Возвращает LHSNumParts < RHSNumParts
1549 Цикл — for (size_t I = 0, E = LHSNumParts; I < E; I+=2)
1550   Объявляет — std::pair<bool, StringRef> LHSPart = LHSParts.getPart(I);
1551   Объявляет — std::pair<bool, StringRef> RHSPart = RHSParts.getPart(I);
1553   Вызывает assert (LHSPart.first == false && RHSPart.first == false && "Expected both parts to be alpha.")
1555   Если (int Res = LHSPart.second.compare(RHSPart.second))
1556     Возвращает Res < 0
1558 Цикл — for (size_t I = 1, E = LHSNumParts; I < E; I+=2)
1559   Объявляет — std::pair<bool, StringRef> LHSPart = LHSParts.getPart(I);
1560   Объявляет — std::pair<bool, StringRef> RHSPart = RHSParts.getPart(I);
1562   Вызывает assert (LHSPart.first == true && RHSPart.first == true && "Expected both parts to be numeric.")
1564   Если (LHSPart.second.size() != RHSPart.second.size())
1565     Возвращает LHSPart.second.size() < RHSPart.second.size()
1567   Объявляет — unsigned LHSVal, RHSVal;
1569   Объявляет — bool LHSFailed = LHSPart.second.getAsInteger(10, LHSVal);
1569   Операция — (void)LHSFailed
1570   Вызывает assert(!LHSFailed && "Unable to convert LHS to integer.")
1571   Объявляет — bool RHSFailed = RHSPart.second.getAsInteger(10, RHSVal);
1571   Операция — (void)RHSFailed
1572   Вызывает assert(!RHSFailed && "Unable to convert RHS to integer.")
1574   Если (LHSVal != RHSVal)
1575     Возвращает LHSVal < RHSVal
1577 Возвращает LHSNumParts < RHSNumParts
```

<a id="sym-1935508"></a>

## llvm::operator <<

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1581 · prototype

```
raw_ostream & llvm::operator <<(raw_ostream & OS,const RecordKeeper & RK)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935509"></a>

## llvm::QualifyName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1585 · prototype

```
Init * llvm::QualifyName(Record & CurRec,MultiClass * CurMultiClass,Init * Name,const std::string & Scoper)
```

Комментарий исходника

```
QualifyName - Return an Init with a qualifier prefix referring
to CurRec's name.
```

<a id="sym-1935510"></a>

## llvm::QualifyName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/Record.h, строка 1590 · prototype

```
Init * llvm::QualifyName(Record & CurRec,MultiClass * CurMultiClass,const std::string & Name,const std::string & Scoper)
```

Комментарий исходника

```
QualifyName - Return an Init with a qualifier prefix referring
to CurRec's name.
```

<a id="sym-1935511"></a>

## llvm::SetTheory::Operator::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 70 · prototype

```
void llvm::SetTheory::Operator::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935512"></a>

## llvm::SetTheory::Operator::~Operator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 72 · function

```
llvm::SetTheory::Operator::~Operator()
```

AST · строки 72–72

```
72 Пустое тело функции.
```

<a id="sym-1935513"></a>

## llvm::SetTheory::Operator::apply

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 76 · prototype

```
void llvm::SetTheory::Operator::apply(SetTheory &,DagInit * Expr,RecSet & Elts,ArrayRef<SMLoc> Loc)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935514"></a>

## llvm::SetTheory::Expander::anchor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 84 · prototype

```
void llvm::SetTheory::Expander::anchor()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935515"></a>

## llvm::SetTheory::Expander::~Expander

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 86 · function

```
llvm::SetTheory::Expander::~Expander()
```

AST · строки 86–86

```
86 Пустое тело функции.
```

<a id="sym-1935516"></a>

## llvm::SetTheory::Expander::expand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 88 · prototype

```
void llvm::SetTheory::Expander::expand(SetTheory &,Record *,RecSet & Elts)
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935517"></a>

## llvm::SetTheory::SetTheory

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 105 · prototype

```
llvm::SetTheory::SetTheory()
```

Комментарий исходника

```
Create a SetTheory instance with only the standard operators.
```

<a id="sym-1935518"></a>

## llvm::SetTheory::addExpander

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 108 · prototype

```
void llvm::SetTheory::addExpander(StringRef ClassName,std::unique_ptr<Expander>)
```

Комментарий исходника

```
addExpander - Add an expander for Records with the named super class.
```

<a id="sym-1935519"></a>

## llvm::SetTheory::addFieldExpander

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 118 · prototype

```
void llvm::SetTheory::addFieldExpander(StringRef ClassName,StringRef FieldName)
```

Комментарий исходника

```
addFieldExpander - Add an expander for ClassName that simply evaluates
FieldName in the Record to get the set elements.  That is all that is
needed for a class like:

class Set<dag d> {
dag Elts = d;
}
```

<a id="sym-1935520"></a>

## llvm::SetTheory::addOperator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 121 · prototype

```
void llvm::SetTheory::addOperator(StringRef Name,std::unique_ptr<Operator>)
```

Комментарий исходника

```
addOperator - Add a DAG operator.
```

<a id="sym-1935521"></a>

## llvm::SetTheory::evaluate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 124 · prototype

```
void llvm::SetTheory::evaluate(Init * Expr,RecSet & Elts,ArrayRef<SMLoc> Loc)
```

Комментарий исходника

```
evaluate - Evaluate Expr and append the resulting set to Elts.
```

<a id="sym-1935522"></a>

## llvm::SetTheory::evaluate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 128 · function

```
void llvm::SetTheory::evaluate(Iter begin,Iter end,RecSet & Elts,ArrayRef<SMLoc> Loc)
```

AST · строки 128–131

```
129 Цикл с условием — while (begin != end)
130   Вызывает evaluate(*begin++, Elts, Loc)
```

<a id="sym-1935523"></a>

## llvm::SetTheory::expand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/SetTheory.h, строка 136 · prototype

```
const RecVec * llvm::SetTheory::expand(Record * Set)
```

Комментарий исходника

```
expand - Expand a record into a set of elements if possible.  Return a
pointer to the expanded elements, or NULL if Set cannot be expanded
further.
```

<a id="sym-1935524"></a>

## llvm::StringMatcher::StringMatcher

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/StringMatcher.h, строка 41 · function

```
llvm::StringMatcher::StringMatcher(StringRef strVariableName,const std::vector<StringPair> & matches,raw_ostream & os)
```

AST · строки 41–43

```
43 Инициализирует — : StrVariableName(strVariableName), Matches(matches), OS(os)
43 Пустое тело функции.
```

<a id="sym-1935525"></a>

## llvm::StringMatcher::Emit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/StringMatcher.h, строка 45 · prototype

```
void llvm::StringMatcher::Emit(unsigned Indent=0) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935526"></a>

## llvm::StringMatcher::EmitStringMatcherForChar

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/StringMatcher.h, строка 48 · prototype

```
bool llvm::StringMatcher::EmitStringMatcherForChar(const std::vector<const StringPair * > & Matches,unsigned CharNo,unsigned IndentCount) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935527"></a>

## llvm::StringToOffsetTable::GetOrAddStringOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/StringToOffsetTable.h, строка 30 · function

```
unsigned llvm::StringToOffsetTable::GetOrAddStringOffset(StringRef Str,bool appendZero=true)
```

AST · строки 30–41

```
31 Объявляет — auto IterBool = StringOffset.insert(std::make_pair(Str, AggregateString.size()));
33 Если (IterBool.second)
35   Вызывает AggregateString.append(Str.begin(), Str.end())
36   Если (appendZero)
37     Обновляет AggregateString операцией += с '\0'
40 Возвращает IterBool.first->second
```

<a id="sym-1935528"></a>

## llvm::StringToOffsetTable::EmitString

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/StringToOffsetTable.h, строка 43 · function

```
void llvm::StringToOffsetTable::EmitString(raw_ostream & O)
```

AST · строки 43–78

```
45 Объявляет — SmallString<256> Str;
46 Вызывает raw_svector_ostream(Str).write_escaped(AggregateString)
47 Записывает в AggregateString значение Str.str()
49 Операция — O << "    \""
50 Объявляет — unsigned CharsPrinted = 0;
51 Цикл — for (unsigned i = 0, e = AggregateString.size(); i != e; ++i)
52   Если (CharsPrinted > 70)
53     Операция — O << "\"\n    \""
54     Записывает в CharsPrinted значение 0
56   Операция — O << AggregateString[i]
57   Операция — ++CharsPrinted
60   Если (AggregateString[i] != '\\')
61     Переходит к следующей итерации — continue;
63   Вызывает assert(i+1 < AggregateString.size() && "Incomplete escape sequence!")
64   Если (isdigit(AggregateString[i+1]))
65     Вызывает assert(isdigit(AggregateString[i+2]) && isdigit(AggregateString[i+3]) && "Expected 3 digit octal escape!")
68     Операция — O << AggregateString[++i]
69     Операция — O << AggregateString[++i]
70     Операция — O << AggregateString[++i]
71     Обновляет CharsPrinted операцией += с 3
72   Иначе
73     Операция — O << AggregateString[++i]
74     Операция — ++CharsPrinted
77 Операция — O << "\""
```

<a id="sym-1935529"></a>

## llvm::emitSourceFileHeader

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/TableGen/TableGenBackend.h, строка 24 · prototype

```
void llvm::emitSourceFileHeader(StringRef Desc,raw_ostream & OS)
```

Комментарий исходника

```
emitSourceFileHeader - Output an LLVM style file header to the specified
raw_ostream.
```

<a id="sym-1935530"></a>

## llvm::CostTableLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/CostTable.h, строка 30 · function

```
int llvm::CostTableLookup(const CostTblEntry<TypeTy> * Tbl,unsigned len,int ISD,CompareTy Ty)
```

AST · строки 30–38

```
32 Цикл — for (unsigned int i = 0; i < len; ++i)
33   Если (ISD == Tbl[i].ISD && Ty == Tbl[i].Type)
34     Возвращает i
37 Возвращает -1
```

<a id="sym-1935531"></a>

## llvm::CostTableLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/CostTable.h, строка 42 · function

```
int llvm::CostTableLookup(const CostTblEntry<TypeTy> (& Tbl)[N],int ISD,CompareTy Ty)
```

Возвращает результат CostTableLookup с аргументами Tbl, N, ISD, Ty. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 42–45

```
44 Возвращает CostTableLookup(Tbl, N, ISD, Ty)
```

<a id="sym-1935532"></a>

## llvm::ConvertCostTableLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/CostTable.h, строка 59 · function

```
int llvm::ConvertCostTableLookup(const TypeConversionCostTblEntry<TypeTy> * Tbl,unsigned len,int ISD,CompareTy Dst,CompareTy Src)
```

AST · строки 59–68

```
62 Цикл — for (unsigned int i = 0; i < len; ++i)
63   Если (ISD == Tbl[i].ISD && Src == Tbl[i].Src && Dst == Tbl[i].Dst)
64     Возвращает i
67 Возвращает -1
```

<a id="sym-1935533"></a>

## llvm::ConvertCostTableLookup

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/CostTable.h, строка 73 · function

```
int llvm::ConvertCostTableLookup(const TypeConversionCostTblEntry<TypeTy> (& Tbl)[N],int ISD,CompareTy Dst,CompareTy Src)
```

Возвращает результат ConvertCostTableLookup с аргументами Tbl, N, ISD, Dst, Src. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–76

```
75 Возвращает ConvertCostTableLookup(Tbl, N, ISD, Dst, Src)
```

<a id="sym-1935534"></a>

## llvm::ISD::ArgFlagsTy::ArgFlagsTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 62 · function

```
llvm::ISD::ArgFlagsTy::ArgFlagsTy()
```

AST · строки 62–62

```
62 Инициализирует — : Flags(0)
62 Пустое тело функции.
```

<a id="sym-1935535"></a>

## llvm::ISD::ArgFlagsTy::isZExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 64 · function

```
bool llvm::ISD::ArgFlagsTy::isZExt() const
```

AST · строки 64–64

```
64 Возвращает Flags & ZExt
```

<a id="sym-1935536"></a>

## llvm::ISD::ArgFlagsTy::setZExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 65 · function

```
void llvm::ISD::ArgFlagsTy::setZExt()
```

AST · строки 65–65

```
65 Обновляет Flags операцией |= с One << ZExtOffs
```

<a id="sym-1935537"></a>

## llvm::ISD::ArgFlagsTy::isSExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 67 · function

```
bool llvm::ISD::ArgFlagsTy::isSExt() const
```

AST · строки 67–67

```
67 Возвращает Flags & SExt
```

<a id="sym-1935538"></a>

## llvm::ISD::ArgFlagsTy::setSExt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 68 · function

```
void llvm::ISD::ArgFlagsTy::setSExt()
```

AST · строки 68–68

```
68 Обновляет Flags операцией |= с One << SExtOffs
```

<a id="sym-1935539"></a>

## llvm::ISD::ArgFlagsTy::isInReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 70 · function

```
bool llvm::ISD::ArgFlagsTy::isInReg() const
```

AST · строки 70–70

```
70 Возвращает Flags & InReg
```

<a id="sym-1935540"></a>

## llvm::ISD::ArgFlagsTy::setInReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 71 · function

```
void llvm::ISD::ArgFlagsTy::setInReg()
```

AST · строки 71–71

```
71 Обновляет Flags операцией |= с One << InRegOffs
```

<a id="sym-1935541"></a>

## llvm::ISD::ArgFlagsTy::isSRet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 73 · function

```
bool llvm::ISD::ArgFlagsTy::isSRet() const
```

AST · строки 73–73

```
73 Возвращает Flags & SRet
```

<a id="sym-1935542"></a>

## llvm::ISD::ArgFlagsTy::setSRet

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 74 · function

```
void llvm::ISD::ArgFlagsTy::setSRet()
```

AST · строки 74–74

```
74 Обновляет Flags операцией |= с One << SRetOffs
```

<a id="sym-1935543"></a>

## llvm::ISD::ArgFlagsTy::isByVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 76 · function

```
bool llvm::ISD::ArgFlagsTy::isByVal() const
```

AST · строки 76–76

```
76 Возвращает Flags & ByVal
```

<a id="sym-1935544"></a>

## llvm::ISD::ArgFlagsTy::setByVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 77 · function

```
void llvm::ISD::ArgFlagsTy::setByVal()
```

AST · строки 77–77

```
77 Обновляет Flags операцией |= с One << ByValOffs
```

<a id="sym-1935545"></a>

## llvm::ISD::ArgFlagsTy::isInAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 79 · function

```
bool llvm::ISD::ArgFlagsTy::isInAlloca() const
```

AST · строки 79–79

```
79 Возвращает Flags & InAlloca
```

<a id="sym-1935546"></a>

## llvm::ISD::ArgFlagsTy::setInAlloca

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 80 · function

```
void llvm::ISD::ArgFlagsTy::setInAlloca()
```

AST · строки 80–80

```
80 Обновляет Flags операцией |= с One << InAllocaOffs
```

<a id="sym-1935547"></a>

## llvm::ISD::ArgFlagsTy::isNest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 82 · function

```
bool llvm::ISD::ArgFlagsTy::isNest() const
```

AST · строки 82–82

```
82 Возвращает Flags & Nest
```

<a id="sym-1935548"></a>

## llvm::ISD::ArgFlagsTy::setNest

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 83 · function

```
void llvm::ISD::ArgFlagsTy::setNest()
```

AST · строки 83–83

```
83 Обновляет Flags операцией |= с One << NestOffs
```

<a id="sym-1935549"></a>

## llvm::ISD::ArgFlagsTy::isReturned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 85 · function

```
bool llvm::ISD::ArgFlagsTy::isReturned() const
```

AST · строки 85–85

```
85 Возвращает Flags & Returned
```

<a id="sym-1935550"></a>

## llvm::ISD::ArgFlagsTy::setReturned

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 86 · function

```
void llvm::ISD::ArgFlagsTy::setReturned()
```

AST · строки 86–86

```
86 Обновляет Flags операцией |= с One << ReturnedOffs
```

<a id="sym-1935551"></a>

## llvm::ISD::ArgFlagsTy::isInConsecutiveRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 88 · function

```
bool llvm::ISD::ArgFlagsTy::isInConsecutiveRegs() const
```

AST · строки 88–88

```
88 Возвращает Flags & InConsecutiveRegs
```

<a id="sym-1935552"></a>

## llvm::ISD::ArgFlagsTy::setInConsecutiveRegs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 89 · function

```
void llvm::ISD::ArgFlagsTy::setInConsecutiveRegs()
```

AST · строки 89–89

```
89 Обновляет Flags операцией |= с One << InConsecutiveRegsOffs
```

<a id="sym-1935553"></a>

## llvm::ISD::ArgFlagsTy::isInConsecutiveRegsLast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 91 · function

```
bool llvm::ISD::ArgFlagsTy::isInConsecutiveRegsLast() const
```

AST · строки 91–91

```
91 Возвращает Flags & InConsecutiveRegsLast
```

<a id="sym-1935554"></a>

## llvm::ISD::ArgFlagsTy::setInConsecutiveRegsLast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 92 · function

```
void llvm::ISD::ArgFlagsTy::setInConsecutiveRegsLast()
```

AST · строки 92–92

```
92 Обновляет Flags операцией |= с One << InConsecutiveRegsLastOffs
```

<a id="sym-1935555"></a>

## llvm::ISD::ArgFlagsTy::getByValAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 94 · function

```
unsigned llvm::ISD::ArgFlagsTy::getByValAlign() const
```

AST · строки 94–97

```
95 Возвращает (unsigned) ((One << ((Flags & ByValAlign) >> ByValAlignOffs)) / 2)
```

<a id="sym-1935556"></a>

## llvm::ISD::ArgFlagsTy::setByValAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 98 · function

```
void llvm::ISD::ArgFlagsTy::setByValAlign(unsigned A)
```

AST · строки 98–101

```
99 Записывает в Flags значение (Flags & ~ByValAlign) | (uint64_t(Log2_32(A) + 1) << ByValAlignOffs)
```

<a id="sym-1935557"></a>

## llvm::ISD::ArgFlagsTy::isSplit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 103 · function

```
bool llvm::ISD::ArgFlagsTy::isSplit() const
```

AST · строки 103–103

```
103 Возвращает Flags & Split
```

<a id="sym-1935558"></a>

## llvm::ISD::ArgFlagsTy::setSplit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 104 · function

```
void llvm::ISD::ArgFlagsTy::setSplit()
```

AST · строки 104–104

```
104 Обновляет Flags операцией |= с One << SplitOffs
```

<a id="sym-1935559"></a>

## llvm::ISD::ArgFlagsTy::getOrigAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 106 · function

```
unsigned llvm::ISD::ArgFlagsTy::getOrigAlign() const
```

AST · строки 106–109

```
107 Возвращает (unsigned) ((One << ((Flags & OrigAlign) >> OrigAlignOffs)) / 2)
```

<a id="sym-1935560"></a>

## llvm::ISD::ArgFlagsTy::setOrigAlign

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 110 · function

```
void llvm::ISD::ArgFlagsTy::setOrigAlign(unsigned A)
```

AST · строки 110–113

```
111 Записывает в Flags значение (Flags & ~OrigAlign) | (uint64_t(Log2_32(A) + 1) << OrigAlignOffs)
```

<a id="sym-1935561"></a>

## llvm::ISD::ArgFlagsTy::getByValSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 115 · function

```
unsigned llvm::ISD::ArgFlagsTy::getByValSize() const
```

AST · строки 115–117

```
116 Возвращает (unsigned)((Flags & ByValSize) >> ByValSizeOffs)
```

<a id="sym-1935562"></a>

## llvm::ISD::ArgFlagsTy::setByValSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 118 · function

```
void llvm::ISD::ArgFlagsTy::setByValSize(unsigned S)
```

AST · строки 118–120

```
119 Записывает в Flags значение (Flags & ~ByValSize) | (uint64_t(S) << ByValSizeOffs)
```

<a id="sym-1935563"></a>

## llvm::ISD::ArgFlagsTy::getRawBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 123 · function

```
uint64_t llvm::ISD::ArgFlagsTy::getRawBits() const
```

AST · строки 123–123

```
123 Возвращает Flags
```

<a id="sym-1935564"></a>

## llvm::ISD::InputArg::InputArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 146 · function

```
llvm::ISD::InputArg::InputArg()
```

AST · строки 146–146

```
146 Инициализирует — : VT(MVT::Other), Used(false)
146 Пустое тело функции.
```

<a id="sym-1935565"></a>

## llvm::ISD::InputArg::InputArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 147 · function

```
llvm::ISD::InputArg::InputArg(ArgFlagsTy flags,EVT vt,EVT argvt,bool used,unsigned origIdx,unsigned partOffs)
```

AST · строки 147–152

```
149 Инициализирует — : Flags(flags), Used(used), OrigArgIndex(origIdx), PartOffset(partOffs)
150 Записывает в VT значение vt.getSimpleVT()
151 Записывает в ArgVT значение argvt
```

<a id="sym-1935566"></a>

## llvm::ISD::InputArg::isOrigArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 154 · function

```
bool llvm::ISD::InputArg::isOrigArg() const
```

Результат определяет оператор != для левого операнда OrigArgIndex и правого операнда NoArgIndex.

AST · строки 154–156

```
155 Возвращает OrigArgIndex != NoArgIndex
```

<a id="sym-1935567"></a>

## llvm::ISD::InputArg::getOrigArgIndex

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 158 · function

```
unsigned llvm::ISD::InputArg::getOrigArgIndex() const
```

AST · строки 158–161

```
159 Вызывает assert(OrigArgIndex != NoArgIndex && "Implicit machine-level argument")
160 Возвращает OrigArgIndex
```

<a id="sym-1935568"></a>

## llvm::ISD::OutputArg::OutputArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 184 · function

```
llvm::ISD::OutputArg::OutputArg()
```

AST · строки 184–184

```
184 Инициализирует — : IsFixed(false)
184 Пустое тело функции.
```

<a id="sym-1935569"></a>

## llvm::ISD::OutputArg::OutputArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetCallingConv.h, строка 185 · function

```
llvm::ISD::OutputArg::OutputArg(ArgFlagsTy flags,EVT vt,EVT argvt,bool isfixed,unsigned origIdx,unsigned partOffs)
```

AST · строки 185–191

```
187 Инициализирует — : Flags(flags), IsFixed(isfixed), OrigArgIndex(origIdx), PartOffset(partOffs)
189 Записывает в VT значение vt.getSimpleVT()
190 Записывает в ArgVT значение argvt
```

<a id="sym-1935570"></a>

## llvm::TargetFrameLowering::TargetFrameLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 53 · function

```
llvm::TargetFrameLowering::TargetFrameLowering(StackDirection D,unsigned StackAl,int LAO,unsigned TransAl=1,bool StackReal=true)
```

AST · строки 53–56

```
55 Инициализирует — : StackDir(D), StackAlignment(StackAl), TransientStackAlignment(TransAl), LocalAreaOffset(LAO), StackRealignable(StackReal)
56 Пустое тело функции.
```

<a id="sym-1935571"></a>

## llvm::TargetFrameLowering::~TargetFrameLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 58 · prototype

```
llvm::TargetFrameLowering::~TargetFrameLowering()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935572"></a>

## llvm::TargetFrameLowering::getStackGrowthDirection

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 65 · function

```
StackDirection llvm::TargetFrameLowering::getStackGrowthDirection() const
```

AST · строки 65–65

```
65 Возвращает StackDir
```

<a id="sym-1935573"></a>

## llvm::TargetFrameLowering::getStackAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 71 · function

```
unsigned llvm::TargetFrameLowering::getStackAlignment() const
```

AST · строки 71–71

```
71 Возвращает StackAlignment
```

<a id="sym-1935574"></a>

## llvm::TargetFrameLowering::getTransientStackAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 77 · function

```
unsigned llvm::TargetFrameLowering::getTransientStackAlignment() const
```

AST · строки 77–79

```
78 Возвращает TransientStackAlignment
```

<a id="sym-1935575"></a>

## llvm::TargetFrameLowering::isStackRealignable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 83 · function

```
bool llvm::TargetFrameLowering::isStackRealignable() const
```

AST · строки 83–85

```
84 Возвращает StackRealignable
```

<a id="sym-1935576"></a>

## llvm::TargetFrameLowering::getOffsetOfLocalArea

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 90 · function

```
int llvm::TargetFrameLowering::getOffsetOfLocalArea() const
```

AST · строки 90–90

```
90 Возвращает LocalAreaOffset
```

<a id="sym-1935577"></a>

## llvm::TargetFrameLowering::isFPCloseToIncomingSP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 95 · function

```
bool llvm::TargetFrameLowering::isFPCloseToIncomingSP() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 95–95

```
95 Возвращает true
```

<a id="sym-1935578"></a>

## llvm::TargetFrameLowering::assignCalleeSavedSpillSlots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 104 · function

```
bool llvm::TargetFrameLowering::assignCalleeSavedSpillSlots(MachineFunction & MF,const TargetRegisterInfo * TRI,std::vector<CalleeSavedInfo> & CSI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 104–108

```
107 Возвращает false
```

<a id="sym-1935579"></a>

## llvm::TargetFrameLowering::getCalleeSavedSpillSlots

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 120 · function

```
const SpillSlot * llvm::TargetFrameLowering::getCalleeSavedSpillSlots(unsigned & NumEntries) const
```

AST · строки 120–123

```
121 Записывает в NumEntries значение 0
122 Возвращает nullptr
```

<a id="sym-1935580"></a>

## llvm::TargetFrameLowering::targetHandlesStackFrameRounding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 128 · function

```
bool llvm::TargetFrameLowering::targetHandlesStackFrameRounding() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 128–130

```
129 Возвращает false
```

<a id="sym-1935581"></a>

## llvm::TargetFrameLowering::emitPrologue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 134 · prototype

```
void llvm::TargetFrameLowering::emitPrologue(MachineFunction & MF,MachineBasicBlock & MBB) const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935582"></a>

## llvm::TargetFrameLowering::emitEpilogue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 136 · prototype

```
void llvm::TargetFrameLowering::emitEpilogue(MachineFunction & MF,MachineBasicBlock & MBB) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935583"></a>

## llvm::TargetFrameLowering::adjustForSegmentedStacks

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 141 · function

```
void llvm::TargetFrameLowering::adjustForSegmentedStacks(MachineFunction & MF,MachineBasicBlock & PrologueMBB) const
```

AST · строки 141–142

```
142 Пустое тело функции.
```

<a id="sym-1935584"></a>

## llvm::TargetFrameLowering::adjustForHiPEPrologue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 146 · function

```
void llvm::TargetFrameLowering::adjustForHiPEPrologue(MachineFunction & MF,MachineBasicBlock & PrologueMBB) const
```

AST · строки 146–147

```
147 Пустое тело функции.
```

<a id="sym-1935585"></a>

## llvm::TargetFrameLowering::adjustForFrameAllocatePrologue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 152 · function

```
void llvm::TargetFrameLowering::adjustForFrameAllocatePrologue(MachineFunction & MF,MachineBasicBlock & PrologueMBB) const
```

AST · строки 152–153

```
153 Пустое тело функции.
```

<a id="sym-1935586"></a>

## llvm::TargetFrameLowering::spillCalleeSavedRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 159 · function

```
bool llvm::TargetFrameLowering::spillCalleeSavedRegisters(MachineBasicBlock & MBB,MachineBasicBlock::iterator MI,const std::vector<CalleeSavedInfo> & CSI,const TargetRegisterInfo * TRI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 159–164

```
163 Возвращает false
```

<a id="sym-1935587"></a>

## llvm::TargetFrameLowering::restoreCalleeSavedRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 170 · function

```
bool llvm::TargetFrameLowering::restoreCalleeSavedRegisters(MachineBasicBlock & MBB,MachineBasicBlock::iterator MI,const std::vector<CalleeSavedInfo> & CSI,const TargetRegisterInfo * TRI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–175

```
174 Возвращает false
```

<a id="sym-1935588"></a>

## llvm::TargetFrameLowering::noFramePointerElim

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 178 · prototype

```
bool llvm::TargetFrameLowering::noFramePointerElim(const MachineFunction & MF) const
```

Комментарий исходника

```
Return true if the target needs to disable frame pointer elimination.
```

<a id="sym-1935589"></a>

## llvm::TargetFrameLowering::hasFP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 183 · prototype

```
bool llvm::TargetFrameLowering::hasFP(const MachineFunction & MF) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935590"></a>

## llvm::TargetFrameLowering::hasReservedCallFrame

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 190 · function

```
bool llvm::TargetFrameLowering::hasReservedCallFrame(const MachineFunction & MF) const
```

AST · строки 190–192

```
191 Возвращает !hasFP(MF)
```

<a id="sym-1935591"></a>

## llvm::TargetFrameLowering::canSimplifyCallFramePseudos

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 201 · function

```
bool llvm::TargetFrameLowering::canSimplifyCallFramePseudos(const MachineFunction & MF) const
```

AST · строки 201–203

```
202 Возвращает hasReservedCallFrame(MF) || hasFP(MF)
```

<a id="sym-1935592"></a>

## llvm::TargetFrameLowering::needsFrameIndexResolution

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 208 · prototype

```
bool llvm::TargetFrameLowering::needsFrameIndexResolution(const MachineFunction & MF) const
```

Комментарий исходника

```
needsFrameIndexResolution - Do we need to perform FI resolution for
this function. Normally, this is required only when the function
has any stack objects. However, targets may want to override this.
```

<a id="sym-1935593"></a>

## llvm::TargetFrameLowering::getFrameIndexOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 212 · prototype

```
int llvm::TargetFrameLowering::getFrameIndexOffset(const MachineFunction & MF,int FI) const
```

Комментарий исходника

```
getFrameIndexOffset - Returns the displacement from the frame register to
the stack frame of the specified index.
```

<a id="sym-1935594"></a>

## llvm::TargetFrameLowering::getFrameIndexReference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 217 · prototype

```
int llvm::TargetFrameLowering::getFrameIndexReference(const MachineFunction & MF,int FI,unsigned & FrameReg) const
```

Комментарий исходника

```
getFrameIndexReference - This method should return the base register
and offset used to reference a frame index location. The offset is
returned directly, and the base register is returned via FrameReg.
```

<a id="sym-1935595"></a>

## llvm::TargetFrameLowering::getFrameIndexReferenceFromSP

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 223 · function

```
int llvm::TargetFrameLowering::getFrameIndexReferenceFromSP(const MachineFunction & MF,int FI,unsigned & FrameReg) const
```

AST · строки 223–228

```
226 Вызывает llvm_unreachable("unimplemented for non-x86")
227 Возвращает 0
```

<a id="sym-1935596"></a>

## llvm::TargetFrameLowering::determineCalleeSaves

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 237 · prototype

```
void llvm::TargetFrameLowering::determineCalleeSaves(MachineFunction & MF,BitVector & SavedRegs,RegScavenger * RS=nullptr) const
```

Комментарий исходника

```
This method determines which of the registers reported by
TargetRegisterInfo::getCalleeSavedRegs() should actually get saved.
The default implementation checks populates the \p SavedRegs bitset with
all registers which are modified in the function, targets may override
this function to save additional registers.
This method also sets up the register scavenger ensuring there is a free
register or a frameindex available.
```

<a id="sym-1935597"></a>

## llvm::TargetFrameLowering::processFunctionBeforeFrameFinalized

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 245 · function

```
void llvm::TargetFrameLowering::processFunctionBeforeFrameFinalized(MachineFunction & MF,RegScavenger * RS=nullptr) const
```

AST · строки 245–247

```
246 Пустое тело функции.
```

<a id="sym-1935598"></a>

## llvm::TargetFrameLowering::eliminateCallFramePseudoInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 257 · function

```
void llvm::TargetFrameLowering::eliminateCallFramePseudoInstr(MachineFunction & MF,MachineBasicBlock & MBB,MachineBasicBlock::iterator MI) const
```

Передаёт управление llvm_unreachable с аргументами "Call Frame Pseudo Instructions do not exist on this " "target!". Сам вызов записан как отдельная инструкция.

AST · строки 257–262

```
260 Вызывает llvm_unreachable("Call Frame Pseudo Instructions do not exist on this " "target!")
```

<a id="sym-1935599"></a>

## llvm::TargetFrameLowering::canUseAsPrologue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 272 · function

```
bool llvm::TargetFrameLowering::canUseAsPrologue(const MachineBasicBlock & MBB) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 272–274

```
273 Возвращает true
```

<a id="sym-1935600"></a>

## llvm::TargetFrameLowering::canUseAsEpilogue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetFrameLowering.h, строка 284 · function

```
bool llvm::TargetFrameLowering::canUseAsEpilogue(const MachineBasicBlock & MBB) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 284–286

```
285 Возвращает true
```

<a id="sym-1935601"></a>

## llvm::TargetInstrInfo::TargetInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 54 · prototype

```
llvm::TargetInstrInfo::TargetInstrInfo(const TargetInstrInfo &)
```

Явное объявление · строки 54–54

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935602"></a>

## llvm::TargetInstrInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 55 · prototype

```
void llvm::TargetInstrInfo::operator =(const TargetInstrInfo &)
```

Явное объявление · строки 55–55

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935603"></a>

## llvm::TargetInstrInfo::TargetInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 57 · function

```
llvm::TargetInstrInfo::TargetInstrInfo(unsigned CFSetupOpcode=~0u,unsigned CFDestroyOpcode=~0u)
```

AST · строки 57–60

```
58 Инициализирует — : CallFrameSetupOpcode(CFSetupOpcode), CallFrameDestroyOpcode(CFDestroyOpcode)
59 Пустое тело функции.
```

<a id="sym-1935604"></a>

## llvm::TargetInstrInfo::~TargetInstrInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 62 · prototype

```
llvm::TargetInstrInfo::~TargetInstrInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935605"></a>

## llvm::TargetInstrInfo::getRegClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 66 · prototype

```
const TargetRegisterClass * llvm::TargetInstrInfo::getRegClass(const MCInstrDesc & TID,unsigned OpNum,const TargetRegisterInfo * TRI,const MachineFunction & MF) const
```

Комментарий исходника

```
Given a machine instruction descriptor, returns the register
class constraint for OpNum, or NULL.
```

<a id="sym-1935606"></a>

## llvm::TargetInstrInfo::isTriviallyReMaterializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 76 · function

```
bool llvm::TargetInstrInfo::isTriviallyReMaterializable(const MachineInstr * MI,AliasAnalysis * AA=nullptr) const
```

AST · строки 76–82

```
78 Возвращает MI->getOpcode() == TargetOpcode::IMPLICIT_DEF || (MI->getDesc().isRematerializable() && (isReallyTriviallyReMaterializable(MI, AA) || isReallyTriviallyReMaterializableGeneric(MI, AA)))
```

<a id="sym-1935607"></a>

## llvm::TargetInstrInfo::isReallyTriviallyReMaterializable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 92 · function

```
bool llvm::TargetInstrInfo::isReallyTriviallyReMaterializable(const MachineInstr * MI,AliasAnalysis * AA) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 92–95

```
94 Возвращает false
```

<a id="sym-1935608"></a>

## llvm::TargetInstrInfo::isReallyTriviallyReMaterializableGeneric

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 102 · prototype

```
bool llvm::TargetInstrInfo::isReallyTriviallyReMaterializableGeneric(const MachineInstr * MI,AliasAnalysis * AA) const
```

Комментарий исходника

```
For instructions with opcodes for which the M_REMATERIALIZABLE flag is
set and the target hook isReallyTriviallyReMaterializable returns false,
this function does target-independent tests to determine if the
instruction is really trivially rematerializable.
```

<a id="sym-1935609"></a>

## llvm::TargetInstrInfo::getCallFrameSetupOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 111 · function

```
unsigned llvm::TargetInstrInfo::getCallFrameSetupOpcode() const
```

AST · строки 111–111

```
111 Возвращает CallFrameSetupOpcode
```

<a id="sym-1935610"></a>

## llvm::TargetInstrInfo::getCallFrameDestroyOpcode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 112 · function

```
unsigned llvm::TargetInstrInfo::getCallFrameDestroyOpcode() const
```

AST · строки 112–112

```
112 Возвращает CallFrameDestroyOpcode
```

<a id="sym-1935611"></a>

## llvm::TargetInstrInfo::getSPAdjust

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 118 · prototype

```
int llvm::TargetInstrInfo::getSPAdjust(const MachineInstr * MI) const
```

Комментарий исходника

```
Returns the actual stack pointer adjustment made by an instruction
as part of a call sequence. By default, only call frame setup/destroy
instructions adjust the stack, but targets may want to override this
to enable more fine-grained adjustment, or adjust by a different value.
```

<a id="sym-1935612"></a>

## llvm::TargetInstrInfo::isCoalescableExtInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 125 · function

```
bool llvm::TargetInstrInfo::isCoalescableExtInstr(const MachineInstr & MI,unsigned & SrcReg,unsigned & DstReg,unsigned & SubIdx) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 125–129

```
128 Возвращает false
```

<a id="sym-1935613"></a>

## llvm::TargetInstrInfo::isLoadFromStackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 136 · function

```
unsigned llvm::TargetInstrInfo::isLoadFromStackSlot(const MachineInstr * MI,int & FrameIndex) const
```

AST · строки 136–139

```
138 Возвращает 0
```

<a id="sym-1935614"></a>

## llvm::TargetInstrInfo::isLoadFromStackSlotPostFE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 143 · function

```
unsigned llvm::TargetInstrInfo::isLoadFromStackSlotPostFE(const MachineInstr * MI,int & FrameIndex) const
```

AST · строки 143–146

```
145 Возвращает 0
```

<a id="sym-1935615"></a>

## llvm::TargetInstrInfo::hasLoadFromStackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 154 · prototype

```
bool llvm::TargetInstrInfo::hasLoadFromStackSlot(const MachineInstr * MI,const MachineMemOperand * & MMO,int & FrameIndex) const
```

Комментарий исходника

```
If the specified machine instruction has a load from a stack slot,
return true along with the FrameIndex of the loaded stack slot and the
machine mem operand containing the reference.
If not, return false.  Unlike isLoadFromStackSlot, this returns true for
any instructions that loads from the stack.  This is just a hint, as some
cases may be missed.
```

<a id="sym-1935616"></a>

## llvm::TargetInstrInfo::isStoreToStackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 163 · function

```
unsigned llvm::TargetInstrInfo::isStoreToStackSlot(const MachineInstr * MI,int & FrameIndex) const
```

AST · строки 163–166

```
165 Возвращает 0
```

<a id="sym-1935617"></a>

## llvm::TargetInstrInfo::isStoreToStackSlotPostFE

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 170 · function

```
unsigned llvm::TargetInstrInfo::isStoreToStackSlotPostFE(const MachineInstr * MI,int & FrameIndex) const
```

AST · строки 170–173

```
172 Возвращает 0
```

<a id="sym-1935618"></a>

## llvm::TargetInstrInfo::hasStoreToStackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 181 · prototype

```
bool llvm::TargetInstrInfo::hasStoreToStackSlot(const MachineInstr * MI,const MachineMemOperand * & MMO,int & FrameIndex) const
```

Комментарий исходника

```
If the specified machine instruction has a store to a stack slot,
return true along with the FrameIndex of the loaded stack slot and the
machine mem operand containing the reference.
If not, return false.  Unlike isStoreToStackSlot,
this returns true for any instructions that stores to the
stack.  This is just a hint, as some cases may be missed.
```

<a id="sym-1935619"></a>

## llvm::TargetInstrInfo::isStackSlotCopy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 188 · function

```
bool llvm::TargetInstrInfo::isStackSlotCopy(const MachineInstr * MI,int & DestFrameIndex,int & SrcFrameIndex) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 188–191

```
190 Возвращает false
```

<a id="sym-1935620"></a>

## llvm::TargetInstrInfo::getStackSlotRange

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 206 · prototype

```
bool llvm::TargetInstrInfo::getStackSlotRange(const TargetRegisterClass * RC,unsigned SubIdx,unsigned & Size,unsigned & Offset,const MachineFunction & MF) const
```

Комментарий исходника

```
Compute the size in bytes and offset within a stack slot of a spilled
register or subregister.

\param [out] Size in bytes of the spilled value.
\param [out] Offset in bytes within the stack slot.
\returns true if both Size and Offset are successfully computed.

Not all subregisters have computable spill slots. For example,
subregisters registers may not be byte-sized, and a pair of discontiguous
subregisters has no single offset.

Targets with nontrivial bigendian implementations may need to override
this, particularly to support spilled vector registers.
```

<a id="sym-1935621"></a>

## llvm::TargetInstrInfo::isAsCheapAsAMove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 214 · function

```
bool llvm::TargetInstrInfo::isAsCheapAsAMove(const MachineInstr * MI) const
```

Возвращает результат MI->isAsCheapAsAMove без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 214–216

```
215 Возвращает MI->isAsCheapAsAMove()
```

<a id="sym-1935622"></a>

## llvm::TargetInstrInfo::reMaterialize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 223 · prototype

```
void llvm::TargetInstrInfo::reMaterialize(MachineBasicBlock & MBB,MachineBasicBlock::iterator MI,unsigned DestReg,unsigned SubIdx,const MachineInstr * Orig,const TargetRegisterInfo & TRI) const
```

Комментарий исходника

```
Re-issue the specified 'original' instruction at the
specific location targeting a new destination register.
The register in Orig->getOperand(0).getReg() will be substituted by
DestReg:SubIdx. Any existing subreg index is preserved or composed with
SubIdx.
```

<a id="sym-1935623"></a>

## llvm::TargetInstrInfo::duplicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 234 · prototype

```
MachineInstr * llvm::TargetInstrInfo::duplicate(MachineInstr * Orig,MachineFunction & MF) const
```

Комментарий исходника

```
Create a duplicate of the Orig instruction in MF. This is like
MachineFunction::CloneMachineInstr(), but the target may update operands
that are required to be unique.

The instruction must be duplicable as indicated by isNotDuplicable().
```

<a id="sym-1935624"></a>

## llvm::TargetInstrInfo::convertToThreeAddress

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 248 · function

```
MachineInstr * llvm::TargetInstrInfo::convertToThreeAddress(MachineFunction::iterator & MFI,MachineBasicBlock::iterator & MBBI,LiveVariables * LV) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 248–251

```
250 Возвращает nullptr
```

<a id="sym-1935625"></a>

## llvm::TargetInstrInfo::commuteInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 261 · prototype

```
MachineInstr * llvm::TargetInstrInfo::commuteInstruction(MachineInstr * MI,bool NewMI=false) const
```

Комментарий исходника

```
If a target has any instructions that are commutable but require
converting to different instructions or making non-trivial changes to
commute them, this method can overloaded to do that.
The default implementation simply swaps the commutable operands.
If NewMI is false, MI is modified in place and returned; otherwise, a
new machine instruction is created and returned.  Do not call this
method for a non-commutable instruction, but there may be some cases
where this method fails and returns null.
```

<a id="sym-1935626"></a>

## llvm::TargetInstrInfo::findCommutedOpIndices

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 267 · prototype

```
bool llvm::TargetInstrInfo::findCommutedOpIndices(MachineInstr * MI,unsigned & SrcOpIdx1,unsigned & SrcOpIdx2) const
```

Комментарий исходника

```
If specified MI is commutable, return the two operand indices that would
swap value. Return false if the instruction
is not in a form which this routine understands.
```

<a id="sym-1935627"></a>

## llvm::TargetInstrInfo::RegSubRegPair::RegSubRegPair

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 275 · function

```
llvm::TargetInstrInfo::RegSubRegPair::RegSubRegPair(unsigned Reg=0,unsigned SubReg=0)
```

AST · строки 275–276

```
276 Инициализирует — : Reg(Reg), SubReg(SubReg)
276 Пустое тело функции.
```

<a id="sym-1935628"></a>

## llvm::TargetInstrInfo::RegSubRegPairAndIdx::RegSubRegPairAndIdx

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 283 · function

```
llvm::TargetInstrInfo::RegSubRegPairAndIdx::RegSubRegPairAndIdx(unsigned Reg=0,unsigned SubReg=0,unsigned SubIdx=0)
```

AST · строки 283–285

```
285 Инициализирует — : RegSubRegPair(Reg, SubReg), SubIdx(SubIdx)
285 Пустое тело функции.
```

<a id="sym-1935629"></a>

## llvm::TargetInstrInfo::getRegSequenceInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 306 · prototype

```
bool llvm::TargetInstrInfo::getRegSequenceInputs(const MachineInstr & MI,unsigned DefIdx,SmallVectorImpl<RegSubRegPairAndIdx> & InputRegs) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935630"></a>

## llvm::TargetInstrInfo::getExtractSubregInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 324 · prototype

```
bool llvm::TargetInstrInfo::getExtractSubregInputs(const MachineInstr & MI,unsigned DefIdx,RegSubRegPairAndIdx & InputReg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935631"></a>

## llvm::TargetInstrInfo::getInsertSubregInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 344 · prototype

```
bool llvm::TargetInstrInfo::getInsertSubregInputs(const MachineInstr & MI,unsigned DefIdx,RegSubRegPair & BaseReg,RegSubRegPairAndIdx & InsertedReg) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935632"></a>

## llvm::TargetInstrInfo::produceSameValue

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 354 · prototype

```
bool llvm::TargetInstrInfo::produceSameValue(const MachineInstr * MI0,const MachineInstr * MI1,const MachineRegisterInfo * MRI=nullptr) const
```

Комментарий исходника

```
Return true if two machine instructions would produce identical values.
By default, this is only true when the two instructions
are deemed identical except for defs. If this function is called when the
IR is still in SSA form, the caller can pass the MachineRegisterInfo for
aggressive checks.
```

<a id="sym-1935633"></a>

## llvm::TargetInstrInfo::AnalyzeBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 383 · function

```
bool llvm::TargetInstrInfo::AnalyzeBranch(MachineBasicBlock & MBB,MachineBasicBlock * & TBB,MachineBasicBlock * & FBB,SmallVectorImpl<MachineOperand> & Cond,bool AllowModify=false) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 383–388

```
387 Возвращает true
```

<a id="sym-1935634"></a>

## llvm::TargetInstrInfo::MachineBranchPredicate::MachineBranchPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 415 · function

```
llvm::TargetInstrInfo::MachineBranchPredicate::MachineBranchPredicate()
```

AST · строки 415–419

```
416 Инициализирует — : Predicate(PRED_INVALID), LHS(MachineOperand::CreateImm(0)), RHS(MachineOperand::CreateImm(0)), TrueDest(nullptr), FalseDest(nullptr), ConditionDef(nullptr), SingleUseCondition(false)
418 Пустое тело функции.
```

<a id="sym-1935635"></a>

## llvm::TargetInstrInfo::AnalyzeBranchPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 429 · function

```
bool llvm::TargetInstrInfo::AnalyzeBranchPredicate(MachineBasicBlock & MBB,MachineBranchPredicate & MBP,bool AllowModify=false) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 429–433

```
432 Возвращает true
```

<a id="sym-1935636"></a>

## llvm::TargetInstrInfo::RemoveBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 438 · function

```
unsigned llvm::TargetInstrInfo::RemoveBranch(MachineBasicBlock & MBB) const
```

Передаёт управление llvm_unreachable с аргументами "Target didn't implement TargetInstrInfo::RemoveBranch!". Сам вызов записан как отдельная инструкция.

AST · строки 438–440

```
439 Вызывает llvm_unreachable("Target didn't implement TargetInstrInfo::RemoveBranch!")
```

<a id="sym-1935637"></a>

## llvm::TargetInstrInfo::InsertBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 452 · function

```
unsigned llvm::TargetInstrInfo::InsertBranch(MachineBasicBlock & MBB,MachineBasicBlock * TBB,MachineBasicBlock * FBB,ArrayRef<MachineOperand> Cond,DebugLoc DL) const
```

Передаёт управление llvm_unreachable с аргументами "Target didn't implement TargetInstrInfo::InsertBranch!". Сам вызов записан как отдельная инструкция.

AST · строки 452–457

```
456 Вызывает llvm_unreachable("Target didn't implement TargetInstrInfo::InsertBranch!")
```

<a id="sym-1935638"></a>

## llvm::TargetInstrInfo::ReplaceTailWithBranchTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 461 · prototype

```
void llvm::TargetInstrInfo::ReplaceTailWithBranchTo(MachineBasicBlock::iterator Tail,MachineBasicBlock * NewDest) const
```

Комментарий исходника

```
Delete the instruction OldInst and everything after it, replacing it with
an unconditional branch to NewDest. This is used by the tail merging pass.
```

<a id="sym-1935639"></a>

## llvm::TargetInstrInfo::getUnconditionalBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 467 · function

```
void llvm::TargetInstrInfo::getUnconditionalBranch(MCInst & MI,const MCSymbolRefExpr * BranchTarget) const
```

Передаёт управление llvm_unreachable с аргументами "Target didn't implement " "TargetInstrInfo::getUnconditionalBranch!". Сам вызов записан как отдельная инструкция.

AST · строки 467–471

```
469 Вызывает llvm_unreachable("Target didn't implement " "TargetInstrInfo::getUnconditionalBranch!")
```

<a id="sym-1935640"></a>

## llvm::TargetInstrInfo::getTrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 474 · function

```
void llvm::TargetInstrInfo::getTrap(MCInst & MI) const
```

Передаёт управление llvm_unreachable с аргументами "Target didn't implement TargetInstrInfo::getTrap!". Сам вызов записан как отдельная инструкция.

AST · строки 474–476

```
475 Вызывает llvm_unreachable("Target didn't implement TargetInstrInfo::getTrap!")
```

<a id="sym-1935641"></a>

## llvm::TargetInstrInfo::getJumpInstrTableEntryBound

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 489 · function

```
unsigned llvm::TargetInstrInfo::getJumpInstrTableEntryBound() const
```

AST · строки 489–496

```
495 Возвращает 0
```

<a id="sym-1935642"></a>

## llvm::TargetInstrInfo::isLegalToSplitMBBAt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 501 · function

```
bool llvm::TargetInstrInfo::isLegalToSplitMBBAt(MachineBasicBlock & MBB,MachineBasicBlock::iterator MBBI) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 501–504

```
503 Возвращает true
```

<a id="sym-1935643"></a>

## llvm::TargetInstrInfo::isProfitableToIfCvt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 512 · function

```
bool llvm::TargetInstrInfo::isProfitableToIfCvt(MachineBasicBlock & MBB,unsigned NumCycles,unsigned ExtraPredCycles,const BranchProbability & Probability) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 512–516

```
515 Возвращает false
```

<a id="sym-1935644"></a>

## llvm::TargetInstrInfo::isProfitableToIfCvt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 525 · function

```
bool llvm::TargetInstrInfo::isProfitableToIfCvt(MachineBasicBlock & TMBB,unsigned NumTCycles,unsigned ExtraTCycles,MachineBasicBlock & FMBB,unsigned NumFCycles,unsigned ExtraFCycles,const BranchProbability & Probability) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 525–531

```
530 Возвращает false
```

<a id="sym-1935645"></a>

## llvm::TargetInstrInfo::isProfitableToDupForIfCvt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 540 · function

```
bool llvm::TargetInstrInfo::isProfitableToDupForIfCvt(MachineBasicBlock & MBB,unsigned NumCycles,const BranchProbability & Probability) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 540–543

```
542 Возвращает false
```

<a id="sym-1935646"></a>

## llvm::TargetInstrInfo::isProfitableToUnpredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 556 · function

```
bool llvm::TargetInstrInfo::isProfitableToUnpredicate(MachineBasicBlock & TMBB,MachineBasicBlock & FMBB) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 556–559

```
558 Возвращает false
```

<a id="sym-1935647"></a>

## llvm::TargetInstrInfo::canInsertSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 578 · function

```
bool llvm::TargetInstrInfo::canInsertSelect(const MachineBasicBlock & MBB,ArrayRef<MachineOperand> Cond,unsigned TrueReg,unsigned FalseReg,int & CondCycles,int & TrueCycles,int & FalseCycles) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 578–584

```
583 Возвращает false
```

<a id="sym-1935648"></a>

## llvm::TargetInstrInfo::insertSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 601 · function

```
void llvm::TargetInstrInfo::insertSelect(MachineBasicBlock & MBB,MachineBasicBlock::iterator I,DebugLoc DL,unsigned DstReg,ArrayRef<MachineOperand> Cond,unsigned TrueReg,unsigned FalseReg) const
```

Передаёт управление llvm_unreachable с аргументами "Target didn't implement TargetInstrInfo::insertSelect!". Сам вызов записан как отдельная инструкция.

AST · строки 601–606

```
605 Вызывает llvm_unreachable("Target didn't implement TargetInstrInfo::insertSelect!")
```

<a id="sym-1935649"></a>

## llvm::TargetInstrInfo::analyzeSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 626 · function

```
bool llvm::TargetInstrInfo::analyzeSelect(const MachineInstr * MI,SmallVectorImpl<MachineOperand> & Cond,unsigned & TrueOp,unsigned & FalseOp,bool & Optimizable) const
```

AST · строки 626–632

```
630 Вызывает assert(MI && MI->getDesc().isSelect() && "MI must be a select instruction")
631 Возвращает true
```

<a id="sym-1935650"></a>

## llvm::TargetInstrInfo::optimizeSelect

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 649 · function

```
MachineInstr * llvm::TargetInstrInfo::optimizeSelect(MachineInstr * MI,SmallPtrSetImpl<MachineInstr * > & NewMIs,bool PreferFalse=false) const
```

Передаёт управление llvm_unreachable с аргументами "Target must implement TargetInstrInfo::optimizeSelect!". Сам вызов записан как отдельная инструкция.

AST · строки 649–654

```
653 Вызывает llvm_unreachable("Target must implement TargetInstrInfo::optimizeSelect!")
```

<a id="sym-1935651"></a>

## llvm::TargetInstrInfo::copyPhysReg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 664 · function

```
void llvm::TargetInstrInfo::copyPhysReg(MachineBasicBlock & MBB,MachineBasicBlock::iterator MI,DebugLoc DL,unsigned DestReg,unsigned SrcReg,bool KillSrc) const
```

Передаёт управление llvm_unreachable с аргументами "Target didn't implement TargetInstrInfo::copyPhysReg!". Сам вызов записан как отдельная инструкция.

AST · строки 664–669

```
668 Вызывает llvm_unreachable("Target didn't implement TargetInstrInfo::copyPhysReg!")
```

<a id="sym-1935652"></a>

## llvm::TargetInstrInfo::storeRegToStackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 675 · function

```
void llvm::TargetInstrInfo::storeRegToStackSlot(MachineBasicBlock & MBB,MachineBasicBlock::iterator MI,unsigned SrcReg,bool isKill,int FrameIndex,const TargetRegisterClass * RC,const TargetRegisterInfo * TRI) const
```

Передаёт управление llvm_unreachable с аргументами "Target didn't implement " "TargetInstrInfo::storeRegToStackSlot!". Сам вызов записан как отдельная инструкция.

AST · строки 675–682

```
680 Вызывает llvm_unreachable("Target didn't implement " "TargetInstrInfo::storeRegToStackSlot!")
```

<a id="sym-1935653"></a>

## llvm::TargetInstrInfo::loadRegFromStackSlot

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 687 · function

```
void llvm::TargetInstrInfo::loadRegFromStackSlot(MachineBasicBlock & MBB,MachineBasicBlock::iterator MI,unsigned DestReg,int FrameIndex,const TargetRegisterClass * RC,const TargetRegisterInfo * TRI) const
```

Передаёт управление llvm_unreachable с аргументами "Target didn't implement " "TargetInstrInfo::loadRegFromStackSlot!". Сам вызов записан как отдельная инструкция.

AST · строки 687–694

```
692 Вызывает llvm_unreachable("Target didn't implement " "TargetInstrInfo::loadRegFromStackSlot!")
```

<a id="sym-1935654"></a>

## llvm::TargetInstrInfo::expandPostRAPseudo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 702 · function

```
bool llvm::TargetInstrInfo::expandPostRAPseudo(MachineBasicBlock::iterator MI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 702–704

```
703 Возвращает false
```

<a id="sym-1935655"></a>

## llvm::TargetInstrInfo::foldMemoryOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 712 · prototype

```
MachineInstr * llvm::TargetInstrInfo::foldMemoryOperand(MachineBasicBlock::iterator MI,ArrayRef<unsigned> Ops,int FrameIndex) const
```

Комментарий исходника

```
Attempt to fold a load or store of the specified stack
slot into the specified machine instruction for the specified operand(s).
If this is possible, a new instruction is returned with the specified
operand folded, otherwise NULL is returned.
The new instruction is inserted before MI, and the client is responsible
for removing the old instruction.
```

<a id="sym-1935656"></a>

## llvm::TargetInstrInfo::foldMemoryOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 717 · prototype

```
MachineInstr * llvm::TargetInstrInfo::foldMemoryOperand(MachineBasicBlock::iterator MI,ArrayRef<unsigned> Ops,MachineInstr * LoadMI) const
```

Комментарий исходника

```
Same as the previous version except it allows folding of any load and
store from / to any address, not just from a specific stack slot.
```

<a id="sym-1935657"></a>

## llvm::TargetInstrInfo::getMachineCombinerPatterns

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 728 · function

```
bool llvm::TargetInstrInfo::getMachineCombinerPatterns(MachineInstr & Root,SmallVectorImpl<MachineCombinerPattern::MC_PATTERN> & Pattern) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 728–732

```
731 Возвращает false
```

<a id="sym-1935658"></a>

## llvm::TargetInstrInfo::genAlternativeCodeSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 744 · function

```
void llvm::TargetInstrInfo::genAlternativeCodeSequence(MachineInstr & Root,MachineCombinerPattern::MC_PATTERN Pattern,SmallVectorImpl<MachineInstr * > & InsInstrs,SmallVectorImpl<MachineInstr * > & DelInstrs,DenseMap<unsigned,unsigned> & InstrIdxForVirtReg) const
```

AST · строки 744–750

```
749 Завершает вызов без значения
```

<a id="sym-1935659"></a>

## llvm::TargetInstrInfo::useMachineCombiner

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 753 · function

```
bool llvm::TargetInstrInfo::useMachineCombiner() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 753–753

```
753 Возвращает false
```

<a id="sym-1935660"></a>

## llvm::TargetInstrInfo::foldMemoryOperandImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 761 · function

```
MachineInstr * llvm::TargetInstrInfo::foldMemoryOperandImpl(MachineFunction & MF,MachineInstr * MI,ArrayRef<unsigned> Ops,MachineBasicBlock::iterator InsertPt,int FrameIndex) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 761–765

```
764 Возвращает nullptr
```

<a id="sym-1935661"></a>

## llvm::TargetInstrInfo::foldMemoryOperandImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 772 · function

```
MachineInstr * llvm::TargetInstrInfo::foldMemoryOperandImpl(MachineFunction & MF,MachineInstr * MI,ArrayRef<unsigned> Ops,MachineBasicBlock::iterator InsertPt,MachineInstr * LoadMI) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 772–776

```
775 Возвращает nullptr
```

<a id="sym-1935662"></a>

## llvm::TargetInstrInfo::getRegSequenceLikeInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 786 · function

```
bool llvm::TargetInstrInfo::getRegSequenceLikeInputs(const MachineInstr & MI,unsigned DefIdx,SmallVectorImpl<RegSubRegPairAndIdx> & InputRegs) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 786–790

```
789 Возвращает false
```

<a id="sym-1935663"></a>

## llvm::TargetInstrInfo::getExtractSubregLikeInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 800 · function

```
bool llvm::TargetInstrInfo::getExtractSubregLikeInputs(const MachineInstr & MI,unsigned DefIdx,RegSubRegPairAndIdx & InputReg) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 800–804

```
803 Возвращает false
```

<a id="sym-1935664"></a>

## llvm::TargetInstrInfo::getInsertSubregLikeInputs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 815 · function

```
bool llvm::TargetInstrInfo::getInsertSubregLikeInputs(const MachineInstr & MI,unsigned DefIdx,RegSubRegPair & BaseReg,RegSubRegPairAndIdx & InsertedReg) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 815–819

```
818 Возвращает false
```

<a id="sym-1935665"></a>

## llvm::TargetInstrInfo::canFoldMemoryOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 823 · prototype

```
bool llvm::TargetInstrInfo::canFoldMemoryOperand(const MachineInstr * MI,ArrayRef<unsigned> Ops) const
```

Комментарий исходника

```
Returns true for the specified load / store if folding is possible.
```

<a id="sym-1935666"></a>

## llvm::TargetInstrInfo::unfoldMemoryOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 829 · function

```
bool llvm::TargetInstrInfo::unfoldMemoryOperand(MachineFunction & MF,MachineInstr * MI,unsigned Reg,bool UnfoldLoad,bool UnfoldStore,SmallVectorImpl<MachineInstr * > & NewMIs) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 829–833

```
832 Возвращает false
```

<a id="sym-1935667"></a>

## llvm::TargetInstrInfo::unfoldMemoryOperand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 835 · function

```
bool llvm::TargetInstrInfo::unfoldMemoryOperand(SelectionDAG & DAG,SDNode * N,SmallVectorImpl<SDNode * > & NewNodes) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 835–838

```
837 Возвращает false
```

<a id="sym-1935668"></a>

## llvm::TargetInstrInfo::getOpcodeAfterMemoryUnfold

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 846 · function

```
unsigned llvm::TargetInstrInfo::getOpcodeAfterMemoryUnfold(unsigned Opc,bool UnfoldLoad,bool UnfoldStore,unsigned * LoadRegIndex=nullptr) const
```

AST · строки 846–850

```
849 Возвращает 0
```

<a id="sym-1935669"></a>

## llvm::TargetInstrInfo::areLoadsFromSameBasePtr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 856 · function

```
bool llvm::TargetInstrInfo::areLoadsFromSameBasePtr(SDNode * Load1,SDNode * Load2,int64_t & Offset1,int64_t & Offset2) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 856–859

```
858 Возвращает false
```

<a id="sym-1935670"></a>

## llvm::TargetInstrInfo::shouldScheduleLoadsNear

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 869 · function

```
bool llvm::TargetInstrInfo::shouldScheduleLoadsNear(SDNode * Load1,SDNode * Load2,int64_t Offset1,int64_t Offset2,unsigned NumLoads) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 869–873

```
872 Возвращает false
```

<a id="sym-1935671"></a>

## llvm::TargetInstrInfo::getMemOpBaseRegImmOfs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 877 · function

```
bool llvm::TargetInstrInfo::getMemOpBaseRegImmOfs(MachineInstr * MemOp,unsigned & BaseReg,unsigned & Offset,const TargetRegisterInfo * TRI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 877–881

```
880 Возвращает false
```

<a id="sym-1935672"></a>

## llvm::TargetInstrInfo::enableClusterLoads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 883 · function

```
bool llvm::TargetInstrInfo::enableClusterLoads() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 883–883

```
883 Возвращает false
```

<a id="sym-1935673"></a>

## llvm::TargetInstrInfo::shouldClusterLoads

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 885 · function

```
bool llvm::TargetInstrInfo::shouldClusterLoads(MachineInstr * FirstLdSt,MachineInstr * SecondLdSt,unsigned NumLoads) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 885–889

```
888 Возвращает false
```

<a id="sym-1935674"></a>

## llvm::TargetInstrInfo::shouldScheduleAdjacent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 893 · function

```
bool llvm::TargetInstrInfo::shouldScheduleAdjacent(MachineInstr * First,MachineInstr * Second) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 893–896

```
895 Возвращает false
```

<a id="sym-1935675"></a>

## llvm::TargetInstrInfo::ReverseBranchCondition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 901 · function

```
bool llvm::TargetInstrInfo::ReverseBranchCondition(SmallVectorImpl<MachineOperand> & Cond) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 901–903

```
902 Возвращает true
```

<a id="sym-1935676"></a>

## llvm::TargetInstrInfo::insertNoop

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 906 · prototype

```
void llvm::TargetInstrInfo::insertNoop(MachineBasicBlock & MBB,MachineBasicBlock::iterator MI) const
```

Комментарий исходника

```
Insert a noop into the instruction stream at the specified point.
```

<a id="sym-1935677"></a>

## llvm::TargetInstrInfo::getNoopForMachoTarget

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 911 · prototype

```
void llvm::TargetInstrInfo::getNoopForMachoTarget(MCInst & NopInst) const
```

Комментарий исходника

```
Return the noop instruction to use for a noop.
```

<a id="sym-1935678"></a>

## llvm::TargetInstrInfo::isPredicated

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 915 · function

```
bool llvm::TargetInstrInfo::isPredicated(const MachineInstr * MI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 915–917

```
916 Возвращает false
```

<a id="sym-1935679"></a>

## llvm::TargetInstrInfo::isUnpredicatedTerminator

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 921 · prototype

```
bool llvm::TargetInstrInfo::isUnpredicatedTerminator(const MachineInstr * MI) const
```

Комментарий исходника

```
Returns true if the instruction is a
terminator instruction that has not been predicated.
```

<a id="sym-1935680"></a>

## llvm::TargetInstrInfo::PredicateInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 926 · prototype

```
bool llvm::TargetInstrInfo::PredicateInstruction(MachineInstr * MI,ArrayRef<MachineOperand> Pred) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935681"></a>

## llvm::TargetInstrInfo::SubsumesPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 932 · function

```
bool llvm::TargetInstrInfo::SubsumesPredicate(ArrayRef<MachineOperand> Pred1,ArrayRef<MachineOperand> Pred2) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 932–935

```
934 Возвращает false
```

<a id="sym-1935682"></a>

## llvm::TargetInstrInfo::DefinesPredicate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 940 · function

```
bool llvm::TargetInstrInfo::DefinesPredicate(MachineInstr * MI,std::vector<MachineOperand> & Pred) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 940–943

```
942 Возвращает false
```

<a id="sym-1935683"></a>

## llvm::TargetInstrInfo::isPredicable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 948 · function

```
bool llvm::TargetInstrInfo::isPredicable(MachineInstr * MI) const
```

AST · строки 948–950

```
949 Возвращает MI->getDesc().isPredicable()
```

<a id="sym-1935684"></a>

## llvm::TargetInstrInfo::isSafeToMoveRegClassDefs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 954 · function

```
bool llvm::TargetInstrInfo::isSafeToMoveRegClassDefs(const TargetRegisterClass * RC) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 954–956

```
955 Возвращает true
```

<a id="sym-1935685"></a>

## llvm::TargetInstrInfo::isSchedulingBoundary

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 960 · prototype

```
bool llvm::TargetInstrInfo::isSchedulingBoundary(const MachineInstr * MI,const MachineBasicBlock * MBB,const MachineFunction & MF) const
```

Комментарий исходника

```
Test if the given instruction should be considered a scheduling boundary.
This primarily includes labels and terminators.
```

<a id="sym-1935686"></a>

## llvm::TargetInstrInfo::getInlineAsmLength

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 966 · prototype

```
unsigned llvm::TargetInstrInfo::getInlineAsmLength(const char * Str,const MCAsmInfo & MAI) const
```

Комментарий исходника

```
Measure the specified inline asm to determine an approximation of its
length.
```

<a id="sym-1935687"></a>

## llvm::TargetInstrInfo::CreateTargetHazardRecognizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 972 · prototype

```
ScheduleHazardRecognizer * llvm::TargetInstrInfo::CreateTargetHazardRecognizer(const TargetSubtargetInfo * STI,const ScheduleDAG * DAG) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935688"></a>

## llvm::TargetInstrInfo::CreateTargetMIHazardRecognizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 978 · prototype

```
ScheduleHazardRecognizer * llvm::TargetInstrInfo::CreateTargetMIHazardRecognizer(const InstrItineraryData *,const ScheduleDAG * DAG) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935689"></a>

## llvm::TargetInstrInfo::CreateTargetPostRAHazardRecognizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 984 · prototype

```
ScheduleHazardRecognizer * llvm::TargetInstrInfo::CreateTargetPostRAHazardRecognizer(const InstrItineraryData *,const ScheduleDAG * DAG) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935690"></a>

## llvm::TargetInstrInfo::usePreRAHazardRecognizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 989 · prototype

```
bool llvm::TargetInstrInfo::usePreRAHazardRecognizer() const
```

Комментарий исходника

```
Provide a global flag for disabling the PreRA hazard recognizer that
targets may choose to honor.
```

<a id="sym-1935691"></a>

## llvm::TargetInstrInfo::analyzeCompare

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 995 · function

```
bool llvm::TargetInstrInfo::analyzeCompare(const MachineInstr * MI,unsigned & SrcReg,unsigned & SrcReg2,int & Mask,int & Value) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 995–999

```
998 Возвращает false
```

<a id="sym-1935692"></a>

## llvm::TargetInstrInfo::optimizeCompareInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1004 · function

```
bool llvm::TargetInstrInfo::optimizeCompareInstr(MachineInstr * CmpInstr,unsigned SrcReg,unsigned SrcReg2,int Mask,int Value,const MachineRegisterInfo * MRI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1004–1009

```
1008 Возвращает false
```

<a id="sym-1935693"></a>

## llvm::TargetInstrInfo::optimizeCondBranch

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1010 · function

```
bool llvm::TargetInstrInfo::optimizeCondBranch(MachineInstr * MI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1010–1010

```
1010 Возвращает false
```

<a id="sym-1935694"></a>

## llvm::TargetInstrInfo::optimizeLoadInstr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1019 · function

```
MachineInstr * llvm::TargetInstrInfo::optimizeLoadInstr(MachineInstr * MI,const MachineRegisterInfo * MRI,unsigned & FoldAsLoadDefReg,MachineInstr * & DefMI) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1019–1024

```
1023 Возвращает nullptr
```

<a id="sym-1935695"></a>

## llvm::TargetInstrInfo::FoldImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1032 · function

```
bool llvm::TargetInstrInfo::FoldImmediate(MachineInstr * UseMI,MachineInstr * DefMI,unsigned Reg,MachineRegisterInfo * MRI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1032–1035

```
1034 Возвращает false
```

<a id="sym-1935696"></a>

## llvm::TargetInstrInfo::getNumMicroOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1041 · prototype

```
unsigned llvm::TargetInstrInfo::getNumMicroOps(const InstrItineraryData * ItinData,const MachineInstr * MI) const
```

Комментарий исходника

```
Return the number of u-operations the given machine
instruction will be decoded to on the target cpu. The itinerary's
IssueWidth is the number of microops that can be dispatched each
cycle. An instruction with zero microops takes no dispatch resources.
```

<a id="sym-1935697"></a>

## llvm::TargetInstrInfo::isZeroCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1048 · function

```
bool llvm::TargetInstrInfo::isZeroCost(unsigned Opcode) const
```

Результат определяет оператор <= для левого операнда Opcode и правого операнда TargetOpcode::COPY.

AST · строки 1048–1050

```
1049 Возвращает Opcode <= TargetOpcode::COPY
```

<a id="sym-1935698"></a>

## llvm::TargetInstrInfo::getOperandLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1052 · prototype

```
int llvm::TargetInstrInfo::getOperandLatency(const InstrItineraryData * ItinData,SDNode * DefNode,unsigned DefIdx,SDNode * UseNode,unsigned UseIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935699"></a>

## llvm::TargetInstrInfo::getOperandLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1064 · prototype

```
int llvm::TargetInstrInfo::getOperandLatency(const InstrItineraryData * ItinData,const MachineInstr * DefMI,unsigned DefIdx,const MachineInstr * UseMI,unsigned UseIdx) const
```

Комментарий исходника

```
Compute and return the use operand latency of a given pair of def and use.
In most cases, the static scheduling itinerary was enough to determine the
operand latency. But it may not be possible for instructions with variable
number of defs / uses.

This is a raw interface to the itinerary that may be directly overridden
by a target. Use computeOperandLatency to get the best estimate of
latency.
```

<a id="sym-1935700"></a>

## llvm::TargetInstrInfo::computeOperandLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1071 · prototype

```
unsigned llvm::TargetInstrInfo::computeOperandLatency(const InstrItineraryData * ItinData,const MachineInstr * DefMI,unsigned DefIdx,const MachineInstr * UseMI,unsigned UseIdx) const
```

Комментарий исходника

```
Compute and return the latency of the given data
dependent def and use when the operand indices are already known.
```

<a id="sym-1935701"></a>

## llvm::TargetInstrInfo::getInstrLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1079 · prototype

```
unsigned llvm::TargetInstrInfo::getInstrLatency(const InstrItineraryData * ItinData,const MachineInstr * MI,unsigned * PredCost=nullptr) const
```

Комментарий исходника

```
Compute the instruction latency of a given instruction.
If the instruction has higher cost when predicated, it's returned via
PredCost.
```

<a id="sym-1935702"></a>

## llvm::TargetInstrInfo::getPredicationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1083 · prototype

```
unsigned llvm::TargetInstrInfo::getPredicationCost(const MachineInstr * MI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935703"></a>

## llvm::TargetInstrInfo::getInstrLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1085 · prototype

```
int llvm::TargetInstrInfo::getInstrLatency(const InstrItineraryData * ItinData,SDNode * Node) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935704"></a>

## llvm::TargetInstrInfo::defaultDefLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1089 · prototype

```
unsigned llvm::TargetInstrInfo::defaultDefLatency(const MCSchedModel & SchedModel,const MachineInstr * DefMI) const
```

Комментарий исходника

```
Return the default expected latency for a def based on it's opcode.
```

<a id="sym-1935705"></a>

## llvm::TargetInstrInfo::computeDefOperandLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1092 · prototype

```
int llvm::TargetInstrInfo::computeDefOperandLatency(const InstrItineraryData * ItinData,const MachineInstr * DefMI) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935706"></a>

## llvm::TargetInstrInfo::isHighLatencyDef

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1096 · function

```
bool llvm::TargetInstrInfo::isHighLatencyDef(int opc) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1096–1096

```
1096 Возвращает false
```

<a id="sym-1935707"></a>

## llvm::TargetInstrInfo::hasHighOperandLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1104 · function

```
bool llvm::TargetInstrInfo::hasHighOperandLatency(const TargetSchedModel & SchedModel,const MachineRegisterInfo * MRI,const MachineInstr * DefMI,unsigned DefIdx,const MachineInstr * UseMI,unsigned UseIdx) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1104–1109

```
1108 Возвращает false
```

<a id="sym-1935708"></a>

## llvm::TargetInstrInfo::hasLowDefLatency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1114 · prototype

```
bool llvm::TargetInstrInfo::hasLowDefLatency(const TargetSchedModel & SchedModel,const MachineInstr * DefMI,unsigned DefIdx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935709"></a>

## llvm::TargetInstrInfo::verifyInstruction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1119 · function

```
bool llvm::TargetInstrInfo::verifyInstruction(const MachineInstr * MI,StringRef & ErrInfo) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1119–1121

```
1120 Возвращает true
```

<a id="sym-1935710"></a>

## llvm::TargetInstrInfo::getExecutionDomain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1143 · function

```
std::pair<uint16_t,uint16_t> llvm::TargetInstrInfo::getExecutionDomain(const MachineInstr * MI) const
```

Возвращает результат std::make_pair с аргументами 0, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1143–1145

```
1144 Возвращает std::make_pair(0, 0)
```

<a id="sym-1935711"></a>

## llvm::TargetInstrInfo::setExecutionDomain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1151 · function

```
void llvm::TargetInstrInfo::setExecutionDomain(MachineInstr * MI,unsigned Domain) const
```

AST · строки 1151–1151

```
1151 Пустое тело функции.
```

<a id="sym-1935712"></a>

## llvm::TargetInstrInfo::getPartialRegUpdateClearance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1194 · function

```
unsigned llvm::TargetInstrInfo::getPartialRegUpdateClearance(const MachineInstr * MI,unsigned OpNum,const TargetRegisterInfo * TRI) const
```

AST · строки 1194–1198

```
1197 Возвращает 0
```

<a id="sym-1935713"></a>

## llvm::TargetInstrInfo::getUndefRegClearance

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1214 · function

```
unsigned llvm::TargetInstrInfo::getUndefRegClearance(const MachineInstr * MI,unsigned & OpNum,const TargetRegisterInfo * TRI) const
```

AST · строки 1214–1218

```
1217 Возвращает 0
```

<a id="sym-1935714"></a>

## llvm::TargetInstrInfo::breakPartialRegDependency

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1238 · function

```
void llvm::TargetInstrInfo::breakPartialRegDependency(MachineBasicBlock::iterator MI,unsigned OpNum,const TargetRegisterInfo * TRI) const
```

AST · строки 1238–1239

```
1239 Пустое тело функции.
```

<a id="sym-1935715"></a>

## llvm::TargetInstrInfo::CreateTargetScheduleState

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1243 · function

```
DFAPacketizer * llvm::TargetInstrInfo::CreateTargetScheduleState(const TargetSubtargetInfo &) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1243–1245

```
1244 Возвращает nullptr
```

<a id="sym-1935716"></a>

## llvm::TargetInstrInfo::areMemAccessesTriviallyDisjoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1252 · function

```
bool llvm::TargetInstrInfo::areMemAccessesTriviallyDisjoint(MachineInstr * MIa,MachineInstr * MIb,AliasAnalysis * AA=nullptr) const
```

AST · строки 1252–1259

```
1254 Вызывает assert(MIa && (MIa->mayLoad() || MIa->mayStore()) && "MIa must load from or modify a memory location")
1256 Вызывает assert(MIb && (MIb->mayLoad() || MIb->mayStore()) && "MIb must load from or modify a memory location")
1258 Возвращает false
```

<a id="sym-1935717"></a>

## llvm::TargetInstrInfo::getMachineCSELookAheadLimit

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetInstrInfo.h, строка 1263 · function

```
unsigned llvm::TargetInstrInfo::getMachineCSELookAheadLimit() const
```

AST · строки 1263–1267

```
1266 Возвращает 5
```

<a id="sym-1935718"></a>

## llvm::TargetIntrinsicInfo::TargetIntrinsicInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetIntrinsicInfo.h, строка 31 · prototype

```
llvm::TargetIntrinsicInfo::TargetIntrinsicInfo(const TargetIntrinsicInfo &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935719"></a>

## llvm::TargetIntrinsicInfo::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetIntrinsicInfo.h, строка 32 · prototype

```
void llvm::TargetIntrinsicInfo::operator =(const TargetIntrinsicInfo &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935720"></a>

## llvm::TargetIntrinsicInfo::TargetIntrinsicInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetIntrinsicInfo.h, строка 34 · prototype

```
llvm::TargetIntrinsicInfo::TargetIntrinsicInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935721"></a>

## llvm::TargetIntrinsicInfo::~TargetIntrinsicInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetIntrinsicInfo.h, строка 35 · prototype

```
llvm::TargetIntrinsicInfo::~TargetIntrinsicInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-1935722"></a>

## llvm::TargetIntrinsicInfo::getName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetIntrinsicInfo.h, строка 43 · prototype

```
std::string llvm::TargetIntrinsicInfo::getName(unsigned IID,Type ** Tys=nullptr,unsigned numTys=0) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935723"></a>

## llvm::TargetIntrinsicInfo::lookupName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetIntrinsicInfo.h, строка 48 · prototype

```
unsigned llvm::TargetIntrinsicInfo::lookupName(const char * Name,unsigned Len) const
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935724"></a>

## llvm::TargetIntrinsicInfo::getIntrinsicID

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetIntrinsicInfo.h, строка 51 · prototype

```
unsigned llvm::TargetIntrinsicInfo::getIntrinsicID(Function * F) const
```

Комментарий исходника

```
Return the target intrinsic ID of a function, or 0.
```

<a id="sym-1935725"></a>

## llvm::TargetIntrinsicInfo::isOverloaded

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetIntrinsicInfo.h, строка 54 · prototype

```
bool llvm::TargetIntrinsicInfo::isOverloaded(unsigned IID) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935726"></a>

## llvm::TargetIntrinsicInfo::getDeclaration

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetIntrinsicInfo.h, строка 59 · prototype

```
Function * llvm::TargetIntrinsicInfo::getDeclaration(Module * M,unsigned ID,Type ** Tys=nullptr,unsigned numTys=0) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1935727"></a>

## llvm::TargetLoweringBase::TargetLoweringBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 80 · prototype

```
llvm::TargetLoweringBase::TargetLoweringBase(const TargetLoweringBase &)
```

Явное объявление · строки 80–80

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935728"></a>

## llvm::TargetLoweringBase::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 81 · prototype

```
void llvm::TargetLoweringBase::operator =(const TargetLoweringBase &)
```

Явное объявление · строки 81–81

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935729"></a>

## llvm::TargetLoweringBase::getExtendForContent

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 139 · function

```
ISD::NodeType llvm::TargetLoweringBase::getExtendForContent(BooleanContent Content)
```

AST · строки 139–152

```
140 Выбор ветви — switch (Content)
141   Ветка UndefinedBooleanContent
143     Возвращает ISD::ANY_EXTEND
144   Ветка ZeroOrOneBooleanContent
146     Возвращает ISD::ZERO_EXTEND
147   Ветка ZeroOrNegativeOneBooleanContent
149     Возвращает ISD::SIGN_EXTEND
151 Вызывает llvm_unreachable("Invalid content kind")
```

<a id="sym-1935730"></a>

## llvm::TargetLoweringBase::TargetLoweringBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 155 · prototype

```
llvm::TargetLoweringBase::TargetLoweringBase(const TargetMachine & TM)
```

Комментарий исходника

```
NOTE: The TargetMachine owns TLOF.
```

<a id="sym-1935731"></a>

## llvm::TargetLoweringBase::~TargetLoweringBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 156 · function

```
llvm::TargetLoweringBase::~TargetLoweringBase()
```

AST · строки 156–156

```
156 Пустое тело функции.
```

<a id="sym-1935732"></a>

## llvm::TargetLoweringBase::initActions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 160 · prototype

```
void llvm::TargetLoweringBase::initActions()
```

Комментарий исходника

```
\brief Initialize all of the actions to default values.
```

<a id="sym-1935733"></a>

## llvm::TargetLoweringBase::getTargetMachine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 163 · function

```
const TargetMachine & llvm::TargetLoweringBase::getTargetMachine() const
```

Границы Ctags · строки 163–163

```
163 Возвращает TM
```

<a id="sym-1935734"></a>

## llvm::TargetLoweringBase::useSoftFloat

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 165 · function

```
bool llvm::TargetLoweringBase::useSoftFloat() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 165–165

```
165 Возвращает false
```

<a id="sym-1935735"></a>

## llvm::TargetLoweringBase::getPointerTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 170 · function

```
MVT llvm::TargetLoweringBase::getPointerTy(const DataLayout & DL,uint32_t AS=0) const
```

AST · строки 170–172

```
171 Возвращает MVT::getIntegerVT(DL.getPointerSizeInBits(AS))
```

<a id="sym-1935736"></a>

## llvm::TargetLoweringBase::getScalarShiftAmountTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 176 · prototype

```
MVT llvm::TargetLoweringBase::getScalarShiftAmountTy(const DataLayout &,EVT) const
```

Комментарий исходника

```
EVT is not used in-tree, but is used by out-of-tree target.
A documentation for this function would be nice...
```

<a id="sym-1935737"></a>

## llvm::TargetLoweringBase::getShiftAmountTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 178 · prototype

```
EVT llvm::TargetLoweringBase::getShiftAmountTy(EVT LHSTy,const DataLayout & DL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935738"></a>

## llvm::TargetLoweringBase::getVectorIdxTy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 183 · function

```
MVT llvm::TargetLoweringBase::getVectorIdxTy(const DataLayout & DL) const
```

Возвращает результат getPointerTy с аргументами DL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 183–185

```
184 Возвращает getPointerTy(DL)
```

<a id="sym-1935739"></a>

## llvm::TargetLoweringBase::isSelectExpensive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 188 · function

```
bool llvm::TargetLoweringBase::isSelectExpensive() const
```

AST · строки 188–188

```
188 Возвращает SelectIsExpensive
```

<a id="sym-1935740"></a>

## llvm::TargetLoweringBase::isSelectSupported

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 190 · function

```
bool llvm::TargetLoweringBase::isSelectSupported(SelectSupportKind) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 190–192

```
191 Возвращает true
```

<a id="sym-1935741"></a>

## llvm::TargetLoweringBase::hasMultipleConditionRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 195 · function

```
bool llvm::TargetLoweringBase::hasMultipleConditionRegisters() const
```

AST · строки 195–197

```
196 Возвращает HasMultipleConditionRegisters
```

<a id="sym-1935742"></a>

## llvm::TargetLoweringBase::hasExtractBitsInsn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 200 · function

```
bool llvm::TargetLoweringBase::hasExtractBitsInsn() const
```

AST · строки 200–200

```
200 Возвращает HasExtractBitsInsn
```

<a id="sym-1935743"></a>

## llvm::TargetLoweringBase::getPreferredVectorAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 204 · function

```
TargetLoweringBase::LegalizeTypeAction llvm::TargetLoweringBase::getPreferredVectorAction(EVT VT) const
```

AST · строки 204–210

```
206 Если (VT.getVectorNumElements() == 1)
207   Возвращает TypeScalarizeVector
209 Возвращает TypePromoteInteger
```

<a id="sym-1935744"></a>

## llvm::TargetLoweringBase::shouldExpandBuildVectorWithShuffles

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 222 · function

```
bool llvm::TargetLoweringBase::shouldExpandBuildVectorWithShuffles(EVT,unsigned DefinedValues) const
```

Результат определяет оператор < для левого операнда DefinedValues и правого операнда 3.

AST · строки 222–225

```
224 Возвращает DefinedValues < 3
```

<a id="sym-1935745"></a>

## llvm::TargetLoweringBase::isIntDivCheap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 229 · function

```
bool llvm::TargetLoweringBase::isIntDivCheap() const
```

AST · строки 229–229

```
229 Возвращает IntDivIsCheap
```

<a id="sym-1935746"></a>

## llvm::TargetLoweringBase::isFsqrtCheap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 232 · function

```
bool llvm::TargetLoweringBase::isFsqrtCheap() const
```

AST · строки 232–234

```
233 Возвращает FsqrtIsCheap
```

<a id="sym-1935747"></a>

## llvm::TargetLoweringBase::isSlowDivBypassed

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 237 · function

```
bool llvm::TargetLoweringBase::isSlowDivBypassed() const
```

AST · строки 237–237

```
237 Возвращает !BypassSlowDivWidths.empty()
```

<a id="sym-1935748"></a>

## llvm::TargetLoweringBase::getBypassSlowDivWidths

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 241 · function

```
const DenseMap<unsigned int,unsigned int> & llvm::TargetLoweringBase::getBypassSlowDivWidths() const
```

Границы Ctags · строки 241–243

```
242 Возвращает BypassSlowDivWidths
```

<a id="sym-1935749"></a>

## llvm::TargetLoweringBase::isPow2SDivCheap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 246 · function

```
bool llvm::TargetLoweringBase::isPow2SDivCheap() const
```

AST · строки 246–246

```
246 Возвращает Pow2SDivIsCheap
```

<a id="sym-1935750"></a>

## llvm::TargetLoweringBase::isJumpExpensive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 250 · function

```
bool llvm::TargetLoweringBase::isJumpExpensive() const
```

AST · строки 250–250

```
250 Возвращает JumpIsExpensive
```

<a id="sym-1935751"></a>

## llvm::TargetLoweringBase::isPredictableSelectExpensive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 254 · function

```
bool llvm::TargetLoweringBase::isPredictableSelectExpensive() const
```

AST · строки 254–256

```
255 Возвращает PredictableSelectIsExpensive
```

<a id="sym-1935752"></a>

## llvm::TargetLoweringBase::isLoadBitCastBeneficial

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 265 · function

```
bool llvm::TargetLoweringBase::isLoadBitCastBeneficial(EVT,EVT) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 265–268

```
267 Возвращает true
```

<a id="sym-1935753"></a>

## llvm::TargetLoweringBase::storeOfVectorConstantIsCheap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 273 · function

```
bool llvm::TargetLoweringBase::storeOfVectorConstantIsCheap(EVT MemVT,unsigned NumElem,unsigned AddrSpace) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 273–277

```
276 Возвращает false
```

<a id="sym-1935754"></a>

## llvm::TargetLoweringBase::isCheapToSpeculateCttz

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 280 · function

```
bool llvm::TargetLoweringBase::isCheapToSpeculateCttz() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 280–282

```
281 Возвращает false
```

<a id="sym-1935755"></a>

## llvm::TargetLoweringBase::isCheapToSpeculateCtlz

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 285 · function

```
bool llvm::TargetLoweringBase::isCheapToSpeculateCtlz() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 285–287

```
286 Возвращает false
```

<a id="sym-1935756"></a>

## llvm::TargetLoweringBase::isMaskAndBranchFoldingLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 300 · function

```
bool llvm::TargetLoweringBase::isMaskAndBranchFoldingLegal() const
```

AST · строки 300–302

```
301 Возвращает MaskAndBranchFoldingIsLegal
```

<a id="sym-1935757"></a>

## llvm::TargetLoweringBase::enableExtLdPromotion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 307 · function

```
bool llvm::TargetLoweringBase::enableExtLdPromotion() const
```

AST · строки 307–307

```
307 Возвращает EnableExtLdPromotion
```

<a id="sym-1935758"></a>

## llvm::TargetLoweringBase::canCombineStoreAndExtract

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 312 · function

```
bool llvm::TargetLoweringBase::canCombineStoreAndExtract(Type * VectorTy,Value * Idx,unsigned & Cost) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 312–315

```
314 Возвращает false
```

<a id="sym-1935759"></a>

## llvm::TargetLoweringBase::hasFloatingPointExceptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 318 · function

```
bool llvm::TargetLoweringBase::hasFloatingPointExceptions() const
```

AST · строки 318–320

```
319 Возвращает HasFloatingPointExceptions
```

<a id="sym-1935760"></a>

## llvm::TargetLoweringBase::enableAggressiveFMAFusion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 325 · function

```
bool llvm::TargetLoweringBase::enableAggressiveFMAFusion(EVT VT) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 325–327

```
326 Возвращает false
```

<a id="sym-1935761"></a>

## llvm::TargetLoweringBase::getSetCCResultType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 330 · prototype

```
EVT llvm::TargetLoweringBase::getSetCCResultType(const DataLayout & DL,LLVMContext & Context,EVT VT) const
```

Комментарий исходника

```
Return the ValueType of the result of SETCC operations.
```

<a id="sym-1935762"></a>

## llvm::TargetLoweringBase::getCmpLibcallReturnType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 337 · prototype

```
MVT::SimpleValueType llvm::TargetLoweringBase::getCmpLibcallReturnType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935763"></a>

## llvm::TargetLoweringBase::getBooleanContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 352 · function

```
BooleanContent llvm::TargetLoweringBase::getBooleanContents(bool isVec,bool isFloat) const
```

AST · строки 352–356

```
353 Если (isVec)
354   Возвращает BooleanVectorContents
355 Возвращает isFloat ? BooleanFloatContents : BooleanContents
```

<a id="sym-1935764"></a>

## llvm::TargetLoweringBase::getBooleanContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 358 · function

```
BooleanContent llvm::TargetLoweringBase::getBooleanContents(EVT Type) const
```

AST · строки 358–360

```
359 Возвращает getBooleanContents(Type.isVector(), Type.isFloatingPoint())
```

<a id="sym-1935765"></a>

## llvm::TargetLoweringBase::getSchedulingPreference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 363 · function

```
Sched::Preference llvm::TargetLoweringBase::getSchedulingPreference() const
```

AST · строки 363–365

```
364 Возвращает SchedPreferenceInfo
```

<a id="sym-1935766"></a>

## llvm::TargetLoweringBase::getSchedulingPreference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 370 · function

```
Sched::Preference llvm::TargetLoweringBase::getSchedulingPreference(SDNode *) const
```

AST · строки 370–372

```
371 Возвращает Sched::None
```

<a id="sym-1935767"></a>

## llvm::TargetLoweringBase::getRegClassFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 376 · function

```
const TargetRegisterClass * llvm::TargetLoweringBase::getRegClassFor(MVT VT) const
```

AST · строки 376–380

```
377 Объявляет — const TargetRegisterClass *RC = RegClassForVT[VT.SimpleTy];
378 Вызывает assert(RC && "This value type is not natively supported!")
379 Возвращает RC
```

<a id="sym-1935768"></a>

## llvm::TargetLoweringBase::getRepRegClassFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 389 · function

```
const TargetRegisterClass * llvm::TargetLoweringBase::getRepRegClassFor(MVT VT) const
```

AST · строки 389–392

```
390 Объявляет — const TargetRegisterClass *RC = RepRegClassForVT[VT.SimpleTy];
391 Возвращает RC
```

<a id="sym-1935769"></a>

## llvm::TargetLoweringBase::getRepRegClassCostFor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 396 · function

```
uint8_t llvm::TargetLoweringBase::getRepRegClassCostFor(MVT VT) const
```

Возвращает результат индексирования RepRegClassCostForVT значением VT.SimpleTy. Проверка допустимости индекса внутри оператора [] зависит от типа RepRegClassCostForVT.

AST · строки 396–398

```
397 Возвращает RepRegClassCostForVT[VT.SimpleTy]
```

<a id="sym-1935770"></a>

## llvm::TargetLoweringBase::isTypeLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 403 · function

```
bool llvm::TargetLoweringBase::isTypeLegal(EVT VT) const
```

AST · строки 403–407

```
404 Вызывает assert(!VT.isSimple() || (unsigned)VT.getSimpleVT().SimpleTy < array_lengthof(RegClassForVT))
406 Возвращает VT.isSimple() && RegClassForVT[VT.getSimpleVT().SimpleTy] != nullptr
```

<a id="sym-1935771"></a>

## llvm::TargetLoweringBase::ValueTypeActionImpl::ValueTypeActionImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 415 · function

```
llvm::TargetLoweringBase::ValueTypeActionImpl::ValueTypeActionImpl()
```

AST · строки 415–417

```
416 Вызывает std::fill(std::begin(ValueTypeActions), std::end(ValueTypeActions), 0)
```

<a id="sym-1935772"></a>

## llvm::TargetLoweringBase::ValueTypeActionImpl::getTypeAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 419 · function

```
LegalizeTypeAction llvm::TargetLoweringBase::ValueTypeActionImpl::getTypeAction(MVT VT) const
```

AST · строки 419–421

```
420 Возвращает (LegalizeTypeAction)ValueTypeActions[VT.SimpleTy]
```

<a id="sym-1935773"></a>

## llvm::TargetLoweringBase::ValueTypeActionImpl::setTypeAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 423 · function

```
void llvm::TargetLoweringBase::ValueTypeActionImpl::setTypeAction(MVT VT,LegalizeTypeAction Action)
```

AST · строки 423–426

```
424 Объявляет — unsigned I = VT.SimpleTy;
425 Записывает в ValueTypeActions[I] значение Action
```

<a id="sym-1935774"></a>

## llvm::TargetLoweringBase::getValueTypeActions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 429 · function

```
const ValueTypeActionImpl & llvm::TargetLoweringBase::getValueTypeActions() const
```

Границы Ctags · строки 429–431

```
430 Возвращает ValueTypeActions
```

<a id="sym-1935775"></a>

## llvm::TargetLoweringBase::getTypeAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 437 · function

```
LegalizeTypeAction llvm::TargetLoweringBase::getTypeAction(LLVMContext & Context,EVT VT) const
```

AST · строки 437–439

```
438 Возвращает getTypeConversion(Context, VT).first
```

<a id="sym-1935776"></a>

## llvm::TargetLoweringBase::getTypeAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 440 · function

```
LegalizeTypeAction llvm::TargetLoweringBase::getTypeAction(MVT VT) const
```

Возвращает результат ValueTypeActions.getTypeAction с аргументами VT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 440–442

```
441 Возвращает ValueTypeActions.getTypeAction(VT)
```

<a id="sym-1935777"></a>

## llvm::TargetLoweringBase::getTypeToTransformTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 450 · function

```
EVT llvm::TargetLoweringBase::getTypeToTransformTo(LLVMContext & Context,EVT VT) const
```

AST · строки 450–452

```
451 Возвращает getTypeConversion(Context, VT).second
```

<a id="sym-1935778"></a>

## llvm::TargetLoweringBase::getTypeToExpandTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 458 · function

```
EVT llvm::TargetLoweringBase::getTypeToExpandTo(LLVMContext & Context,EVT VT) const
```

AST · строки 458–471

```
459 Вызывает assert(!VT.isVector())
460 Цикл с условием — while (true)
461   Выбор ветви — switch (getTypeAction(Context, VT))
462     Ветка TypeLegal
463       Возвращает VT
464     Ветка TypeExpandInteger
465       Записывает в VT значение getTypeToTransformTo(Context, VT)
466       Выходит из ближайшего цикла или switch — break;
467     Ветка default
468       Вызывает llvm_unreachable("Type is not legal nor is it to be expanded!")
```

<a id="sym-1935779"></a>

## llvm::TargetLoweringBase::getVectorTypeBreakdown

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 481 · prototype

```
unsigned llvm::TargetLoweringBase::getVectorTypeBreakdown(LLVMContext & Context,EVT VT,EVT & IntermediateVT,unsigned & NumIntermediates,MVT & RegisterVT) const
```

Комментарий исходника

```
Vector types are broken down into some number of legal first class types.
For example, EVT::v8f32 maps to 2 EVT::v4f32 with Altivec or SSE1, or 8
promoted EVT::f64 values with the X86 FP stack.  Similarly, EVT::v2i64
turns into 4 EVT::i32 values with both PPC and X86.

This method returns the number of registers needed, and the VT for each
register.  It also returns the VT and quantity of the intermediate values
before they are promoted/expanded.
```

<a id="sym-1935780"></a>

## llvm::TargetLoweringBase::IntrinsicInfo::IntrinsicInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 498 · function

```
llvm::TargetLoweringBase::IntrinsicInfo::IntrinsicInfo()
```

AST · строки 498–499

```
498 Инициализирует — : opc(0), ptrVal(nullptr), offset(0), size(0), align(1), vol(false), readMem(false), writeMem(false)
499 Пустое тело функции.
```

<a id="sym-1935781"></a>

## llvm::TargetLoweringBase::getTgtMemIntrinsic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 506 · function

```
bool llvm::TargetLoweringBase::getTgtMemIntrinsic(IntrinsicInfo &,const CallInst &,unsigned) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 506–509

```
508 Возвращает false
```

<a id="sym-1935782"></a>

## llvm::TargetLoweringBase::isFPImmLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 514 · function

```
bool llvm::TargetLoweringBase::isFPImmLegal(const APFloat &,EVT) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 514–516

```
515 Возвращает false
```

<a id="sym-1935783"></a>

## llvm::TargetLoweringBase::isShuffleMaskLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 522 · function

```
bool llvm::TargetLoweringBase::isShuffleMaskLegal(const SmallVectorImpl<int> &,EVT) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 522–525

```
524 Возвращает true
```

<a id="sym-1935784"></a>

## llvm::TargetLoweringBase::canOpTrap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 531 · prototype

```
bool llvm::TargetLoweringBase::canOpTrap(unsigned Op,EVT VT) const
```

Комментарий исходника

```
Returns true if the operation can trap for the value type.

VT must be a legal type. By default, we optimistically assume most
operations don't trap except for divide and remainder.
```

<a id="sym-1935785"></a>

## llvm::TargetLoweringBase::isVectorClearMaskLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 536 · function

```
bool llvm::TargetLoweringBase::isVectorClearMaskLegal(const SmallVectorImpl<int> &,EVT) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 536–539

```
538 Возвращает false
```

<a id="sym-1935786"></a>

## llvm::TargetLoweringBase::getOperationAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 544 · function

```
LegalizeAction llvm::TargetLoweringBase::getOperationAction(unsigned Op,EVT VT) const
```

AST · строки 544–551

```
545 Если (VT.isExtended())
545   Возвращает Expand
548 Если (Op > array_lengthof(OpActions[0]))
548   Возвращает Custom
549 Объявляет — unsigned I = (unsigned) VT.getSimpleVT().SimpleTy;
550 Возвращает (LegalizeAction)OpActions[I][Op]
```

<a id="sym-1935787"></a>

## llvm::TargetLoweringBase::isOperationLegalOrCustom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 556 · function

```
bool llvm::TargetLoweringBase::isOperationLegalOrCustom(unsigned Op,EVT VT) const
```

AST · строки 556–560

```
557 Возвращает (VT == MVT::Other || isTypeLegal(VT)) && (getOperationAction(Op, VT) == Legal || getOperationAction(Op, VT) == Custom)
```

<a id="sym-1935788"></a>

## llvm::TargetLoweringBase::isOperationLegalOrPromote

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 565 · function

```
bool llvm::TargetLoweringBase::isOperationLegalOrPromote(unsigned Op,EVT VT) const
```

AST · строки 565–569

```
566 Возвращает (VT == MVT::Other || isTypeLegal(VT)) && (getOperationAction(Op, VT) == Legal || getOperationAction(Op, VT) == Promote)
```

<a id="sym-1935789"></a>

## llvm::TargetLoweringBase::isOperationExpand

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 574 · function

```
bool llvm::TargetLoweringBase::isOperationExpand(unsigned Op,EVT VT) const
```

AST · строки 574–576

```
575 Возвращает (!isTypeLegal(VT) || getOperationAction(Op, VT) == Expand)
```

<a id="sym-1935790"></a>

## llvm::TargetLoweringBase::isOperationLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 579 · function

```
bool llvm::TargetLoweringBase::isOperationLegal(unsigned Op,EVT VT) const
```

AST · строки 579–582

```
580 Возвращает (VT == MVT::Other || isTypeLegal(VT)) && getOperationAction(Op, VT) == Legal
```

<a id="sym-1935791"></a>

## llvm::TargetLoweringBase::getLoadExtAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 587 · function

```
LegalizeAction llvm::TargetLoweringBase::getLoadExtAction(unsigned ExtType,EVT ValVT,EVT MemVT) const
```

AST · строки 587–595

```
589 Если (ValVT.isExtended() || MemVT.isExtended())
589   Возвращает Expand
590 Объявляет — unsigned ValI = (unsigned) ValVT.getSimpleVT().SimpleTy;
591 Объявляет — unsigned MemI = (unsigned) MemVT.getSimpleVT().SimpleTy;
592 Вызывает assert(ExtType < ISD::LAST_LOADEXT_TYPE && ValI < MVT::LAST_VALUETYPE && MemI < MVT::LAST_VALUETYPE && "Table isn't big enough!")
594 Возвращает (LegalizeAction)LoadExtActions[ValI][MemI][ExtType]
```

<a id="sym-1935792"></a>

## llvm::TargetLoweringBase::isLoadExtLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 598 · function

```
bool llvm::TargetLoweringBase::isLoadExtLegal(unsigned ExtType,EVT ValVT,EVT MemVT) const
```

AST · строки 598–601

```
599 Возвращает ValVT.isSimple() && MemVT.isSimple() && getLoadExtAction(ExtType, ValVT, MemVT) == Legal
```

<a id="sym-1935793"></a>

## llvm::TargetLoweringBase::isLoadExtLegalOrCustom

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 605 · function

```
bool llvm::TargetLoweringBase::isLoadExtLegalOrCustom(unsigned ExtType,EVT ValVT,EVT MemVT) const
```

AST · строки 605–609

```
606 Возвращает ValVT.isSimple() && MemVT.isSimple() && (getLoadExtAction(ExtType, ValVT, MemVT) == Legal || getLoadExtAction(ExtType, ValVT, MemVT) == Custom)
```

<a id="sym-1935794"></a>

## llvm::TargetLoweringBase::getTruncStoreAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 614 · function

```
LegalizeAction llvm::TargetLoweringBase::getTruncStoreAction(EVT ValVT,EVT MemVT) const
```

AST · строки 614–621

```
615 Если (ValVT.isExtended() || MemVT.isExtended())
615   Возвращает Expand
616 Объявляет — unsigned ValI = (unsigned) ValVT.getSimpleVT().SimpleTy;
617 Объявляет — unsigned MemI = (unsigned) MemVT.getSimpleVT().SimpleTy;
618 Вызывает assert(ValI < MVT::LAST_VALUETYPE && MemI < MVT::LAST_VALUETYPE && "Table isn't big enough!")
620 Возвращает (LegalizeAction)TruncStoreActions[ValI][MemI]
```

<a id="sym-1935795"></a>

## llvm::TargetLoweringBase::isTruncStoreLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 625 · function

```
bool llvm::TargetLoweringBase::isTruncStoreLegal(EVT ValVT,EVT MemVT) const
```

AST · строки 625–628

```
626 Возвращает isTypeLegal(ValVT) && MemVT.isSimple() && getTruncStoreAction(ValVT.getSimpleVT(), MemVT.getSimpleVT()) == Legal
```

<a id="sym-1935796"></a>

## llvm::TargetLoweringBase::getIndexedLoadAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 634 · function

```
LegalizeAction llvm::TargetLoweringBase::getIndexedLoadAction(unsigned IdxMode,MVT VT) const
```

AST · строки 634–639

```
635 Вызывает assert(IdxMode < ISD::LAST_INDEXED_MODE && VT.isValid() && "Table isn't big enough!")
637 Объявляет — unsigned Ty = (unsigned)VT.SimpleTy;
638 Возвращает (LegalizeAction)((IndexedModeActions[Ty][IdxMode] & 0xf0) >> 4)
```

<a id="sym-1935797"></a>

## llvm::TargetLoweringBase::isIndexedLoadLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 642 · function

```
bool llvm::TargetLoweringBase::isIndexedLoadLegal(unsigned IdxMode,EVT VT) const
```

AST · строки 642–646

```
643 Возвращает VT.isSimple() && (getIndexedLoadAction(IdxMode, VT.getSimpleVT()) == Legal || getIndexedLoadAction(IdxMode, VT.getSimpleVT()) == Custom)
```

<a id="sym-1935798"></a>

## llvm::TargetLoweringBase::getIndexedStoreAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 652 · function

```
LegalizeAction llvm::TargetLoweringBase::getIndexedStoreAction(unsigned IdxMode,MVT VT) const
```

AST · строки 652–657

```
653 Вызывает assert(IdxMode < ISD::LAST_INDEXED_MODE && VT.isValid() && "Table isn't big enough!")
655 Объявляет — unsigned Ty = (unsigned)VT.SimpleTy;
656 Возвращает (LegalizeAction)(IndexedModeActions[Ty][IdxMode] & 0x0f)
```

<a id="sym-1935799"></a>

## llvm::TargetLoweringBase::isIndexedStoreLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 660 · function

```
bool llvm::TargetLoweringBase::isIndexedStoreLegal(unsigned IdxMode,EVT VT) const
```

AST · строки 660–664

```
661 Возвращает VT.isSimple() && (getIndexedStoreAction(IdxMode, VT.getSimpleVT()) == Legal || getIndexedStoreAction(IdxMode, VT.getSimpleVT()) == Custom)
```

<a id="sym-1935800"></a>

## llvm::TargetLoweringBase::getCondCodeAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 670 · function

```
LegalizeAction llvm::TargetLoweringBase::getCondCodeAction(ISD::CondCode CC,MVT VT) const
```

AST · строки 670–680

```
671 Вызывает assert((unsigned)CC < array_lengthof(CondCodeActions) && ((unsigned)VT.SimpleTy >> 4) < array_lengthof(CondCodeActions[0]) && "Table isn't big enough!")
675 Объявляет — uint32_t Shift = 2 * (VT.SimpleTy & 0xF);
676 Объявляет — uint32_t Value = CondCodeActions[CC][VT.SimpleTy >> 4];
677 Объявляет — LegalizeAction Action = (LegalizeAction) ((Value >> Shift) & 0x3);
678 Вызывает assert(Action != Promote && "Can't promote condition code!")
679 Возвращает Action
```

<a id="sym-1935801"></a>

## llvm::TargetLoweringBase::isCondCodeLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 683 · function

```
bool llvm::TargetLoweringBase::isCondCodeLegal(ISD::CondCode CC,MVT VT) const
```

AST · строки 683–687

```
684 Возвращает getCondCodeAction(CC, VT) == Legal || getCondCodeAction(CC, VT) == Custom
```

<a id="sym-1935802"></a>

## llvm::TargetLoweringBase::getTypeToPromoteTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 692 · function

```
MVT llvm::TargetLoweringBase::getTypeToPromoteTo(unsigned Op,MVT VT) const
```

AST · строки 692–713

```
693 Вызывает assert(getOperationAction(Op, VT) == Promote && "This operation isn't promoted!")
697 Объявляет — std::map<std::pair<unsigned, MVT::SimpleValueType>, MVT::SimpleValueType>::const_iterator PTTI = PromoteToType.find(std::make_pair(Op, VT.SimpleTy));
700 Если (PTTI != PromoteToType.end())
700   Возвращает PTTI->second
702 Вызывает assert((VT.isInteger() || VT.isFloatingPoint()) && "Cannot autopromote this type, add it with AddPromotedToType.")
705 Объявляет — MVT NVT = VT;
706 Тело цикла — do
707   Записывает в NVT значение (MVT::SimpleValueType)(NVT.SimpleTy+1)
708   Вызывает assert(NVT.isInteger() == VT.isInteger() && NVT != MVT::isVoid && "Didn't find type to promote to!")
706 Условие продолжения — (!isTypeLegal(NVT) || getOperationAction(Op, NVT) == Promote)
712 Возвращает NVT
```

<a id="sym-1935803"></a>

## llvm::TargetLoweringBase::getValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 719 · function

```
EVT llvm::TargetLoweringBase::getValueType(const DataLayout & DL,Type * Ty,bool AllowUnknown=false) const
```

AST · строки 719–738

```
722 Если (PointerType *PTy = dyn_cast<PointerType>(Ty))
723   Возвращает getPointerTy(DL, PTy->getAddressSpace())
725 Если (Ty->isVectorTy())
726   Объявляет — VectorType *VTy = cast<VectorType>(Ty);
727   Объявляет — Type *Elm = VTy->getElementType();
729   Если (PointerType *PT = dyn_cast<PointerType>(Elm))
730     Объявляет — EVT PointerTy(getPointerTy(DL, PT->getAddressSpace()));
731     Записывает в Elm значение PointerTy.getTypeForEVT(Ty->getContext())
734   Возвращает EVT::getVectorVT(Ty->getContext(), EVT::getEVT(Elm, false), VTy->getNumElements())
737 Возвращает EVT::getEVT(Ty, AllowUnknown)
```

<a id="sym-1935804"></a>

## llvm::TargetLoweringBase::getSimpleValueType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 741 · function

```
MVT llvm::TargetLoweringBase::getSimpleValueType(const DataLayout & DL,Type * Ty,bool AllowUnknown=false) const
```

AST · строки 741–744

```
743 Возвращает getValueType(DL, Ty, AllowUnknown).getSimpleVT()
```

<a id="sym-1935805"></a>

## llvm::TargetLoweringBase::getByValTypeAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 749 · prototype

```
unsigned llvm::TargetLoweringBase::getByValTypeAlignment(Type * Ty,const DataLayout & DL) const
```

Комментарий исходника

```
Return the desired alignment for ByVal or InAlloca aggregate function
arguments in the caller parameter area.  This is the actual alignment, not
its logarithm.
```

<a id="sym-1935806"></a>

## llvm::TargetLoweringBase::getRegisterType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 752 · function

```
MVT llvm::TargetLoweringBase::getRegisterType(MVT VT) const
```

AST · строки 752–755

```
753 Вызывает assert((unsigned)VT.SimpleTy < array_lengthof(RegisterTypeForVT))
754 Возвращает RegisterTypeForVT[VT.SimpleTy]
```

<a id="sym-1935807"></a>

## llvm::TargetLoweringBase::getRegisterType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 758 · function

```
MVT llvm::TargetLoweringBase::getRegisterType(LLVMContext & Context,EVT VT) const
```

AST · строки 758–776

```
759 Если (VT.isSimple())
760   Вызывает assert((unsigned)VT.getSimpleVT().SimpleTy < array_lengthof(RegisterTypeForVT))
762   Возвращает RegisterTypeForVT[VT.getSimpleVT().SimpleTy]
764 Если (VT.isVector())
765   Объявляет — EVT VT1;
766   Объявляет — MVT RegisterVT;
767   Объявляет — unsigned NumIntermediates;
768   Операция — (void)getVectorTypeBreakdown(Context, VT, VT1, NumIntermediates, RegisterVT)
770   Возвращает RegisterVT
772 Если (VT.isInteger())
773   Возвращает getRegisterType(Context, getTypeToTransformTo(Context, VT))
775 Вызывает llvm_unreachable("Unsupported extended type!")
```

<a id="sym-1935808"></a>

## llvm::TargetLoweringBase::getNumRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 786 · function

```
unsigned llvm::TargetLoweringBase::getNumRegisters(LLVMContext & Context,EVT VT) const
```

AST · строки 786–804

```
787 Если (VT.isSimple())
788   Вызывает assert((unsigned)VT.getSimpleVT().SimpleTy < array_lengthof(NumRegistersForVT))
790   Возвращает NumRegistersForVT[VT.getSimpleVT().SimpleTy]
792 Если (VT.isVector())
793   Объявляет — EVT VT1;
794   Объявляет — MVT VT2;
795   Объявляет — unsigned NumIntermediates;
796   Возвращает getVectorTypeBreakdown(Context, VT, VT1, NumIntermediates, VT2)
798 Если (VT.isInteger())
799   Объявляет — unsigned BitWidth = VT.getSizeInBits();
800   Объявляет — unsigned RegWidth = getRegisterType(Context, VT).getSizeInBits();
801   Возвращает (BitWidth + RegWidth - 1) / RegWidth
803 Вызывает llvm_unreachable("Unsupported extended type!")
```

<a id="sym-1935809"></a>

## llvm::TargetLoweringBase::ShouldShrinkFPConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 809 · function

```
bool llvm::TargetLoweringBase::ShouldShrinkFPConstant(EVT) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 809–809

```
809 Возвращает true
```

<a id="sym-1935810"></a>

## llvm::TargetLoweringBase::shouldReduceLoadWidth

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 815 · function

```
bool llvm::TargetLoweringBase::shouldReduceLoadWidth(SDNode * Load,ISD::LoadExtType ExtTy,EVT NewVT) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 815–819

```
818 Возвращает true
```

<a id="sym-1935811"></a>

## llvm::TargetLoweringBase::hasBigEndianPartOrdering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 824 · function

```
bool llvm::TargetLoweringBase::hasBigEndianPartOrdering(EVT VT,const DataLayout & DL) const
```

AST · строки 824–826

```
825 Возвращает DL.isBigEndian() || VT == MVT::ppcf128
```

<a id="sym-1935812"></a>

## llvm::TargetLoweringBase::hasTargetDAGCombine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 830 · function

```
bool llvm::TargetLoweringBase::hasTargetDAGCombine(ISD::NodeType NT) const
```

AST · строки 830–833

```
831 Вызывает assert(unsigned(NT >> 3) < array_lengthof(TargetDAGCombineArray))
832 Возвращает TargetDAGCombineArray[NT >> 3] & (1 << (NT&7))
```

<a id="sym-1935813"></a>

## llvm::TargetLoweringBase::getMaxStoresPerMemset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 841 · function

```
unsigned llvm::TargetLoweringBase::getMaxStoresPerMemset(bool OptSize) const
```

Выбирает возвращаемое выражение по условию OptSize. При истинном условии вычисляется MaxStoresPerMemsetOptSize, при ложном — MaxStoresPerMemset.

AST · строки 841–843

```
842 Возвращает OptSize ? MaxStoresPerMemsetOptSize : MaxStoresPerMemset
```

<a id="sym-1935814"></a>

## llvm::TargetLoweringBase::getMaxStoresPerMemcpy

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 851 · function

```
unsigned llvm::TargetLoweringBase::getMaxStoresPerMemcpy(bool OptSize) const
```

Выбирает возвращаемое выражение по условию OptSize. При истинном условии вычисляется MaxStoresPerMemcpyOptSize, при ложном — MaxStoresPerMemcpy.

AST · строки 851–853

```
852 Возвращает OptSize ? MaxStoresPerMemcpyOptSize : MaxStoresPerMemcpy
```

<a id="sym-1935815"></a>

## llvm::TargetLoweringBase::getMaxStoresPerMemmove

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 861 · function

```
unsigned llvm::TargetLoweringBase::getMaxStoresPerMemmove(bool OptSize) const
```

Выбирает возвращаемое выражение по условию OptSize. При истинном условии вычисляется MaxStoresPerMemmoveOptSize, при ложном — MaxStoresPerMemmove.

AST · строки 861–863

```
862 Возвращает OptSize ? MaxStoresPerMemmoveOptSize : MaxStoresPerMemmove
```

<a id="sym-1935816"></a>

## llvm::TargetLoweringBase::allowsMisalignedMemoryAccesses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 874 · function

```
bool llvm::TargetLoweringBase::allowsMisalignedMemoryAccesses(EVT,unsigned AddrSpace=0,unsigned Align=1,bool * =nullptr) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 874–879

```
878 Возвращает false
```

<a id="sym-1935817"></a>

## llvm::TargetLoweringBase::getOptimalMemOpType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 892 · function

```
EVT llvm::TargetLoweringBase::getOptimalMemOpType(uint64_t,unsigned,unsigned,bool,bool,bool,MachineFunction &) const
```

AST · строки 892–899

```
898 Возвращает MVT::Other
```

<a id="sym-1935818"></a>

## llvm::TargetLoweringBase::isSafeMemOpType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 908 · function

```
bool llvm::TargetLoweringBase::isSafeMemOpType(MVT) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 908–908

```
908 Возвращает true
```

<a id="sym-1935819"></a>

## llvm::TargetLoweringBase::usesUnderscoreSetJmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 911 · function

```
bool llvm::TargetLoweringBase::usesUnderscoreSetJmp() const
```

AST · строки 911–913

```
912 Возвращает UseUnderscoreSetJmp
```

<a id="sym-1935820"></a>

## llvm::TargetLoweringBase::usesUnderscoreLongJmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 916 · function

```
bool llvm::TargetLoweringBase::usesUnderscoreLongJmp() const
```

AST · строки 916–918

```
917 Возвращает UseUnderscoreLongJmp
```

<a id="sym-1935821"></a>

## llvm::TargetLoweringBase::getMinimumJumpTableEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 922 · function

```
int llvm::TargetLoweringBase::getMinimumJumpTableEntries() const
```

AST · строки 922–924

```
923 Возвращает MinimumJumpTableEntries
```

<a id="sym-1935822"></a>

## llvm::TargetLoweringBase::getStackPointerRegisterToSaveRestore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 928 · function

```
unsigned llvm::TargetLoweringBase::getStackPointerRegisterToSaveRestore() const
```

AST · строки 928–930

```
929 Возвращает StackPointerRegisterToSaveRestore
```

<a id="sym-1935823"></a>

## llvm::TargetLoweringBase::getExceptionPointerRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 934 · function

```
unsigned llvm::TargetLoweringBase::getExceptionPointerRegister() const
```

AST · строки 934–936

```
935 Возвращает ExceptionPointerRegister
```

<a id="sym-1935824"></a>

## llvm::TargetLoweringBase::getExceptionSelectorRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 940 · function

```
unsigned llvm::TargetLoweringBase::getExceptionSelectorRegister() const
```

AST · строки 940–942

```
941 Возвращает ExceptionSelectorRegister
```

<a id="sym-1935825"></a>

## llvm::TargetLoweringBase::getJumpBufSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 946 · function

```
unsigned llvm::TargetLoweringBase::getJumpBufSize() const
```

AST · строки 946–948

```
947 Возвращает JumpBufSize
```

<a id="sym-1935826"></a>

## llvm::TargetLoweringBase::getJumpBufAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 952 · function

```
unsigned llvm::TargetLoweringBase::getJumpBufAlignment() const
```

AST · строки 952–954

```
953 Возвращает JumpBufAlignment
```

<a id="sym-1935827"></a>

## llvm::TargetLoweringBase::getMinStackArgumentAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 957 · function

```
unsigned llvm::TargetLoweringBase::getMinStackArgumentAlignment() const
```

AST · строки 957–959

```
958 Возвращает MinStackArgumentAlignment
```

<a id="sym-1935828"></a>

## llvm::TargetLoweringBase::getMinFunctionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 962 · function

```
unsigned llvm::TargetLoweringBase::getMinFunctionAlignment() const
```

AST · строки 962–964

```
963 Возвращает MinFunctionAlignment
```

<a id="sym-1935829"></a>

## llvm::TargetLoweringBase::getPrefFunctionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 967 · function

```
unsigned llvm::TargetLoweringBase::getPrefFunctionAlignment() const
```

AST · строки 967–969

```
968 Возвращает PrefFunctionAlignment
```

<a id="sym-1935830"></a>

## llvm::TargetLoweringBase::getPrefLoopAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 972 · function

```
unsigned llvm::TargetLoweringBase::getPrefLoopAlignment(MachineLoop * ML=nullptr) const
```

AST · строки 972–974

```
973 Возвращает PrefLoopAlignment
```

<a id="sym-1935831"></a>

## llvm::TargetLoweringBase::getInsertFencesForAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 978 · function

```
bool llvm::TargetLoweringBase::getInsertFencesForAtomic() const
```

AST · строки 978–980

```
979 Возвращает InsertFencesForAtomic
```

<a id="sym-1935832"></a>

## llvm::TargetLoweringBase::getStackCookieLocation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 985 · function

```
bool llvm::TargetLoweringBase::getStackCookieLocation(unsigned &,unsigned &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 985–988

```
987 Возвращает false
```

<a id="sym-1935833"></a>

## llvm::TargetLoweringBase::isNoopAddrSpaceCast

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 991 · function

```
bool llvm::TargetLoweringBase::isNoopAddrSpaceCast(unsigned SrcAS,unsigned DestAS) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 991–993

```
992 Возвращает false
```

<a id="sym-1935834"></a>

## llvm::TargetLoweringBase::shouldAlignPointerArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 999 · function

```
bool llvm::TargetLoweringBase::shouldAlignPointerArgs(CallInst *,unsigned &,unsigned &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 999–1002

```
1001 Возвращает false
```

<a id="sym-1935835"></a>

## llvm::TargetLoweringBase::InstructionOpcodeToISD

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1009 · prototype

```
int llvm::TargetLoweringBase::InstructionOpcodeToISD(unsigned Opcode) const
```

Комментарий исходника

```
Get the ISD node that corresponds to the Instruction class opcode.
```

<a id="sym-1935836"></a>

## llvm::TargetLoweringBase::getTypeLegalizationCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1012 · prototype

```
std::pair<unsigned,MVT> llvm::TargetLoweringBase::getTypeLegalizationCost(const DataLayout & DL,Type * Ty) const
```

Комментарий исходника

```
Estimate the cost of type-legalization and the legalized type.
```

<a id="sym-1935837"></a>

## llvm::TargetLoweringBase::hasLoadLinkedStoreConditional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1023 · function

```
bool llvm::TargetLoweringBase::hasLoadLinkedStoreConditional() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1023–1023

```
1023 Возвращает false
```

<a id="sym-1935838"></a>

## llvm::TargetLoweringBase::emitLoadLinked

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1029 · function

```
Value * llvm::TargetLoweringBase::emitLoadLinked(IRBuilder<> & Builder,Value * Addr,AtomicOrdering Ord) const
```

Передаёт управление llvm_unreachable с аргументами "Load linked unimplemented on this target". Сам вызов записан как отдельная инструкция.

AST · строки 1029–1032

```
1031 Вызывает llvm_unreachable("Load linked unimplemented on this target")
```

<a id="sym-1935839"></a>

## llvm::TargetLoweringBase::emitStoreConditional

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1036 · function

```
Value * llvm::TargetLoweringBase::emitStoreConditional(IRBuilder<> & Builder,Value * Val,Value * Addr,AtomicOrdering Ord) const
```

Передаёт управление llvm_unreachable с аргументами "Store conditional unimplemented on this target". Сам вызов записан как отдельная инструкция.

AST · строки 1036–1039

```
1038 Вызывает llvm_unreachable("Store conditional unimplemented on this target")
```

<a id="sym-1935840"></a>

## llvm::TargetLoweringBase::emitLeadingFence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1071 · function

```
Instruction * llvm::TargetLoweringBase::emitLeadingFence(IRBuilder<> & Builder,AtomicOrdering Ord,bool IsStore,bool IsLoad) const
```

AST · строки 1071–1081

```
1074 Если (!getInsertFencesForAtomic())
1075   Возвращает nullptr
1077 Если (isAtLeastRelease(Ord) && IsStore)
1078   Возвращает Builder.CreateFence(Ord)
1079 Иначе
1080   Возвращает nullptr
```

<a id="sym-1935841"></a>

## llvm::TargetLoweringBase::emitTrailingFence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1083 · function

```
Instruction * llvm::TargetLoweringBase::emitTrailingFence(IRBuilder<> & Builder,AtomicOrdering Ord,bool IsStore,bool IsLoad) const
```

AST · строки 1083–1093

```
1086 Если (!getInsertFencesForAtomic())
1087   Возвращает nullptr
1089 Если (isAtLeastAcquire(Ord))
1090   Возвращает Builder.CreateFence(Ord)
1091 Иначе
1092   Возвращает nullptr
```

<a id="sym-1935842"></a>

## llvm::TargetLoweringBase::shouldExpandAtomicStoreInIR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1098 · function

```
bool llvm::TargetLoweringBase::shouldExpandAtomicStoreInIR(StoreInst * SI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1098–1100

```
1099 Возвращает false
```

<a id="sym-1935843"></a>

## llvm::TargetLoweringBase::shouldSignExtendTypeInLibCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1103 · function

```
bool llvm::TargetLoweringBase::shouldSignExtendTypeInLibCall(EVT Type,bool IsSigned) const
```

AST · строки 1103–1105

```
1104 Возвращает IsSigned
```

<a id="sym-1935844"></a>

## llvm::TargetLoweringBase::shouldExpandAtomicLoadInIR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1110 · function

```
bool llvm::TargetLoweringBase::shouldExpandAtomicLoadInIR(LoadInst * LI) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1110–1110

```
1110 Возвращает false
```

<a id="sym-1935845"></a>

## llvm::TargetLoweringBase::shouldExpandAtomicRMWInIR

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1115 · function

```
AtomicRMWExpansionKind llvm::TargetLoweringBase::shouldExpandAtomicRMWInIR(AtomicRMWInst *) const
```

AST · строки 1115–1117

```
1116 Возвращает AtomicRMWExpansionKind::None
```

<a id="sym-1935846"></a>

## llvm::TargetLoweringBase::lowerIdempotentRMWIntoFencedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1131 · function

```
LoadInst * llvm::TargetLoweringBase::lowerIdempotentRMWIntoFencedLoad(AtomicRMWInst * RMWI) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 1131–1133

```
1132 Возвращает nullptr
```

<a id="sym-1935847"></a>

## llvm::TargetLoweringBase::shouldNormalizeToSelectSequence

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1140 · function

```
bool llvm::TargetLoweringBase::shouldNormalizeToSelectSequence(LLVMContext & Context,EVT VT) const
```

AST · строки 1140–1151

```
1144 Если (hasMultipleConditionRegisters())
1145   Возвращает false
1148 Объявляет — LegalizeTypeAction Action = getTypeAction(Context, VT);
1149 Возвращает Action != TypeExpandInteger && Action != TypeExpandFloat && Action != TypeSplitVector
```

<a id="sym-1935848"></a>

## llvm::TargetLoweringBase::setBooleanContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1160 · function

```
void llvm::TargetLoweringBase::setBooleanContents(BooleanContent Ty)
```

AST · строки 1160–1163

```
1161 Записывает в BooleanContents значение Ty
1162 Записывает в BooleanFloatContents значение Ty
```

<a id="sym-1935849"></a>

## llvm::TargetLoweringBase::setBooleanContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1167 · function

```
void llvm::TargetLoweringBase::setBooleanContents(BooleanContent IntTy,BooleanContent FloatTy)
```

AST · строки 1167–1170

```
1168 Записывает в BooleanContents значение IntTy
1169 Записывает в BooleanFloatContents значение FloatTy
```

<a id="sym-1935850"></a>

## llvm::TargetLoweringBase::setBooleanVectorContents

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1174 · function

```
void llvm::TargetLoweringBase::setBooleanVectorContents(BooleanContent Ty)
```

Выполняет присваивание BooleanVectorContents из Ty. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1174–1176

```
1175 Записывает в BooleanVectorContents значение Ty
```

<a id="sym-1935851"></a>

## llvm::TargetLoweringBase::setSchedulingPreference

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1179 · function

```
void llvm::TargetLoweringBase::setSchedulingPreference(Sched::Preference Pref)
```

Выполняет присваивание SchedPreferenceInfo из Pref. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1179–1181

```
1180 Записывает в SchedPreferenceInfo значение Pref
```

<a id="sym-1935852"></a>

## llvm::TargetLoweringBase::setUseUnderscoreSetJmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1185 · function

```
void llvm::TargetLoweringBase::setUseUnderscoreSetJmp(bool Val)
```

Выполняет присваивание UseUnderscoreSetJmp из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1185–1187

```
1186 Записывает в UseUnderscoreSetJmp значение Val
```

<a id="sym-1935853"></a>

## llvm::TargetLoweringBase::setUseUnderscoreLongJmp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1191 · function

```
void llvm::TargetLoweringBase::setUseUnderscoreLongJmp(bool Val)
```

Выполняет присваивание UseUnderscoreLongJmp из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1191–1193

```
1192 Записывает в UseUnderscoreLongJmp значение Val
```

<a id="sym-1935854"></a>

## llvm::TargetLoweringBase::setMinimumJumpTableEntries

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1197 · function

```
void llvm::TargetLoweringBase::setMinimumJumpTableEntries(int Val)
```

Выполняет присваивание MinimumJumpTableEntries из Val. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1197–1199

```
1198 Записывает в MinimumJumpTableEntries значение Val
```

<a id="sym-1935855"></a>

## llvm::TargetLoweringBase::setStackPointerRegisterToSaveRestore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1203 · function

```
void llvm::TargetLoweringBase::setStackPointerRegisterToSaveRestore(unsigned R)
```

Выполняет присваивание StackPointerRegisterToSaveRestore из R. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1203–1205

```
1204 Записывает в StackPointerRegisterToSaveRestore значение R
```

<a id="sym-1935856"></a>

## llvm::TargetLoweringBase::setExceptionPointerRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1209 · function

```
void llvm::TargetLoweringBase::setExceptionPointerRegister(unsigned R)
```

Выполняет присваивание ExceptionPointerRegister из R. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1209–1211

```
1210 Записывает в ExceptionPointerRegister значение R
```

<a id="sym-1935857"></a>

## llvm::TargetLoweringBase::setExceptionSelectorRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1215 · function

```
void llvm::TargetLoweringBase::setExceptionSelectorRegister(unsigned R)
```

Выполняет присваивание ExceptionSelectorRegister из R. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1215–1217

```
1216 Записывает в ExceptionSelectorRegister значение R
```

<a id="sym-1935858"></a>

## llvm::TargetLoweringBase::setSelectIsExpensive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1221 · function

```
void llvm::TargetLoweringBase::setSelectIsExpensive(bool isExpensive=true)
```

Выполняет присваивание SelectIsExpensive из isExpensive. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1221–1223

```
1222 Записывает в SelectIsExpensive значение isExpensive
```

<a id="sym-1935859"></a>

## llvm::TargetLoweringBase::setHasMultipleConditionRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1230 · function

```
void llvm::TargetLoweringBase::setHasMultipleConditionRegisters(bool hasManyRegs=true)
```

Выполняет присваивание HasMultipleConditionRegisters из hasManyRegs. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1230–1232

```
1231 Записывает в HasMultipleConditionRegisters значение hasManyRegs
```

<a id="sym-1935860"></a>

## llvm::TargetLoweringBase::setHasExtractBitsInsn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1238 · function

```
void llvm::TargetLoweringBase::setHasExtractBitsInsn(bool hasExtractInsn=true)
```

Выполняет присваивание HasExtractBitsInsn из hasExtractInsn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1238–1240

```
1239 Записывает в HasExtractBitsInsn значение hasExtractInsn
```

<a id="sym-1935861"></a>

## llvm::TargetLoweringBase::setJumpIsExpensive

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1245 · prototype

```
void llvm::TargetLoweringBase::setJumpIsExpensive(bool isExpensive=true)
```

Комментарий исходника

```
Tells the code generator not to expand logic operations on comparison
predicates into separate sequences that increase the amount of flow
control.
```

<a id="sym-1935862"></a>

## llvm::TargetLoweringBase::setIntDivIsCheap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1250 · function

```
void llvm::TargetLoweringBase::setIntDivIsCheap(bool isCheap=true)
```

Выполняет присваивание IntDivIsCheap из isCheap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1250–1250

```
1250 Записывает в IntDivIsCheap значение isCheap
```

<a id="sym-1935863"></a>

## llvm::TargetLoweringBase::setFsqrtIsCheap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1254 · function

```
void llvm::TargetLoweringBase::setFsqrtIsCheap(bool isCheap=true)
```

Выполняет присваивание FsqrtIsCheap из isCheap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1254–1254

```
1254 Записывает в FsqrtIsCheap значение isCheap
```

<a id="sym-1935864"></a>

## llvm::TargetLoweringBase::setHasFloatingPointExceptions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1258 · function

```
void llvm::TargetLoweringBase::setHasFloatingPointExceptions(bool FPExceptions=true)
```

Выполняет присваивание HasFloatingPointExceptions из FPExceptions. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1258–1260

```
1259 Записывает в HasFloatingPointExceptions значение FPExceptions
```

<a id="sym-1935865"></a>

## llvm::TargetLoweringBase::addBypassSlowDiv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1263 · function

```
void llvm::TargetLoweringBase::addBypassSlowDiv(unsigned int SlowBitWidth,unsigned int FastBitWidth)
```

AST · строки 1263–1265

```
1264 Записывает в BypassSlowDivWidths[SlowBitWidth] значение FastBitWidth
```

<a id="sym-1935866"></a>

## llvm::TargetLoweringBase::setPow2SDivIsCheap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1269 · function

```
void llvm::TargetLoweringBase::setPow2SDivIsCheap(bool isCheap=true)
```

Выполняет присваивание Pow2SDivIsCheap из isCheap. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1269–1269

```
1269 Записывает в Pow2SDivIsCheap значение isCheap
```

<a id="sym-1935867"></a>

## llvm::TargetLoweringBase::addRegisterClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1274 · function

```
void llvm::TargetLoweringBase::addRegisterClass(MVT VT,const TargetRegisterClass * RC)
```

AST · строки 1274–1278

```
1275 Вызывает assert((unsigned)VT.SimpleTy < array_lengthof(RegClassForVT))
1276 Вызывает AvailableRegClasses.push_back(std::make_pair(VT, RC))
1277 Записывает в RegClassForVT[VT.SimpleTy] значение RC
```

<a id="sym-1935868"></a>

## llvm::TargetLoweringBase::clearRegisterClasses

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1281 · function

```
void llvm::TargetLoweringBase::clearRegisterClasses()
```

AST · строки 1281–1285

```
1282 Вызывает memset(RegClassForVT, 0,MVT::LAST_VALUETYPE * sizeof(TargetRegisterClass*))
1284 Вызывает AvailableRegClasses.clear()
```

<a id="sym-1935869"></a>

## llvm::TargetLoweringBase::clearOperationActions

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1288 · function

```
void llvm::TargetLoweringBase::clearOperationActions()
```

AST · строки 1288–1289

```
1288 Пустое тело функции.
```

<a id="sym-1935870"></a>

## llvm::TargetLoweringBase::findRepresentativeClass

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1294 · prototype

```
std::pair<const TargetRegisterClass *,uint8_t> llvm::TargetLoweringBase::findRepresentativeClass(const TargetRegisterInfo * TRI,MVT VT) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935871"></a>

## llvm::TargetLoweringBase::computeRegisterProperties

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1298 · prototype

```
void llvm::TargetLoweringBase::computeRegisterProperties(const TargetRegisterInfo * TRI)
```

Комментарий исходника

```
Once all of the register classes are added, this allows us to compute
derived properties we expose.
```

<a id="sym-1935872"></a>

## llvm::TargetLoweringBase::setOperationAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1302 · function

```
void llvm::TargetLoweringBase::setOperationAction(unsigned Op,MVT VT,LegalizeAction Action)
```

AST · строки 1302–1306

```
1304 Вызывает assert(Op < array_lengthof(OpActions[0]) && "Table isn't big enough!")
1305 Записывает в OpActions[(unsigned)VT.SimpleTy][Op] значение (uint8_t)Action
```

<a id="sym-1935873"></a>

## llvm::TargetLoweringBase::setLoadExtAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1310 · function

```
void llvm::TargetLoweringBase::setLoadExtAction(unsigned ExtType,MVT ValVT,MVT MemVT,LegalizeAction Action)
```

AST · строки 1310–1315

```
1312 Вызывает assert(ExtType < ISD::LAST_LOADEXT_TYPE && ValVT.isValid() && MemVT.isValid() && "Table isn't big enough!")
1314 Записывает в LoadExtActions[ValVT.SimpleTy][MemVT.SimpleTy][ExtType] значение (uint8_t)Action
```

<a id="sym-1935874"></a>

## llvm::TargetLoweringBase::setTruncStoreAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1319 · function

```
void llvm::TargetLoweringBase::setTruncStoreAction(MVT ValVT,MVT MemVT,LegalizeAction Action)
```

AST · строки 1319–1323

```
1321 Вызывает assert(ValVT.isValid() && MemVT.isValid() && "Table isn't big enough!")
1322 Записывает в TruncStoreActions[ValVT.SimpleTy][MemVT.SimpleTy] значение (uint8_t)Action
```

<a id="sym-1935875"></a>

## llvm::TargetLoweringBase::setIndexedLoadAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1330 · function

```
void llvm::TargetLoweringBase::setIndexedLoadAction(unsigned IdxMode,MVT VT,LegalizeAction Action)
```

AST · строки 1330–1337

```
1332 Вызывает assert(VT.isValid() && IdxMode < ISD::LAST_INDEXED_MODE && (unsigned)Action < 0xf && "Table isn't big enough!")
1335 Обновляет IndexedModeActions[(unsigned)VT.SimpleTy][IdxMode] операцией &= с ~0xf0
1336 Обновляет IndexedModeActions[(unsigned)VT.SimpleTy][IdxMode] операцией |= с ((uint8_t)Action) <<4
```

<a id="sym-1935876"></a>

## llvm::TargetLoweringBase::setIndexedStoreAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1344 · function

```
void llvm::TargetLoweringBase::setIndexedStoreAction(unsigned IdxMode,MVT VT,LegalizeAction Action)
```

AST · строки 1344–1351

```
1346 Вызывает assert(VT.isValid() && IdxMode < ISD::LAST_INDEXED_MODE && (unsigned)Action < 0xf && "Table isn't big enough!")
1349 Обновляет IndexedModeActions[(unsigned)VT.SimpleTy][IdxMode] операцией &= с ~0x0f
1350 Обновляет IndexedModeActions[(unsigned)VT.SimpleTy][IdxMode] операцией |= с ((uint8_t)Action)
```

<a id="sym-1935877"></a>

## llvm::TargetLoweringBase::setCondCodeAction

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1355 · function

```
void llvm::TargetLoweringBase::setCondCodeAction(ISD::CondCode CC,MVT VT,LegalizeAction Action)
```

AST · строки 1355–1365

```
1357 Вызывает assert(VT.isValid() && (unsigned)CC < array_lengthof(CondCodeActions) && "Table isn't big enough!")
1362 Объявляет — uint32_t Shift = 2 * (VT.SimpleTy & 0xF);
1363 Обновляет CondCodeActions[CC][VT.SimpleTy >> 4] операцией &= с ~((uint32_t)0x3 << Shift)
1364 Обновляет CondCodeActions[CC][VT.SimpleTy >> 4] операцией |= с (uint32_t)Action << Shift
```

<a id="sym-1935878"></a>

## llvm::TargetLoweringBase::AddPromotedToType

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1371 · function

```
void llvm::TargetLoweringBase::AddPromotedToType(unsigned Opc,MVT OrigVT,MVT DestVT)
```

AST · строки 1371–1373

```
1372 Записывает в PromoteToType[std::make_pair(Opc, OrigVT.SimpleTy)] значение DestVT.SimpleTy
```

<a id="sym-1935879"></a>

## llvm::TargetLoweringBase::setTargetDAGCombine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1378 · function

```
void llvm::TargetLoweringBase::setTargetDAGCombine(ISD::NodeType NT)
```

AST · строки 1378–1381

```
1379 Вызывает assert(unsigned(NT >> 3) < array_lengthof(TargetDAGCombineArray))
1380 Обновляет TargetDAGCombineArray[NT >> 3] операцией |= с 1 << (NT&7)
```

<a id="sym-1935880"></a>

## llvm::TargetLoweringBase::setJumpBufSize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1384 · function

```
void llvm::TargetLoweringBase::setJumpBufSize(unsigned Size)
```

Выполняет присваивание JumpBufSize из Size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1384–1386

```
1385 Записывает в JumpBufSize значение Size
```

<a id="sym-1935881"></a>

## llvm::TargetLoweringBase::setJumpBufAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1390 · function

```
void llvm::TargetLoweringBase::setJumpBufAlignment(unsigned Align)
```

Выполняет присваивание JumpBufAlignment из Align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1390–1392

```
1391 Записывает в JumpBufAlignment значение Align
```

<a id="sym-1935882"></a>

## llvm::TargetLoweringBase::setMinFunctionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1395 · function

```
void llvm::TargetLoweringBase::setMinFunctionAlignment(unsigned Align)
```

Выполняет присваивание MinFunctionAlignment из Align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1395–1397

```
1396 Записывает в MinFunctionAlignment значение Align
```

<a id="sym-1935883"></a>

## llvm::TargetLoweringBase::setPrefFunctionAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1402 · function

```
void llvm::TargetLoweringBase::setPrefFunctionAlignment(unsigned Align)
```

Выполняет присваивание PrefFunctionAlignment из Align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1402–1404

```
1403 Записывает в PrefFunctionAlignment значение Align
```

<a id="sym-1935884"></a>

## llvm::TargetLoweringBase::setPrefLoopAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1410 · function

```
void llvm::TargetLoweringBase::setPrefLoopAlignment(unsigned Align)
```

Выполняет присваивание PrefLoopAlignment из Align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1410–1412

```
1411 Записывает в PrefLoopAlignment значение Align
```

<a id="sym-1935885"></a>

## llvm::TargetLoweringBase::setMinStackArgumentAlignment

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1415 · function

```
void llvm::TargetLoweringBase::setMinStackArgumentAlignment(unsigned Align)
```

Выполняет присваивание MinStackArgumentAlignment из Align. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1415–1417

```
1416 Записывает в MinStackArgumentAlignment значение Align
```

<a id="sym-1935886"></a>

## llvm::TargetLoweringBase::setInsertFencesForAtomic

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1421 · function

```
void llvm::TargetLoweringBase::setInsertFencesForAtomic(bool fence)
```

Выполняет присваивание InsertFencesForAtomic из fence. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1421–1423

```
1422 Записывает в InsertFencesForAtomic значение fence
```

<a id="sym-1935887"></a>

## llvm::TargetLoweringBase::GetAddrModeArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1435 · function

```
bool llvm::TargetLoweringBase::GetAddrModeArguments(IntrinsicInst *,SmallVectorImpl<Value * > &,Type * &,unsigned AddrSpace=0) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1435–1440

```
1439 Возвращает false
```

<a id="sym-1935888"></a>

## llvm::TargetLoweringBase::AddrMode::AddrMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1454 · function

```
llvm::TargetLoweringBase::AddrMode::AddrMode()
```

AST · строки 1454–1454

```
1454 Инициализирует — : BaseGV(nullptr), BaseOffs(0), HasBaseReg(false), Scale(0)
1454 Пустое тело функции.
```

<a id="sym-1935889"></a>

## llvm::TargetLoweringBase::isLegalAddressingMode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1467 · prototype

```
bool llvm::TargetLoweringBase::isLegalAddressingMode(const DataLayout & DL,const AddrMode & AM,Type * Ty,unsigned AddrSpace) const
```

Комментарий исходника

```
Return true if the addressing mode represented by AM is legal for this
target, for a load/store of the specified type.

The type may be VoidTy, in which case only return true if the addressing
mode is legal for a load/store of any legal type.  TODO: Handle
pre/postinc as well.

If the address space cannot be determined, it will be -1.

TODO: Remove default argument
```

<a id="sym-1935890"></a>

## llvm::TargetLoweringBase::getScalingFactorCost

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1477 · function

```
int llvm::TargetLoweringBase::getScalingFactorCost(const DataLayout & DL,const AddrMode & AM,Type * Ty,unsigned AS=0) const
```

AST · строки 1477–1483

```
1480 Если (isLegalAddressingMode(DL, AM, Ty, AS))
1481   Возвращает 0
1482 Возвращает -1
```

<a id="sym-1935891"></a>

## llvm::TargetLoweringBase::isLegalICmpImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1488 · function

```
bool llvm::TargetLoweringBase::isLegalICmpImmediate(int64_t) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1488–1490

```
1489 Возвращает true
```

<a id="sym-1935892"></a>

## llvm::TargetLoweringBase::isLegalAddImmediate

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1495 · function

```
bool llvm::TargetLoweringBase::isLegalAddImmediate(int64_t) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1495–1497

```
1496 Возвращает true
```

<a id="sym-1935893"></a>

## llvm::TargetLoweringBase::isVectorShiftByScalarCheap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1503 · function

```
bool llvm::TargetLoweringBase::isVectorShiftByScalarCheap(Type * Ty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1503–1505

```
1504 Возвращает false
```

<a id="sym-1935894"></a>

## llvm::TargetLoweringBase::isTruncateFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1510 · function

```
bool llvm::TargetLoweringBase::isTruncateFree(Type *,Type *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1510–1512

```
1511 Возвращает false
```

<a id="sym-1935895"></a>

## llvm::TargetLoweringBase::allowTruncateForTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1519 · function

```
bool llvm::TargetLoweringBase::allowTruncateForTailCall(Type *,Type *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1519–1521

```
1520 Возвращает false
```

<a id="sym-1935896"></a>

## llvm::TargetLoweringBase::isTruncateFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1523 · function

```
bool llvm::TargetLoweringBase::isTruncateFree(EVT,EVT) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1523–1525

```
1524 Возвращает false
```

<a id="sym-1935897"></a>

## llvm::TargetLoweringBase::isProfitableToHoist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1527 · function

```
bool llvm::TargetLoweringBase::isProfitableToHoist(Instruction * I) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 1527–1527

```
1527 Возвращает true
```

<a id="sym-1935898"></a>

## llvm::TargetLoweringBase::isExtFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1538 · function

```
bool llvm::TargetLoweringBase::isExtFree(const Instruction * I) const
```

AST · строки 1538–1554

```
1539 Выбор ветви — switch (I->getOpcode())
1540   Ветка Instruction::FPExt
1541     Если (isFPExtFree(EVT::getEVT(I->getType())))
1542       Возвращает true
1543     Выходит из ближайшего цикла или switch — break;
1544   Ветка Instruction::ZExt
1545     Если (isZExtFree(I->getOperand(0)->getType(), I->getType()))
1546       Возвращает true
1547     Выходит из ближайшего цикла или switch — break;
1548   Ветка Instruction::SExt
1549     Выходит из ближайшего цикла или switch — break;
1550   Ветка default
1551     Вызывает llvm_unreachable("Instruction is not an extension")
1553 Возвращает isExtFreeImpl(I)
```

<a id="sym-1935899"></a>

## llvm::TargetLoweringBase::isZExtFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1564 · function

```
bool llvm::TargetLoweringBase::isZExtFree(Type *,Type *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1564–1566

```
1565 Возвращает false
```

<a id="sym-1935900"></a>

## llvm::TargetLoweringBase::isZExtFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1568 · function

```
bool llvm::TargetLoweringBase::isZExtFree(EVT,EVT) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1568–1570

```
1569 Возвращает false
```

<a id="sym-1935901"></a>

## llvm::TargetLoweringBase::hasPairedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1593 · function

```
bool llvm::TargetLoweringBase::hasPairedLoad(Type *,unsigned &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1593–1596

```
1595 Возвращает false
```

<a id="sym-1935902"></a>

## llvm::TargetLoweringBase::hasPairedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1598 · function

```
bool llvm::TargetLoweringBase::hasPairedLoad(EVT,unsigned &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1598–1601

```
1600 Возвращает false
```

<a id="sym-1935903"></a>

## llvm::TargetLoweringBase::getMaxSupportedInterleaveFactor

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1605 · function

```
unsigned llvm::TargetLoweringBase::getMaxSupportedInterleaveFactor() const
```

AST · строки 1605–1605

```
1605 Возвращает 2
```

<a id="sym-1935904"></a>

## llvm::TargetLoweringBase::lowerInterleavedLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1614 · function

```
bool llvm::TargetLoweringBase::lowerInterleavedLoad(LoadInst * LI,ArrayRef<ShuffleVectorInst * > Shuffles,ArrayRef<unsigned> Indices,unsigned Factor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1614–1619

```
1618 Возвращает false
```

<a id="sym-1935905"></a>

## llvm::TargetLoweringBase::lowerInterleavedStore

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1627 · function

```
bool llvm::TargetLoweringBase::lowerInterleavedStore(StoreInst * SI,ShuffleVectorInst * SVI,unsigned Factor) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1627–1630

```
1629 Возвращает false
```

<a id="sym-1935906"></a>

## llvm::TargetLoweringBase::isZExtFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1635 · function

```
bool llvm::TargetLoweringBase::isZExtFree(SDValue Val,EVT VT2) const
```

AST · строки 1635–1637

```
1636 Возвращает isZExtFree(Val.getValueType(), VT2)
```

<a id="sym-1935907"></a>

## llvm::TargetLoweringBase::isFPExtFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1642 · function

```
bool llvm::TargetLoweringBase::isFPExtFree(EVT VT) const
```

AST · строки 1642–1645

```
1643 Вызывает assert(VT.isFloatingPoint())
1644 Возвращает false
```

<a id="sym-1935908"></a>

## llvm::TargetLoweringBase::isVectorLoadExtDesirable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1649 · function

```
bool llvm::TargetLoweringBase::isVectorLoadExtDesirable(SDValue ExtVal) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1649–1649

```
1649 Возвращает false
```

<a id="sym-1935909"></a>

## llvm::TargetLoweringBase::isFNegFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1653 · function

```
bool llvm::TargetLoweringBase::isFNegFree(EVT VT) const
```

AST · строки 1653–1656

```
1654 Вызывает assert(VT.isFloatingPoint())
1655 Возвращает false
```

<a id="sym-1935910"></a>

## llvm::TargetLoweringBase::isFAbsFree

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1660 · function

```
bool llvm::TargetLoweringBase::isFAbsFree(EVT VT) const
```

AST · строки 1660–1663

```
1661 Вызывает assert(VT.isFloatingPoint())
1662 Возвращает false
```

<a id="sym-1935911"></a>

## llvm::TargetLoweringBase::isFMAFasterThanFMulAndFAdd

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1673 · function

```
bool llvm::TargetLoweringBase::isFMAFasterThanFMulAndFAdd(EVT) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1673–1675

```
1674 Возвращает false
```

<a id="sym-1935912"></a>

## llvm::TargetLoweringBase::isNarrowingProfitable

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1680 · function

```
bool llvm::TargetLoweringBase::isNarrowingProfitable(EVT,EVT) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1680–1682

```
1681 Возвращает false
```

<a id="sym-1935913"></a>

## llvm::TargetLoweringBase::shouldConvertConstantLoadToIntImm

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1689 · function

```
bool llvm::TargetLoweringBase::shouldConvertConstantLoadToIntImm(const APInt & Imm,Type * Ty) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1689–1692

```
1691 Возвращает false
```

<a id="sym-1935914"></a>

## llvm::TargetLoweringBase::isExtractSubvectorCheap

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1698 · function

```
bool llvm::TargetLoweringBase::isExtractSubvectorCheap(EVT ResVT,unsigned Index) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1698–1700

```
1699 Возвращает false
```

<a id="sym-1935915"></a>

## llvm::TargetLoweringBase::setLibcallName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1707 · function

```
void llvm::TargetLoweringBase::setLibcallName(RTLIB::Libcall Call,const char * Name)
```

AST · строки 1707–1709

```
1708 Записывает в LibcallRoutineNames[Call] значение Name
```

<a id="sym-1935916"></a>

## llvm::TargetLoweringBase::getLibcallName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1712 · function

```
const char * llvm::TargetLoweringBase::getLibcallName(RTLIB::Libcall Call) const
```

Возвращает результат индексирования LibcallRoutineNames значением Call. Проверка допустимости индекса внутри оператора [] зависит от типа LibcallRoutineNames.

AST · строки 1712–1714

```
1713 Возвращает LibcallRoutineNames[Call]
```

<a id="sym-1935917"></a>

## llvm::TargetLoweringBase::setCmpLibcallCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1718 · function

```
void llvm::TargetLoweringBase::setCmpLibcallCC(RTLIB::Libcall Call,ISD::CondCode CC)
```

AST · строки 1718–1720

```
1719 Записывает в CmpLibcallCCs[Call] значение CC
```

<a id="sym-1935918"></a>

## llvm::TargetLoweringBase::getCmpLibcallCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1724 · function

```
ISD::CondCode llvm::TargetLoweringBase::getCmpLibcallCC(RTLIB::Libcall Call) const
```

Возвращает результат индексирования CmpLibcallCCs значением Call. Проверка допустимости индекса внутри оператора [] зависит от типа CmpLibcallCCs.

AST · строки 1724–1726

```
1725 Возвращает CmpLibcallCCs[Call]
```

<a id="sym-1935919"></a>

## llvm::TargetLoweringBase::setLibcallCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1729 · function

```
void llvm::TargetLoweringBase::setLibcallCallingConv(RTLIB::Libcall Call,CallingConv::ID CC)
```

AST · строки 1729–1731

```
1730 Записывает в LibcallCallingConvs[Call] значение CC
```

<a id="sym-1935920"></a>

## llvm::TargetLoweringBase::getLibcallCallingConv

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1734 · function

```
CallingConv::ID llvm::TargetLoweringBase::getLibcallCallingConv(RTLIB::Libcall Call) const
```

Возвращает результат индексирования LibcallCallingConvs значением Call. Проверка допустимости индекса внутри оператора [] зависит от типа LibcallCallingConvs.

AST · строки 1734–1736

```
1735 Возвращает LibcallCallingConvs[Call]
```

<a id="sym-1935921"></a>

## llvm::TargetLoweringBase::getTypeConversion

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1914 · prototype

```
LegalizeKind llvm::TargetLoweringBase::getTypeConversion(LLVMContext & Context,EVT VT) const
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 438](symbols-1936.md#sym-1935775) · [строка 451](symbols-1936.md#sym-1935777)

<a id="sym-1935922"></a>

## llvm::TargetLoweringBase::isExtFreeImpl

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 1948 · function

```
bool llvm::TargetLoweringBase::isExtFreeImpl(const Instruction * I) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1948–1948

```
1948 Возвращает false
```

<a id="sym-1935923"></a>

## llvm::TargetLoweringBase::isLegalRC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2013 · prototype

```
bool llvm::TargetLoweringBase::isLegalRC(const TargetRegisterClass * RC) const
```

Комментарий исходника

```
Return true if the value types that can be represented by the specified
register class are all legal.
```

<a id="sym-1935924"></a>

## llvm::TargetLoweringBase::emitPatchPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2017 · prototype

```
MachineBasicBlock * llvm::TargetLoweringBase::emitPatchPoint(MachineInstr * MI,MachineBasicBlock * MBB) const
```

Комментарий исходника

```
Replace/modify any TargetFrameIndex operands with a targte-dependent
sequence of memory operands that is recognized by PrologEpilogInserter.
```

<a id="sym-1935925"></a>

## llvm::TargetLowering::TargetLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2027 · prototype

```
llvm::TargetLowering::TargetLowering(const TargetLowering &)
```

Явное объявление · строки 2027–2027

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1935926"></a>

## llvm::TargetLowering::operator =

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2028 · prototype

```
void llvm::TargetLowering::operator =(const TargetLowering &)
```

Явное объявление · строки 2028–2028

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1935927"></a>

## llvm::TargetLowering::TargetLowering

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2032 · prototype

```
llvm::TargetLowering::TargetLowering(const TargetMachine & TM)
```

Комментарий исходника

```
NOTE: The TargetMachine owns TLOF.
```

<a id="sym-1935928"></a>

## llvm::TargetLowering::getPreIndexedAddressParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2037 · function

```
bool llvm::TargetLowering::getPreIndexedAddressParts(SDNode *,SDValue &,SDValue &,ISD::MemIndexedMode &,SelectionDAG &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2037–2042

```
2041 Возвращает false
```

<a id="sym-1935929"></a>

## llvm::TargetLowering::getPostIndexedAddressParts

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2047 · function

```
bool llvm::TargetLowering::getPostIndexedAddressParts(SDNode *,SDNode *,SDValue &,SDValue &,ISD::MemIndexedMode &,SelectionDAG &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2047–2053

```
2052 Возвращает false
```

<a id="sym-1935930"></a>

## llvm::TargetLowering::getJumpTableEncoding

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2057 · prototype

```
unsigned llvm::TargetLowering::getJumpTableEncoding() const
```

Комментарий исходника

```
Return the entry encoding for a jump table in the current function.  The
returned value is a member of the MachineJumpTableInfo::JTEntryKind enum.
```

<a id="sym-1935931"></a>

## llvm::TargetLowering::LowerCustomJumpTableEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2060 · function

```
const MCExpr * llvm::TargetLowering::LowerCustomJumpTableEntry(const MachineJumpTableInfo *,const MachineBasicBlock *,unsigned,MCContext &) const
```

Передаёт управление llvm_unreachable с аргументами "Need to implement this hook if target has custom JTIs". Сам вызов записан как отдельная инструкция.

AST · строки 2060–2064

```
2063 Вызывает llvm_unreachable("Need to implement this hook if target has custom JTIs")
```

<a id="sym-1935932"></a>

## llvm::TargetLowering::getPICJumpTableRelocBase

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2067 · prototype

```
SDValue llvm::TargetLowering::getPICJumpTableRelocBase(SDValue Table,SelectionDAG & DAG) const
```

Комментарий исходника

```
Returns relocation base for the given PIC jumptable.
```

<a id="sym-1935933"></a>

## llvm::TargetLowering::getPICJumpTableRelocBaseExpr

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2073 · prototype

```
const MCExpr * llvm::TargetLowering::getPICJumpTableRelocBaseExpr(const MachineFunction * MF,unsigned JTI,MCContext & Ctx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935934"></a>

## llvm::TargetLowering::isOffsetFoldingLegal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2078 · prototype

```
bool llvm::TargetLowering::isOffsetFoldingLegal(const GlobalAddressSDNode * GA) const
```

Комментарий исходника

```
Return true if folding a constant offset with the given GlobalAddress is
legal.  It is frequently not legal in PIC relocation models.
```

<a id="sym-1935935"></a>

## llvm::TargetLowering::isInTailCallPosition

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2080 · prototype

```
bool llvm::TargetLowering::isInTailCallPosition(SelectionDAG & DAG,SDNode * Node,SDValue & Chain) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935936"></a>

## llvm::TargetLowering::softenSetCCOperands

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2083 · prototype

```
void llvm::TargetLowering::softenSetCCOperands(SelectionDAG & DAG,EVT VT,SDValue & NewLHS,SDValue & NewRHS,ISD::CondCode & CCCode,SDLoc DL) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935937"></a>

## llvm::TargetLowering::makeLibCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2089 · prototype

```
std::pair<SDValue,SDValue> llvm::TargetLowering::makeLibCall(SelectionDAG & DAG,RTLIB::Libcall LC,EVT RetVT,const SDValue * Ops,unsigned NumOps,bool isSigned,SDLoc dl,bool doesNotReturn=false,bool isReturnValueUsed=true) const
```

Комментарий исходника

```
Returns a pair of (return value, chain).
It is an error to pass RTLIB::UNKNOWN_LIBCALL as \p LC.
```

<a id="sym-1935938"></a>

## llvm::TargetLowering::TargetLoweringOpt::TargetLoweringOpt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2109 · function

```
llvm::TargetLowering::TargetLoweringOpt::TargetLoweringOpt(SelectionDAG & InDAG,bool LT,bool LO)
```

AST · строки 2109–2111

```
2110 Инициализирует — : DAG(InDAG), LegalTys(LT), LegalOps(LO)
2111 Пустое тело функции.
```

<a id="sym-1935939"></a>

## llvm::TargetLowering::TargetLoweringOpt::LegalTypes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2113 · function

```
bool llvm::TargetLowering::TargetLoweringOpt::LegalTypes() const
```

AST · строки 2113–2113

```
2113 Возвращает LegalTys
```

<a id="sym-1935940"></a>

## llvm::TargetLowering::TargetLoweringOpt::LegalOperations

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2114 · function

```
bool llvm::TargetLowering::TargetLoweringOpt::LegalOperations() const
```

AST · строки 2114–2114

```
2114 Возвращает LegalOps
```

<a id="sym-1935941"></a>

## llvm::TargetLowering::TargetLoweringOpt::CombineTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2116 · function

```
bool llvm::TargetLowering::TargetLoweringOpt::CombineTo(SDValue O,SDValue N)
```

AST · строки 2116–2120

```
2117 Записывает в Old значение O
2118 Записывает в New значение N
2119 Возвращает true
```

<a id="sym-1935942"></a>

## llvm::TargetLowering::TargetLoweringOpt::ShrinkDemandedConstant

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2126 · prototype

```
bool llvm::TargetLowering::TargetLoweringOpt::ShrinkDemandedConstant(SDValue Op,const APInt & Demanded)
```

Комментарий исходника

```
Check to see if the specified operand of the specified instruction is a
constant integer.  If so, check to see if there are any bits set in the
constant that are not demanded.  If so, shrink the constant and return
true.
```

<a id="sym-1935943"></a>

## llvm::TargetLowering::TargetLoweringOpt::ShrinkDemandedOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2131 · prototype

```
bool llvm::TargetLowering::TargetLoweringOpt::ShrinkDemandedOp(SDValue Op,unsigned BitWidth,const APInt & Demanded,SDLoc dl)
```

Комментарий исходника

```
Convert x+y to (VT)((SmallVT)x+(SmallVT)y) if the casts are free.  This
uses isZExtFree and ZERO_EXTEND for the widening cast, but it could be
generalized for targets with other types of implicit widening casts.
```

<a id="sym-1935944"></a>

## llvm::TargetLowering::SimplifyDemandedBits

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2142 · prototype

```
bool llvm::TargetLowering::SimplifyDemandedBits(SDValue Op,const APInt & DemandedMask,APInt & KnownZero,APInt & KnownOne,TargetLoweringOpt & TLO,unsigned Depth=0) const
```

Комментарий исходника

```
Look at Op.  At this point, we know that only the DemandedMask bits of the
result of Op are ever used downstream.  If we can use this information to
simplify Op, create a new simplified DAG node and return true, returning
the original and new nodes in Old and New.  Otherwise, analyze the
expression and return a mask of KnownOne and KnownZero bits for the
expression (used to simplify the caller).  The KnownZero/One bits may only
be accurate for those bits in the DemandedMask.
```

<a id="sym-1935945"></a>

## llvm::TargetLowering::computeKnownBitsForTargetNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2148 · prototype

```
void llvm::TargetLowering::computeKnownBitsForTargetNode(const SDValue Op,APInt & KnownZero,APInt & KnownOne,const SelectionDAG & DAG,unsigned Depth=0) const
```

Комментарий исходника

```
Determine which of the bits specified in Mask are known to be either zero
or one and return them in the KnownZero/KnownOne bitsets.
```

<a id="sym-1935946"></a>

## llvm::TargetLowering::ComputeNumSignBitsForTargetNode

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2156 · prototype

```
unsigned llvm::TargetLowering::ComputeNumSignBitsForTargetNode(SDValue Op,const SelectionDAG & DAG,unsigned Depth=0) const
```

Комментарий исходника

```
This method can be implemented by targets that want to expose additional
information about sign bits to the DAG Combiner.
```

<a id="sym-1935947"></a>

## llvm::TargetLowering::DAGCombinerInfo::DAGCombinerInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2167 · function

```
llvm::TargetLowering::DAGCombinerInfo::DAGCombinerInfo(SelectionDAG & dag,CombineLevel level,bool cl,void * dc)
```

AST · строки 2167–2168

```
2168 Инициализирует — : DC(dc), Level(level), CalledByLegalizer(cl), DAG(dag)
2168 Пустое тело функции.
```

<a id="sym-1935948"></a>

## llvm::TargetLowering::DAGCombinerInfo::isBeforeLegalize

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2170 · function

```
bool llvm::TargetLowering::DAGCombinerInfo::isBeforeLegalize() const
```

Результат определяет оператор == для левого операнда Level и правого операнда BeforeLegalizeTypes.

AST · строки 2170–2170

```
2170 Возвращает Level == BeforeLegalizeTypes
```

<a id="sym-1935949"></a>

## llvm::TargetLowering::DAGCombinerInfo::isBeforeLegalizeOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2171 · function

```
bool llvm::TargetLowering::DAGCombinerInfo::isBeforeLegalizeOps() const
```

Результат определяет оператор < для левого операнда Level и правого операнда AfterLegalizeVectorOps.

AST · строки 2171–2171

```
2171 Возвращает Level < AfterLegalizeVectorOps
```

<a id="sym-1935950"></a>

## llvm::TargetLowering::DAGCombinerInfo::isAfterLegalizeVectorOps

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2172 · function

```
bool llvm::TargetLowering::DAGCombinerInfo::isAfterLegalizeVectorOps() const
```

Результат определяет оператор == для левого операнда Level и правого операнда AfterLegalizeDAG.

AST · строки 2172–2174

```
2173 Возвращает Level == AfterLegalizeDAG
```

<a id="sym-1935951"></a>

## llvm::TargetLowering::DAGCombinerInfo::getDAGCombineLevel

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2175 · function

```
CombineLevel llvm::TargetLowering::DAGCombinerInfo::getDAGCombineLevel()
```

AST · строки 2175–2175

```
2175 Возвращает Level
```

<a id="sym-1935952"></a>

## llvm::TargetLowering::DAGCombinerInfo::isCalledByLegalizer

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2176 · function

```
bool llvm::TargetLowering::DAGCombinerInfo::isCalledByLegalizer() const
```

AST · строки 2176–2176

```
2176 Возвращает CalledByLegalizer
```

<a id="sym-1935953"></a>

## llvm::TargetLowering::DAGCombinerInfo::AddToWorklist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2178 · prototype

```
void llvm::TargetLowering::DAGCombinerInfo::AddToWorklist(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935954"></a>

## llvm::TargetLowering::DAGCombinerInfo::RemoveFromWorklist

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2179 · prototype

```
void llvm::TargetLowering::DAGCombinerInfo::RemoveFromWorklist(SDNode * N)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935955"></a>

## llvm::TargetLowering::DAGCombinerInfo::CombineTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2180 · prototype

```
SDValue llvm::TargetLowering::DAGCombinerInfo::CombineTo(SDNode * N,ArrayRef<SDValue> To,bool AddTo=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935956"></a>

## llvm::TargetLowering::DAGCombinerInfo::CombineTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2181 · prototype

```
SDValue llvm::TargetLowering::DAGCombinerInfo::CombineTo(SDNode * N,SDValue Res,bool AddTo=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935957"></a>

## llvm::TargetLowering::DAGCombinerInfo::CombineTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2182 · prototype

```
SDValue llvm::TargetLowering::DAGCombinerInfo::CombineTo(SDNode * N,SDValue Res0,SDValue Res1,bool AddTo=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935958"></a>

## llvm::TargetLowering::DAGCombinerInfo::CommitTargetLoweringOpt

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2184 · prototype

```
void llvm::TargetLowering::DAGCombinerInfo::CommitTargetLoweringOpt(const TargetLoweringOpt & TLO)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935959"></a>

## llvm::TargetLowering::isConstTrueVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2189 · prototype

```
bool llvm::TargetLowering::isConstTrueVal(const SDNode * N) const
```

Комментарий исходника

```
Return if the N is a constant or constant vector equal to the true value
from getBooleanContents().
```

<a id="sym-1935960"></a>

## llvm::TargetLowering::isConstFalseVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2193 · prototype

```
bool llvm::TargetLowering::isConstFalseVal(const SDNode * N) const
```

Комментарий исходника

```
Return if the N is a constant or constant vector equal to the false value
from getBooleanContents().
```

<a id="sym-1935961"></a>

## llvm::TargetLowering::SimplifySetCC

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2197 · prototype

```
SDValue llvm::TargetLowering::SimplifySetCC(EVT VT,SDValue N0,SDValue N1,ISD::CondCode Cond,bool foldBooleans,DAGCombinerInfo & DCI,SDLoc dl) const
```

Комментарий исходника

```
Try to simplify a setcc built with the specified operands and cc. If it is
unable to simplify it, return a null SDValue.
```

<a id="sym-1935962"></a>

## llvm::TargetLowering::isGAPlusOffset

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2204 · prototype

```
bool llvm::TargetLowering::isGAPlusOffset(SDNode * N,const GlobalValue * & GA,int64_t & Offset) const
```

Реализация для этой записи пока не установлена.

<a id="sym-1935963"></a>

## llvm::TargetLowering::PerformDAGCombine

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2219 · prototype

```
SDValue llvm::TargetLowering::PerformDAGCombine(SDNode * N,DAGCombinerInfo & DCI) const
```

Комментарий исходника

```
This method will be invoked for all target nodes and for any
target-independent nodes that the target has registered with invoke it
for.

The semantics are as follows:
Return Value:
SDValue.Val == 0   - No change was made
SDValue.Val == N   - N was replaced, is dead, and is already handled.
otherwise          - N should be replaced by the returned Operand.

In addition, methods provided by DAGCombinerInfo may be used to perform
more complex transformations.
```

<a id="sym-1935964"></a>

## llvm::TargetLowering::isDesirableToCommuteWithShift

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2226 · function

```
bool llvm::TargetLowering::isDesirableToCommuteWithShift(const SDNode * N) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2226–2228

```
2227 Возвращает true
```

<a id="sym-1935965"></a>

## llvm::TargetLowering::isTypeDesirableForOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2234 · function

```
bool llvm::TargetLowering::isTypeDesirableForOp(unsigned,EVT VT) const
```

Возвращает результат isTypeLegal с аргументами VT. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 2234–2237

```
2236 Возвращает isTypeLegal(VT)
```

<a id="sym-1935966"></a>

## llvm::TargetLowering::isDesirableToTransformToIntegerOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2242 · function

```
bool llvm::TargetLowering::isDesirableToTransformToIntegerOp(unsigned,EVT) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2242–2245

```
2244 Возвращает false
```

<a id="sym-1935967"></a>

## llvm::TargetLowering::IsDesirableToPromoteOp

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2250 · function

```
bool llvm::TargetLowering::IsDesirableToPromoteOp(SDValue,EVT &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2250–2252

```
2251 Возвращает false
```

<a id="sym-1935968"></a>

## llvm::TargetLowering::LowerFormalArguments

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2265 · function

```
SDValue llvm::TargetLowering::LowerFormalArguments(SDValue,CallingConv::ID,bool,const SmallVectorImpl<ISD::InputArg> &,SDLoc,SelectionDAG &,SmallVectorImpl<SDValue> &) const
```

Передаёт управление llvm_unreachable с аргументами "Not Implemented". Сам вызов записан как отдельная инструкция.

AST · строки 2265–2271

```
2270 Вызывает llvm_unreachable("Not Implemented")
```

<a id="sym-1935969"></a>

## llvm::TargetLowering::ArgListEntry::ArgListEntry

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2286 · function

```
llvm::TargetLowering::ArgListEntry::ArgListEntry()
```

AST · строки 2286–2288

```
2286 Инициализирует — : isSExt(false), isZExt(false), isInReg(false), isSRet(false), isNest(false), isByVal(false), isInAlloca(false), isReturned(false), Alignment(0)
2288 Пустое тело функции.
```

<a id="sym-1935970"></a>

## llvm::TargetLowering::ArgListEntry::setAttributes

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2290 · prototype

```
void llvm::TargetLowering::ArgListEntry::setAttributes(ImmutableCallSite * CS,unsigned AttrIdx)
```

Реализация для этой записи пока не установлена.

<a id="sym-1935971"></a>

## llvm::TargetLowering::CallLoweringInfo::CallLoweringInfo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2324 · function

```
llvm::TargetLowering::CallLoweringInfo::CallLoweringInfo(SelectionDAG & DAG)
```

AST · строки 2324–2328

```
2325 Инициализирует — : RetTy(nullptr), RetSExt(false), RetZExt(false), IsVarArg(false), IsInReg(false), DoesNotReturn(false), IsReturnValueUsed(true), IsTailCall(false), NumFixedArgs(-1), CallConv(CallingConv::C), DAG(DAG), CS(nullptr), IsPatchPoint(false)
2328 Пустое тело функции.
```

<a id="sym-1935972"></a>

## llvm::TargetLowering::CallLoweringInfo::setDebugLoc

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2330 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setDebugLoc(SDLoc dl)
```

Границы Ctags · строки 2330–2333

```
2331 Записывает в DL значение dl
2332 Возвращает *this
```

<a id="sym-1935973"></a>

## llvm::TargetLowering::CallLoweringInfo::setChain

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2335 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setChain(SDValue InChain)
```

Границы Ctags · строки 2335–2338

```
2336 Записывает в Chain значение InChain
2337 Возвращает *this
```

<a id="sym-1935974"></a>

## llvm::TargetLowering::CallLoweringInfo::setCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2340 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setCallee(CallingConv::ID CC,Type * ResultType,SDValue Target,ArgListTy && ArgsList,unsigned FixedArgs=-1)
```

Границы Ctags · строки 2340–2350

```
2343 Записывает в RetTy значение ResultType
2344 Записывает в Callee значение Target
2345 Записывает в CallConv значение CC
2346 Записывает в NumFixedArgs значение (FixedArgs == static_cast<unsigned>(-1) ? Args.size() : FixedArgs)
2348 Записывает в Args значение std::move(ArgsList)
2349 Возвращает *this
```

<a id="sym-1935975"></a>

## llvm::TargetLowering::CallLoweringInfo::setCallee

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2352 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setCallee(Type * ResultType,FunctionType * FTy,SDValue Target,ArgListTy && ArgsList,ImmutableCallSite & Call)
```

Границы Ctags · строки 2352–2373

```
2355 Записывает в RetTy значение ResultType
2357 Записывает в IsInReg значение Call.paramHasAttr(0, Attribute::InReg)
2358 Записывает в DoesNotReturn значение Call.doesNotReturn()
2359 Записывает в IsVarArg значение FTy->isVarArg()
2360 Записывает в IsReturnValueUsed значение !Call.getInstruction()->use_empty()
2361 Записывает в RetSExt значение Call.paramHasAttr(0, Attribute::SExt)
2362 Записывает в RetZExt значение Call.paramHasAttr(0, Attribute::ZExt)
2364 Записывает в Callee значение Target
2366 Записывает в CallConv значение Call.getCallingConv()
2367 Записывает в NumFixedArgs значение FTy->getNumParams()
2368 Записывает в Args значение std::move(ArgsList)
2370 Записывает в CS значение &Call
2372 Возвращает *this
```

<a id="sym-1935976"></a>

## llvm::TargetLowering::CallLoweringInfo::setInRegister

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2375 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setInRegister(bool Value=true)
```

Границы Ctags · строки 2375–2378

```
2376 Записывает в IsInReg значение Value
2377 Возвращает *this
```

<a id="sym-1935977"></a>

## llvm::TargetLowering::CallLoweringInfo::setNoReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2380 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setNoReturn(bool Value=true)
```

Границы Ctags · строки 2380–2383

```
2381 Записывает в DoesNotReturn значение Value
2382 Возвращает *this
```

<a id="sym-1935978"></a>

## llvm::TargetLowering::CallLoweringInfo::setVarArg

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2385 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setVarArg(bool Value=true)
```

Границы Ctags · строки 2385–2388

```
2386 Записывает в IsVarArg значение Value
2387 Возвращает *this
```

<a id="sym-1935979"></a>

## llvm::TargetLowering::CallLoweringInfo::setTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2390 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setTailCall(bool Value=true)
```

Границы Ctags · строки 2390–2393

```
2391 Записывает в IsTailCall значение Value
2392 Возвращает *this
```

<a id="sym-1935980"></a>

## llvm::TargetLowering::CallLoweringInfo::setDiscardResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2395 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setDiscardResult(bool Value=true)
```

Границы Ctags · строки 2395–2398

```
2396 Записывает в IsReturnValueUsed значение !Value
2397 Возвращает *this
```

<a id="sym-1935981"></a>

## llvm::TargetLowering::CallLoweringInfo::setSExtResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2400 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setSExtResult(bool Value=true)
```

Границы Ctags · строки 2400–2403

```
2401 Записывает в RetSExt значение Value
2402 Возвращает *this
```

<a id="sym-1935982"></a>

## llvm::TargetLowering::CallLoweringInfo::setZExtResult

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2405 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setZExtResult(bool Value=true)
```

Границы Ctags · строки 2405–2408

```
2406 Записывает в RetZExt значение Value
2407 Возвращает *this
```

<a id="sym-1935983"></a>

## llvm::TargetLowering::CallLoweringInfo::setIsPatchPoint

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2410 · function

```
CallLoweringInfo & llvm::TargetLowering::CallLoweringInfo::setIsPatchPoint(bool Value=true)
```

Границы Ctags · строки 2410–2413

```
2411 Записывает в IsPatchPoint значение Value
2412 Возвращает *this
```

<a id="sym-1935984"></a>

## llvm::TargetLowering::CallLoweringInfo::getArgs

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2415 · function

```
ArgListTy & llvm::TargetLowering::CallLoweringInfo::getArgs()
```

Границы Ctags · строки 2415–2417

```
2416 Возвращает Args
```

<a id="sym-1935985"></a>

## llvm::TargetLowering::LowerCallTo

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2425 · prototype

```
std::pair<SDValue,SDValue> llvm::TargetLowering::LowerCallTo(CallLoweringInfo & CLI) const
```

Комментарий исходника

```
This function lowers an abstract call to a function into an actual call.
This returns a pair of operands.  The first element is the return value
for the function (if RetTy is not VoidTy).  The second element is the
outgoing token chain. It calls LowerCall to do the actual lowering.
```

<a id="sym-1935986"></a>

## llvm::TargetLowering::LowerCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2433 · function

```
SDValue llvm::TargetLowering::LowerCall(CallLoweringInfo &,SmallVectorImpl<SDValue> &) const
```

Передаёт управление llvm_unreachable с аргументами "Not Implemented". Сам вызов записан как отдельная инструкция.

AST · строки 2433–2436

```
2435 Вызывает llvm_unreachable("Not Implemented")
```

<a id="sym-1935987"></a>

## llvm::TargetLowering::HandleByVal

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2439 · function

```
void llvm::TargetLowering::HandleByVal(CCState *,unsigned &,unsigned) const
```

AST · строки 2439–2439

```
2439 Пустое тело функции.
```

<a id="sym-1935988"></a>

## llvm::TargetLowering::CanLowerReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2444 · function

```
bool llvm::TargetLowering::CanLowerReturn(CallingConv::ID,MachineFunction &,bool,const SmallVectorImpl<ISD::OutputArg> &,LLVMContext &) const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 2444–2451

```
2450 Возвращает true
```

<a id="sym-1935989"></a>

## llvm::TargetLowering::LowerReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2457 · function

```
SDValue llvm::TargetLowering::LowerReturn(SDValue,CallingConv::ID,bool,const SmallVectorImpl<ISD::OutputArg> &,const SmallVectorImpl<SDValue> &,SDLoc,SelectionDAG &) const
```

Передаёт управление llvm_unreachable с аргументами "Not Implemented". Сам вызов записан как отдельная инструкция.

AST · строки 2457–2463

```
2462 Вызывает llvm_unreachable("Not Implemented")
```

<a id="sym-1935990"></a>

## llvm::TargetLowering::isUsedByReturnOnly

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2470 · function

```
bool llvm::TargetLowering::isUsedByReturnOnly(SDNode *,SDValue &) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2470–2472

```
2471 Возвращает false
```

<a id="sym-1935991"></a>

## llvm::TargetLowering::mayBeEmittedAsTailCall

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2477 · function

```
bool llvm::TargetLowering::mayBeEmittedAsTailCall(CallInst *) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2477–2479

```
2478 Возвращает false
```

<a id="sym-1935992"></a>

## llvm::TargetLowering::getClearCacheBuiltinName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2483 · function

```
const char * llvm::TargetLowering::getClearCacheBuiltinName() const
```

AST · строки 2483–2485

```
2484 Возвращает "__clear_cache"
```

<a id="sym-1935993"></a>

## llvm::TargetLowering::getRegisterByName

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2490 · function

```
unsigned llvm::TargetLowering::getRegisterByName(const char * RegName,EVT VT,SelectionDAG & DAG) const
```

Передаёт управление report_fatal_error с аргументами "Named registers not implemented for this target". Сам вызов записан как отдельная инструкция.

AST · строки 2490–2493

```
2492 Вызывает report_fatal_error("Named registers not implemented for this target")
```

<a id="sym-1935994"></a>

## llvm::TargetLowering::getTypeForExtArgOrReturn

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2501 · function

```
EVT llvm::TargetLowering::getTypeForExtArgOrReturn(LLVMContext & Context,EVT VT,ISD::NodeType) const
```

AST · строки 2501–2505

```
2503 Объявляет — EVT MinVT = getRegisterType(Context, MVT::i32);
2504 Возвращает VT.bitsLT(MinVT) ? MinVT : VT
```

<a id="sym-1935995"></a>

## llvm::TargetLowering::functionArgumentNeedsConsecutiveRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2511 · function

```
bool llvm::TargetLowering::functionArgumentNeedsConsecutiveRegisters(Type * Ty,CallingConv::ID CallConv,bool isVarArg) const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 2511–2514

```
2513 Возвращает false
```

<a id="sym-1935996"></a>

## llvm::TargetLowering::getScratchRegisters

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2518 · function

```
const MCPhysReg * llvm::TargetLowering::getScratchRegisters(CallingConv::ID CC) const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 2518–2520

```
2519 Возвращает nullptr
```

<a id="sym-1935997"></a>

## llvm::TargetLowering::prepareVolatileOrAtomicLoad

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2529 · function

```
SDValue llvm::TargetLowering::prepareVolatileOrAtomicLoad(SDValue Chain,SDLoc DL,SelectionDAG & DAG) const
```

AST · строки 2529–2532

```
2531 Возвращает Chain
```

<a id="sym-1935998"></a>

## llvm::TargetLowering::LowerOperationWrapper

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2547 · prototype

```
void llvm::TargetLowering::LowerOperationWrapper(SDNode * N,SmallVectorImpl<SDValue> & Results,SelectionDAG & DAG) const
```

Комментарий исходника

```
This callback is invoked by the type legalizer to legalize nodes with an
illegal operand type but legal result types.  It replaces the
LowerOperation callback in the type Legalizer.  The reason we can not do
away with LowerOperation entirely is that LegalizeDAG isn't yet ready to
use this callback.

TODO: Consider merging with ReplaceNodeResults.

The target places new result values for the node in Results (their number
and types must exactly match those of the original return values of
the node), or leaves Results empty, which indicates that the node is not
to be custom lowered after all.
The default implementation calls LowerOperation.
```

<a id="sym-1935999"></a>

## llvm::TargetLowering::LowerOperation

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2556 · prototype

```
SDValue llvm::TargetLowering::LowerOperation(SDValue Op,SelectionDAG & DAG) const
```

Комментарий исходника

```
This callback is invoked for operations that are unsupported by the
target, which are registered to use 'custom' lowering, and whose defined
values are all legal.  If the target has no operations that require custom
lowering, it need not implement this.  The default implementation of this
aborts.
```

<a id="sym-1936000"></a>

## llvm::TargetLowering::ReplaceNodeResults

Source/ThirdParty/ShaderConductor/ShaderConductor/External/DirectXShaderCompiler/include/llvm/Target/TargetLowering.h, строка 2567 · function

```
void llvm::TargetLowering::ReplaceNodeResults(SDNode *,SmallVectorImpl<SDValue> &,SelectionDAG &) const
```

Передаёт управление llvm_unreachable с аргументами "ReplaceNodeResults not implemented for this target!". Сам вызов записан как отдельная инструкция.

AST · строки 2567–2571

```
2570 Вызывает llvm_unreachable("ReplaceNodeResults not implemented for this target!")
```

