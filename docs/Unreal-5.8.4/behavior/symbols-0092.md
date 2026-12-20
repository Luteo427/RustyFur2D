# Записи 91001–92000

[По модулям](README.md) · [Предыдущий том](symbols-0091.md) · [Следующий том](symbols-0093.md)

<a id="sym-91001"></a>

## trio::MemoryMappedFileStreamFallback::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 44 · function

```
std::size_t trio::MemoryMappedFileStreamFallback::read(char * destination,std::size_t size)
```

Возвращает результат stream->read с аргументами destination, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–46

```
45 Возвращает stream->read(destination, size)
```

<a id="sym-91002"></a>

## trio::MemoryMappedFileStreamFallback::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 48 · function

```
std::size_t trio::MemoryMappedFileStreamFallback::read(Writable * destination,std::size_t size)
```

Возвращает результат stream->read с аргументами destination, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает stream->read(destination, size)
```

<a id="sym-91003"></a>

## trio::MemoryMappedFileStreamFallback::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 52 · function

```
std::size_t trio::MemoryMappedFileStreamFallback::write(const char * source,std::size_t size)
```

Возвращает результат stream->write с аргументами source, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 52–54

```
53 Возвращает stream->write(source, size)
```

<a id="sym-91004"></a>

## trio::MemoryMappedFileStreamFallback::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 56 · function

```
std::size_t trio::MemoryMappedFileStreamFallback::write(Readable * source,std::size_t size)
```

Возвращает результат stream->write с аргументами source, size. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 56–58

```
57 Возвращает stream->write(source, size)
```

<a id="sym-91005"></a>

## trio::MemoryMappedFileStreamFallback::flush

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 60 · function

```
void trio::MemoryMappedFileStreamFallback::flush()
```

AST · строки 60–62

```
60 Пустое тело функции.
```

<a id="sym-91006"></a>

## trio::MemoryMappedFileStreamFallback::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 64 · function

```
void trio::MemoryMappedFileStreamFallback::resize(std::uint64_t)
```

AST · строки 64–66

```
64 Пустое тело функции.
```

<a id="sym-91007"></a>

## trio::MemoryMappedFileStreamFallback::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 68 · function

```
std::uint64_t trio::MemoryMappedFileStreamFallback::size()
```

Возвращает результат stream->size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает stream->size()
```

<a id="sym-91008"></a>

## trio::MemoryMappedFileStreamFallback::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.cpp, строка 72 · function

```
MemoryResource * trio::MemoryMappedFileStreamFallback::getMemoryResource()
```

AST · строки 72–74

```
73 Возвращает memRes
```

<a id="sym-91009"></a>

## trio::MemoryMappedFileStreamFallback::MemoryMappedFileStreamFallback

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 23 · prototype

```
trio::MemoryMappedFileStreamFallback::MemoryMappedFileStreamFallback(const char * path_,AccessMode accessMode_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0091.md#sym-90995)

<a id="sym-91010"></a>

## trio::MemoryMappedFileStreamFallback::~MemoryMappedFileStreamFallback

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 24 · prototype

```
trio::MemoryMappedFileStreamFallback::~MemoryMappedFileStreamFallback()
```

[Разбор связанной реализации](symbols-0091.md#sym-90996)

<a id="sym-91011"></a>

## trio::MemoryMappedFileStreamFallback::MemoryMappedFileStreamFallback

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 26 · prototype

```
trio::MemoryMappedFileStreamFallback::MemoryMappedFileStreamFallback(const MemoryMappedFileStreamFallback &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-91012"></a>

## trio::MemoryMappedFileStreamFallback::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 27 · prototype

```
MemoryMappedFileStreamFallback & trio::MemoryMappedFileStreamFallback::operator =(const MemoryMappedFileStreamFallback &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-91013"></a>

## trio::MemoryMappedFileStreamFallback::MemoryMappedFileStreamFallback

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 29 · prototype

```
trio::MemoryMappedFileStreamFallback::MemoryMappedFileStreamFallback(MemoryMappedFileStreamFallback &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-91014"></a>

## trio::MemoryMappedFileStreamFallback::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 30 · prototype

```
MemoryMappedFileStreamFallback & trio::MemoryMappedFileStreamFallback::operator =(MemoryMappedFileStreamFallback &&)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-91015"></a>

## trio::MemoryMappedFileStreamFallback::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 32 · prototype

```
void trio::MemoryMappedFileStreamFallback::open()
```

[Разбор связанной реализации](symbols-0091.md#sym-90997)

<a id="sym-91016"></a>

## trio::MemoryMappedFileStreamFallback::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 33 · prototype

```
void trio::MemoryMappedFileStreamFallback::close()
```

[Разбор связанной реализации](symbols-0091.md#sym-90998)

<a id="sym-91017"></a>

## trio::MemoryMappedFileStreamFallback::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 34 · prototype

```
std::uint64_t trio::MemoryMappedFileStreamFallback::tell()
```

[Разбор связанной реализации](symbols-0091.md#sym-90999)

<a id="sym-91018"></a>

## trio::MemoryMappedFileStreamFallback::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 35 · prototype

```
void trio::MemoryMappedFileStreamFallback::seek(std::uint64_t position)
```

[Разбор связанной реализации](symbols-0091.md#sym-91000)

<a id="sym-91019"></a>

## trio::MemoryMappedFileStreamFallback::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 36 · prototype

```
std::uint64_t trio::MemoryMappedFileStreamFallback::size()
```

[Разбор связанной реализации](symbols-0092.md#sym-91007)

<a id="sym-91020"></a>

## trio::MemoryMappedFileStreamFallback::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 37 · prototype

```
std::size_t trio::MemoryMappedFileStreamFallback::read(char * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91001)

<a id="sym-91021"></a>

## trio::MemoryMappedFileStreamFallback::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 38 · prototype

```
std::size_t trio::MemoryMappedFileStreamFallback::read(Writable * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91002)

<a id="sym-91022"></a>

## trio::MemoryMappedFileStreamFallback::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 39 · prototype

```
std::size_t trio::MemoryMappedFileStreamFallback::write(const char * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91003)

<a id="sym-91023"></a>

## trio::MemoryMappedFileStreamFallback::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 40 · prototype

```
std::size_t trio::MemoryMappedFileStreamFallback::write(Readable * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91004)

<a id="sym-91024"></a>

## trio::MemoryMappedFileStreamFallback::flush

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 41 · prototype

```
void trio::MemoryMappedFileStreamFallback::flush()
```

[Разбор связанной реализации](symbols-0092.md#sym-91005)

<a id="sym-91025"></a>

## trio::MemoryMappedFileStreamFallback::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 42 · prototype

```
void trio::MemoryMappedFileStreamFallback::resize(std::uint64_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91006)

<a id="sym-91026"></a>

## trio::MemoryMappedFileStreamFallback::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamFallback.h, строка 44 · prototype

```
MemoryResource * trio::MemoryMappedFileStreamFallback::getMemoryResource()
```

[Разбор связанной реализации](symbols-0092.md#sym-91008)

<a id="sym-91027"></a>

## trio::__anon5ce9f6f00111::getFileSizeUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 44 · function

```
std::uint64_t trio::__anon5ce9f6f00111::getFileSizeUnix(const NativeCharacter * path)
```

AST · строки 44–50

```
45 Объявляет — struct stat st{};
46 Если (::stat(path, &st) != 0)
47   Возвращает 0ul
49 Возвращает static_cast<std::uint64_t>(st.st_size)
```

<a id="sym-91028"></a>

## trio::__anon5ce9f6f00111::getPageSizeUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 52 · function

```
std::uint64_t trio::__anon5ce9f6f00111::getPageSizeUnix()
```

AST · строки 52–58

```
53 Ветка препроцессора — #ifdef TRIO_PAGE_SIZE_UNIX
54   Возвращает static_cast<std::uint64_t>(TRIO_PAGE_SIZE_UNIX)
55   Ветка препроцессора — #else
56     Возвращает static_cast<std::uint64_t>(sysconf(_SC_PAGE_SIZE))
```

<a id="sym-91029"></a>

## trio::__anon5ce9f6f00111::alignOffsetUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 60 · function

```
std::uint64_t trio::__anon5ce9f6f00111::alignOffsetUnix(std::uint64_t offset)
```

AST · строки 60–63

```
61 Объявляет — const std::uint64_t pageSize = getPageSizeUnix();
62 Возвращает offset / pageSize * pageSize
```

<a id="sym-91030"></a>

## trio::__anon5ce9f6f00111::MemoryReaderUnix::MemoryReaderUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 67 · function

```
trio::__anon5ce9f6f00111::MemoryReaderUnix::MemoryReaderUnix(const char * source_)
```

AST · строки 67–69

```
67 Инициализирует — : source{source_}
68 Пустое тело функции.
```

<a id="sym-91031"></a>

## trio::__anon5ce9f6f00111::MemoryReaderUnix::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 71 · function

```
std::size_t trio::__anon5ce9f6f00111::MemoryReaderUnix::read(char * destination,std::size_t size)
```

AST · строки 71–75

```
72 Вызывает std::memcpy(destination, source, size)
73 Обновляет source операцией += с size
74 Возвращает size
```

<a id="sym-91032"></a>

## trio::__anon5ce9f6f00111::MemoryReaderUnix::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 77 · function

```
std::size_t trio::__anon5ce9f6f00111::MemoryReaderUnix::read(Writable * destination,std::size_t size)
```

AST · строки 77–81

```
78 Вызывает destination->write(source, size)
79 Обновляет source операцией += с size
80 Возвращает size
```

<a id="sym-91033"></a>

## trio::__anon5ce9f6f00111::MemoryWriterUnix::MemoryWriterUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 89 · function

```
trio::__anon5ce9f6f00111::MemoryWriterUnix::MemoryWriterUnix(char * destination_)
```

AST · строки 89–91

```
89 Инициализирует — : destination{destination_}
90 Пустое тело функции.
```

<a id="sym-91034"></a>

## trio::__anon5ce9f6f00111::MemoryWriterUnix::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 93 · function

```
std::size_t trio::__anon5ce9f6f00111::MemoryWriterUnix::write(const char * source,std::size_t size)
```

AST · строки 93–97

```
94 Вызывает std::memcpy(destination, source, size)
95 Обновляет destination операцией += с size
96 Возвращает size
```

<a id="sym-91035"></a>

## trio::__anon5ce9f6f00111::MemoryWriterUnix::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 99 · function

```
std::size_t trio::__anon5ce9f6f00111::MemoryWriterUnix::write(Readable * source,std::size_t size)
```

AST · строки 99–103

```
100 Вызывает source->read(destination, size)
101 Обновляет destination операцией += с size
102 Возвращает size
```

<a id="sym-91036"></a>

## trio::MemoryMappedFileStreamUnix::MemoryMappedFileStreamUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 111 · function

```
trio::MemoryMappedFileStreamUnix::MemoryMappedFileStreamUnix(const char * path_,AccessMode accessMode_,MemoryResource * memRes_)
```

AST · строки 111–123

```
111 Инициализирует — : filePath{NativeStringConverter::from(path_, memRes_)}, fileAccessMode{accessMode_}, memRes{memRes_}, file{-1}, data{nullptr}, position{}, fileSize{getFileSizeUnix(filePath.c_str())}, viewOffset{}, viewSize{}, delayedMapping{false}, dirty{false}
122 Пустое тело функции.
```

<a id="sym-91037"></a>

## trio::MemoryMappedFileStreamUnix::~MemoryMappedFileStreamUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 125 · function

```
trio::MemoryMappedFileStreamUnix::~MemoryMappedFileStreamUnix()
```

Передаёт управление MemoryMappedFileStreamUnix::close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 125–127

```
126 Вызывает MemoryMappedFileStreamUnix::close()
```

<a id="sym-91038"></a>

## trio::MemoryMappedFileStreamUnix::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 129 · function

```
MemoryResource * trio::MemoryMappedFileStreamUnix::getMemoryResource()
```

AST · строки 129–131

```
130 Возвращает memRes
```

<a id="sym-91039"></a>

## trio::MemoryMappedFileStreamUnix::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 133 · function

```
std::uint64_t trio::MemoryMappedFileStreamUnix::size()
```

AST · строки 133–135

```
134 Возвращает fileSize
```

<a id="sym-91040"></a>

## trio::MemoryMappedFileStreamUnix::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 137 · function

```
void trio::MemoryMappedFileStreamUnix::open()
```

AST · строки 137–178

```
138 Вызывает status->reset()
139 Если (file != -1)
140   Вызывает status->set(AlreadyOpenError, filePath.c_str())
141   Завершает вызов без значения
144 Записывает в delayedMapping значение false
146 Вызывает openFile()
147 Если (file == -1)
148   Вызывает status->set(OpenError, filePath.c_str())
149   Завершает вызов без значения
152 Объявляет — struct stat st{};
153 Если (::fstat(file, &st) != 0)
154   Записывает в fileSize значение 0ul
155   Вызывает closeFile()
156   Вызывает status->set(OpenError, filePath.c_str())
157   Завершает вызов без значения
160 Записывает в fileSize значение static_cast<std::uint64_t>(st.st_size)
162 Записывает в delayedMapping значение (fileSize == 0ul)
163 Если (delayedMapping)
164   Завершает вызов без значения
167 Вызывает mapFile(0ul, fileSize)
168 Если (data == reinterpret_cast<void*>(-1))
169   Вызывает status->set(OpenError, filePath.c_str())
170   Записывает в delayedMapping значение false
171   Вызывает unmapFile()
172   Вызывает closeFile()
173   Завершает вызов без значения
176 Вызывает MemoryMappedFileStreamUnix::seek(0ul)
177 Записывает в dirty значение false
```

<a id="sym-91041"></a>

## trio::MemoryMappedFileStreamUnix::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 180 · function

```
void trio::MemoryMappedFileStreamUnix::close()
```

AST · строки 180–186

```
181 Записывает в delayedMapping значение false
183 Вызывает flush()
184 Вызывает unmapFile()
185 Вызывает closeFile()
```

<a id="sym-91042"></a>

## trio::MemoryMappedFileStreamUnix::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 188 · function

```
std::uint64_t trio::MemoryMappedFileStreamUnix::tell()
```

AST · строки 188–190

```
189 Возвращает position
```

<a id="sym-91043"></a>

## trio::MemoryMappedFileStreamUnix::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 192 · function

```
void trio::MemoryMappedFileStreamUnix::seek(std::uint64_t position_)
```

AST · строки 192–208

```
193 Объявляет — const bool seekable = ((position_ == 0ul) || (position_ <= size())) && (data != nullptr);
194 Если (!seekable)
195   Вызывает status->set(SeekError, filePath.c_str())
196   Завершает вызов без значения
199 Записывает в position значение position_
200 Если ((position < viewOffset) || (position >= (viewOffset + viewSize)))
201   Вызывает flush()
202   Если (dirty)
203     Завершает вызов без значения
205   Вызывает unmapFile()
206   Вызывает mapFile(position, fileSize - position)
```

<a id="sym-91044"></a>

## trio::MemoryMappedFileStreamUnix::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 210 · function

```
std::size_t trio::MemoryMappedFileStreamUnix::read(char * destination,std::size_t size)
```

AST · строки 210–218

```
211 Если (destination == nullptr)
212   Вызывает status->set(ReadError, filePath.c_str())
213   Возвращает 0ul
216 Объявляет — MemoryWriterUnix writer{destination};
217 Возвращает read(&writer, size)
```

<a id="sym-91045"></a>

## trio::MemoryMappedFileStreamUnix::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 220 · function

```
std::size_t trio::MemoryMappedFileStreamUnix::read(Writable * destination,std::size_t size)
```

AST · строки 220–283

```
221 Если ((destination == nullptr) || !contains(fileAccessMode, AccessMode::Read))
222   Вызывает status->set(ReadError, filePath.c_str())
223   Возвращает 0ul
226 Если (data == nullptr)
227   Если (!delayedMapping)
228     Вызывает status->set(ReadError, filePath.c_str())
230   Возвращает 0ul
233 Объявляет — const std::uint64_t bytesAvailable = fileSize - position;
234 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
235   Операция — #pragma GCC diagnostic push
236   Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
238 Объявляет — const std::size_t bytesToRead = static_cast<std::size_t>(std::min(static_cast<std::uint64_t>(size), bytesAvailable));
239 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
240   Операция — #pragma GCC diagnostic pop
242 Объявляет — std::size_t bytesRead = 0ul;
244 Цикл с условием — while (bytesRead != bytesToRead)
245   Объявляет — const std::size_t bytesRemaining = bytesToRead - bytesRead;
246   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
247     Операция — #pragma GCC diagnostic push
248     Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
250   Объявляет — std::size_t viewPosition = static_cast<std::size_t>(position - viewOffset);
251   Объявляет — std::size_t bytesReadable = static_cast<std::size_t>(viewSize - viewPosition);
252   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
253     Операция — #pragma GCC diagnostic pop
257   Если (bytesReadable == 0ul)
258     Вызывает unmapFile()
259     Вызывает mapFile(position, fileSize - position)
260     Если (data == nullptr)
262       Вызывает status->set(ReadError, filePath.c_str())
263       Выходит из ближайшего цикла или switch — break;
265     Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
266       Операция — #pragma GCC diagnostic push
267       Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
269     Записывает в viewPosition значение static_cast<std::size_t>(position - viewOffset)
270     Записывает в bytesReadable значение static_cast<std::size_t>(viewSize - viewPosition)
271     Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
272       Операция — #pragma GCC diagnostic pop
276   Объявляет — const std::size_t chunkSize = std::min(bytesRemaining, bytesReadable);
277   Объявляет — const std::size_t chunkCopied = destination->write(static_cast<char*>(data) + viewPosition, chunkSize);
278   Обновляет bytesRead операцией += с chunkCopied
279   Обновляет position операцией += с chunkCopied
282 Возвращает bytesRead
```

<a id="sym-91046"></a>

## trio::MemoryMappedFileStreamUnix::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 285 · function

```
std::size_t trio::MemoryMappedFileStreamUnix::write(const char * source,std::size_t size)
```

AST · строки 285–293

```
286 Если (source == nullptr)
287   Вызывает status->set(WriteError, filePath.c_str())
288   Возвращает 0ul
291 Объявляет — MemoryReaderUnix reader{source};
292 Возвращает write(&reader, size)
```

<a id="sym-91047"></a>

## trio::MemoryMappedFileStreamUnix::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 295 · function

```
std::size_t trio::MemoryMappedFileStreamUnix::write(Readable * source,std::size_t size)
```

AST · строки 295–365

```
296 Если ((source == nullptr) || !contains(fileAccessMode, AccessMode::Write))
297   Вызывает status->set(WriteError, filePath.c_str())
298   Возвращает 0ul
301 Если ((data == nullptr) && !delayedMapping)
302   Вызывает status->set(WriteError, filePath.c_str())
303   Возвращает 0ul
306 Если (size == 0ul)
307   Возвращает 0ul
310 Если (position + size > fileSize)
311   Вызывает resize(position + size)
312   Если (fileSize != (position + size))
314     Возвращает 0ul
318 Объявляет — std::size_t bytesWritten = 0ul;
320 Цикл с условием — while (bytesWritten != size)
321   Объявляет — const std::size_t bytesRemaining = size - bytesWritten;
322   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
323     Операция — #pragma GCC diagnostic push
324     Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
326   Объявляет — std::size_t viewPosition = static_cast<std::size_t>(position - viewOffset);
327   Объявляет — std::size_t bytesWritable = static_cast<std::size_t>(viewSize - viewPosition);
328   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
329     Операция — #pragma GCC diagnostic pop
333   Если (bytesWritable == 0ul)
334     Вызывает flush()
335     Если (dirty)
336       Выходит из ближайшего цикла или switch — break;
338     Вызывает unmapFile()
339     Вызывает mapFile(position, fileSize - position)
340     Если (data == nullptr)
342       Вызывает status->set(WriteError, filePath.c_str())
343       Выходит из ближайшего цикла или switch — break;
345     Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
346       Операция — #pragma GCC diagnostic push
347       Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
349     Записывает в viewPosition значение static_cast<std::size_t>(position - viewOffset)
350     Записывает в bytesWritable значение static_cast<std::size_t>(viewSize - viewPosition)
351     Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
352       Операция — #pragma GCC diagnostic pop
356   Объявляет — const std::size_t chunkSize = std::min(bytesRemaining, bytesWritable);
357   Объявляет — const std::size_t chunkCopied = source->read(static_cast<char*>(data) + viewPosition, chunkSize);
358   Обновляет bytesWritten операцией += с chunkCopied
359   Обновляет position операцией += с chunkCopied
362 Записывает в dirty значение (bytesWritten > 0ul)
364 Возвращает bytesWritten
```

<a id="sym-91048"></a>

## trio::MemoryMappedFileStreamUnix::flush

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 367 · function

```
void trio::MemoryMappedFileStreamUnix::flush()
```

AST · строки 367–375

```
368 Если (data != nullptr)
369   Если (::msync(data, viewSize, MS_SYNC) != 0)
370     Вызывает status->set(WriteError, filePath.c_str())
371     Завершает вызов без значения
374 Записывает в dirty значение false
```

<a id="sym-91049"></a>

## trio::MemoryMappedFileStreamUnix::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 377 · function

```
void trio::MemoryMappedFileStreamUnix::resize(std::uint64_t size)
```

AST · строки 377–402

```
378 Если (fileAccessMode == AccessMode::Read)
379   Вызывает status->set(WriteError, filePath.c_str())
380   Завершает вызов без значения
383 Вызывает flush()
384 Если (dirty)
385   Завершает вызов без значения
388 Вызывает unmapFile()
389 Вызывает resizeFile(size)
390 Если (fileSize != size)
391   Вызывает status->set(WriteError, filePath.c_str())
392   Завершает вызов без значения
397 Вызывает mapFile(position, fileSize - position)
398 Если (data == nullptr)
399   Вызывает status->set(WriteError, filePath.c_str())
400   Завершает вызов без значения
```

<a id="sym-91050"></a>

## trio::MemoryMappedFileStreamUnix::openFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 404 · function

```
void trio::MemoryMappedFileStreamUnix::openFile()
```

AST · строки 404–417

```
405 Объявляет — int openFlags{};
406 Если (fileAccessMode == AccessMode::ReadWrite)
407   Записывает в openFlags значение O_RDWR | O_CREAT
408 Иначе
408   Если (fileAccessMode == AccessMode::Read)
409     Записывает в openFlags значение O_RDONLY
410   Иначе
410     Если (fileAccessMode == AccessMode::Write)
412       Записывает в openFlags значение O_RDWR | O_CREAT
415 Объявляет — const int mode = (S_IRUSR | S_IWUSR | S_IRGRP | S_IROTH);
416 Записывает в file значение ::open(filePath.c_str(), openFlags, mode)
```

<a id="sym-91051"></a>

## trio::MemoryMappedFileStreamUnix::closeFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 419 · function

```
void trio::MemoryMappedFileStreamUnix::closeFile()
```

AST · строки 419–424

```
420 Если (file != -1)
421   Вызывает ::close(file)
422   Записывает в file значение -1
```

<a id="sym-91052"></a>

## trio::MemoryMappedFileStreamUnix::mapFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 426 · function

```
void trio::MemoryMappedFileStreamUnix::mapFile(std::uint64_t offset,std::uint64_t size)
```

AST · строки 426–463

```
427 Объявляет — int prot{};
428 Обновляет prot операцией |= с (contains(fileAccessMode, AccessMode::Write) ? PROT_WRITE : prot)
429 Обновляет prot операцией |= с (contains(fileAccessMode, AccessMode::Read) ? PROT_READ : prot)
431 Объявляет — const int flags = (fileAccessMode == AccessMode::Read ? MAP_PRIVATE : MAP_SHARED);
433 Объявляет — const std::uint64_t alignedOffset = alignOffsetUnix(offset);
435 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
436   Операция — #pragma GCC diagnostic push
437   Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
440 Объявляет — std::size_t safeSize = static_cast<std::size_t>(std::min(static_cast<std::uint64_t>(std::numeric_limits<std::size_t>::max()), size));
443 Записывает в safeSize значение std::max(static_cast<std::size_t>(safeSize + (offset - alignedOffset)), safeSize)
444 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
445   Операция — #pragma GCC diagnostic pop
449 Объявляет — std::size_t nextSize = safeSize;
450 Тело цикла — do
451   Записывает в safeSize значение nextSize
452   Записывает в data значение ::mmap(nullptr, safeSize, prot, flags, file, static_cast<off_t>(alignedOffset))
453   Если (data != reinterpret_cast<void*>(-1))
454     Выходит из ближайшего цикла или switch — break;
456   Записывает в nextSize значение safeSize / 2ul
450 Условие продолжения — (nextSize > minViewSizeUnix)
459 Если (data != reinterpret_cast<void*>(-1))
460   Записывает в viewOffset значение alignedOffset
461   Записывает в viewSize значение safeSize
```

<a id="sym-91053"></a>

## trio::MemoryMappedFileStreamUnix::unmapFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 465 · function

```
void trio::MemoryMappedFileStreamUnix::unmapFile()
```

AST · строки 465–473

```
466 Если (data != nullptr)
467   Вызывает ::munmap(data, viewSize)
468   Записывает в data значение nullptr
471 Записывает в viewOffset значение 0ul
472 Записывает в viewSize значение 0ul
```

<a id="sym-91054"></a>

## trio::MemoryMappedFileStreamUnix::resizeFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.cpp, строка 475 · function

```
void trio::MemoryMappedFileStreamUnix::resizeFile(std::uint64_t size)
```

AST · строки 475–485

```
476 Если (file == -1)
477   Завершает вызов без значения
480 Если (::ftruncate(file, static_cast<off_t>(size)) != 0)
481   Завершает вызов без значения
484 Записывает в fileSize значение size
```

<a id="sym-91055"></a>

## trio::MemoryMappedFileStreamUnix::MemoryMappedFileStreamUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 21 · prototype

```
trio::MemoryMappedFileStreamUnix::MemoryMappedFileStreamUnix(const char * path_,AccessMode accessMode_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0092.md#sym-91036)

<a id="sym-91056"></a>

## trio::MemoryMappedFileStreamUnix::~MemoryMappedFileStreamUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 22 · prototype

```
trio::MemoryMappedFileStreamUnix::~MemoryMappedFileStreamUnix()
```

[Разбор связанной реализации](symbols-0092.md#sym-91037)

<a id="sym-91057"></a>

## trio::MemoryMappedFileStreamUnix::MemoryMappedFileStreamUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 24 · prototype

```
trio::MemoryMappedFileStreamUnix::MemoryMappedFileStreamUnix(const MemoryMappedFileStreamUnix &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-91058"></a>

## trio::MemoryMappedFileStreamUnix::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 25 · prototype

```
MemoryMappedFileStreamUnix & trio::MemoryMappedFileStreamUnix::operator =(const MemoryMappedFileStreamUnix &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-91059"></a>

## trio::MemoryMappedFileStreamUnix::MemoryMappedFileStreamUnix

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 27 · prototype

```
trio::MemoryMappedFileStreamUnix::MemoryMappedFileStreamUnix(MemoryMappedFileStreamUnix &&)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-91060"></a>

## trio::MemoryMappedFileStreamUnix::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 28 · prototype

```
MemoryMappedFileStreamUnix & trio::MemoryMappedFileStreamUnix::operator =(MemoryMappedFileStreamUnix &&)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-91061"></a>

## trio::MemoryMappedFileStreamUnix::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 30 · prototype

```
void trio::MemoryMappedFileStreamUnix::open()
```

[Разбор связанной реализации](symbols-0092.md#sym-91040)

<a id="sym-91062"></a>

## trio::MemoryMappedFileStreamUnix::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 31 · prototype

```
void trio::MemoryMappedFileStreamUnix::close()
```

[Разбор связанной реализации](symbols-0092.md#sym-91041)

<a id="sym-91063"></a>

## trio::MemoryMappedFileStreamUnix::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 32 · prototype

```
std::uint64_t trio::MemoryMappedFileStreamUnix::tell()
```

[Разбор связанной реализации](symbols-0092.md#sym-91042)

<a id="sym-91064"></a>

## trio::MemoryMappedFileStreamUnix::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 33 · prototype

```
void trio::MemoryMappedFileStreamUnix::seek(std::uint64_t position)
```

[Разбор связанной реализации](symbols-0092.md#sym-91043)

<a id="sym-91065"></a>

## trio::MemoryMappedFileStreamUnix::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 34 · prototype

```
std::uint64_t trio::MemoryMappedFileStreamUnix::size()
```

[Разбор связанной реализации](symbols-0092.md#sym-91039)

<a id="sym-91066"></a>

## trio::MemoryMappedFileStreamUnix::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 35 · prototype

```
std::size_t trio::MemoryMappedFileStreamUnix::read(char * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91044)

<a id="sym-91067"></a>

## trio::MemoryMappedFileStreamUnix::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 36 · prototype

```
std::size_t trio::MemoryMappedFileStreamUnix::read(Writable * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91045)

<a id="sym-91068"></a>

## trio::MemoryMappedFileStreamUnix::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 37 · prototype

```
std::size_t trio::MemoryMappedFileStreamUnix::write(const char * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91046)

<a id="sym-91069"></a>

## trio::MemoryMappedFileStreamUnix::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 38 · prototype

```
std::size_t trio::MemoryMappedFileStreamUnix::write(Readable * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91047)

<a id="sym-91070"></a>

## trio::MemoryMappedFileStreamUnix::flush

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 39 · prototype

```
void trio::MemoryMappedFileStreamUnix::flush()
```

[Разбор связанной реализации](symbols-0092.md#sym-91048)

<a id="sym-91071"></a>

## trio::MemoryMappedFileStreamUnix::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 40 · prototype

```
void trio::MemoryMappedFileStreamUnix::resize(std::uint64_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91049)

<a id="sym-91072"></a>

## trio::MemoryMappedFileStreamUnix::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 42 · prototype

```
MemoryResource * trio::MemoryMappedFileStreamUnix::getMemoryResource()
```

[Разбор связанной реализации](symbols-0092.md#sym-91038)

<a id="sym-91073"></a>

## trio::MemoryMappedFileStreamUnix::openFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 45 · prototype

```
void trio::MemoryMappedFileStreamUnix::openFile()
```

[Разбор связанной реализации](symbols-0092.md#sym-91050)

<a id="sym-91074"></a>

## trio::MemoryMappedFileStreamUnix::closeFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 46 · prototype

```
void trio::MemoryMappedFileStreamUnix::closeFile()
```

[Разбор связанной реализации](symbols-0092.md#sym-91051)

<a id="sym-91075"></a>

## trio::MemoryMappedFileStreamUnix::mapFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 47 · prototype

```
void trio::MemoryMappedFileStreamUnix::mapFile(std::uint64_t offset,std::uint64_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91052)

<a id="sym-91076"></a>

## trio::MemoryMappedFileStreamUnix::unmapFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 48 · prototype

```
void trio::MemoryMappedFileStreamUnix::unmapFile()
```

[Разбор связанной реализации](symbols-0092.md#sym-91053)

<a id="sym-91077"></a>

## trio::MemoryMappedFileStreamUnix::resizeFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamUnix.h, строка 49 · prototype

```
void trio::MemoryMappedFileStreamUnix::resizeFile(std::uint64_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91054)

<a id="sym-91078"></a>

## trio::__anona9c45f570111::getFileSizeWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 35 · function

```
std::uint64_t trio::__anona9c45f570111::getFileSizeWindows(const NativeCharacter * path)
```

AST · строки 35–44

```
36 Объявляет — WIN32_FILE_ATTRIBUTE_DATA w32fad;
37 Если (GetFileAttributesEx(path, GetFileExInfoStandard, &w32fad) == 0)
38   Возвращает 0ul
40 Объявляет — ULARGE_INTEGER size;
41 Записывает в size.HighPart значение w32fad.nFileSizeHigh
42 Записывает в size.LowPart значение w32fad.nFileSizeLow
43 Возвращает static_cast<std::uint64_t>(size.QuadPart)
```

<a id="sym-91079"></a>

## trio::__anona9c45f570111::getPageSizeWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 46 · function

```
std::uint64_t trio::__anona9c45f570111::getPageSizeWindows()
```

AST · строки 46–50

```
47 Объявляет — SYSTEM_INFO SystemInfo;
48 Вызывает GetSystemInfo(&SystemInfo)
49 Возвращает SystemInfo.dwAllocationGranularity
```

<a id="sym-91080"></a>

## trio::__anona9c45f570111::alignOffsetWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 52 · function

```
std::uint64_t trio::__anona9c45f570111::alignOffsetWindows(std::uint64_t offset)
```

AST · строки 52–55

```
53 Объявляет — const std::uint64_t pageSize = getPageSizeWindows();
54 Возвращает offset / pageSize * pageSize
```

<a id="sym-91081"></a>

## trio::__anona9c45f570111::MemoryReaderWindows::MemoryReaderWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 59 · function

```
trio::__anona9c45f570111::MemoryReaderWindows::MemoryReaderWindows(const char * source_)
```

AST · строки 59–61

```
59 Инициализирует — : source{source_}
60 Пустое тело функции.
```

<a id="sym-91082"></a>

## trio::__anona9c45f570111::MemoryReaderWindows::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 63 · function

```
std::size_t trio::__anona9c45f570111::MemoryReaderWindows::read(char * destination,std::size_t size)
```

AST · строки 63–67

```
64 Вызывает CopyMemory(destination, source, size)
65 Обновляет source операцией += с size
66 Возвращает size
```

<a id="sym-91083"></a>

## trio::__anona9c45f570111::MemoryReaderWindows::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 69 · function

```
std::size_t trio::__anona9c45f570111::MemoryReaderWindows::read(Writable * destination,std::size_t size)
```

AST · строки 69–73

```
70 Вызывает destination->write(source, size)
71 Обновляет source операцией += с size
72 Возвращает size
```

<a id="sym-91084"></a>

## trio::__anona9c45f570111::MemoryWriterWindows::MemoryWriterWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 81 · function

```
trio::__anona9c45f570111::MemoryWriterWindows::MemoryWriterWindows(char * destination_)
```

AST · строки 81–83

```
81 Инициализирует — : destination{destination_}
82 Пустое тело функции.
```

<a id="sym-91085"></a>

## trio::__anona9c45f570111::MemoryWriterWindows::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 85 · function

```
std::size_t trio::__anona9c45f570111::MemoryWriterWindows::write(const char * source,std::size_t size)
```

AST · строки 85–89

```
86 Вызывает CopyMemory(destination, source, size)
87 Обновляет destination операцией += с size
88 Возвращает size
```

<a id="sym-91086"></a>

## trio::__anona9c45f570111::MemoryWriterWindows::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 91 · function

```
std::size_t trio::__anona9c45f570111::MemoryWriterWindows::write(Readable * source,std::size_t size)
```

AST · строки 91–95

```
92 Вызывает source->read(destination, size)
93 Обновляет destination операцией += с size
94 Возвращает size
```

<a id="sym-91087"></a>

## trio::MemoryMappedFileStreamWindows::MemoryMappedFileStreamWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 103 · function

```
trio::MemoryMappedFileStreamWindows::MemoryMappedFileStreamWindows(const char * path_,AccessMode accessMode_,MemoryResource * memRes_)
```

AST · строки 103–116

```
103 Инициализирует — : filePath{NativeStringConverter::from(path_, memRes_)}, fileAccessMode{accessMode_}, memRes{memRes_}, file{INVALID_HANDLE_VALUE}, mapping{nullptr}, data{nullptr}, position{}, fileSize{getFileSizeWindows(filePath.c_str())}, viewOffset{}, viewSize{}, delayedMapping{false}, dirty{false}
115 Пустое тело функции.
```

<a id="sym-91088"></a>

## trio::MemoryMappedFileStreamWindows::~MemoryMappedFileStreamWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 118 · function

```
trio::MemoryMappedFileStreamWindows::~MemoryMappedFileStreamWindows()
```

AST · строки 118–123

```
119 Записывает в delayedMapping значение false
120 Вызывает flush()
121 Вызывает unmapFile()
122 Вызывает closeFile()
```

<a id="sym-91089"></a>

## trio::MemoryMappedFileStreamWindows::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 125 · function

```
MemoryResource * trio::MemoryMappedFileStreamWindows::getMemoryResource()
```

AST · строки 125–127

```
126 Возвращает memRes
```

<a id="sym-91090"></a>

## trio::MemoryMappedFileStreamWindows::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 129 · function

```
std::uint64_t trio::MemoryMappedFileStreamWindows::size()
```

AST · строки 129–131

```
130 Возвращает fileSize
```

<a id="sym-91091"></a>

## trio::MemoryMappedFileStreamWindows::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 133 · function

```
void trio::MemoryMappedFileStreamWindows::open()
```

AST · строки 133–176

```
134 Вызывает status->reset()
135 Если (file != INVALID_HANDLE_VALUE)
136   Вызывает status->set(AlreadyOpenError, filePath.c_str())
137   Завершает вызов без значения
140 Записывает в delayedMapping значение false
142 Вызывает openFile()
143 Если (file == INVALID_HANDLE_VALUE)
144   Вызывает status->set(OpenError, filePath.c_str())
145   Завершает вызов без значения
149 Объявляет — LARGE_INTEGER size{};
150 Если (GetFileSizeEx(file, &size) == 0)
151   Записывает в fileSize значение 0ul
152   Вызывает closeFile()
153   Вызывает status->set(OpenError, filePath.c_str())
154   Завершает вызов без значения
157 Записывает в fileSize значение static_cast<std::uint64_t>(size.QuadPart)
159 Записывает в delayedMapping значение (fileSize == 0ul)
160 Если (delayedMapping)
161   Завершает вызов без значения
165 Вызывает mapFile(0ul, fileSize)
166 Если (data == nullptr)
167   Вызывает status->set(OpenError, filePath.c_str())
168   Записывает в delayedMapping значение false
169   Вызывает unmapFile()
170   Вызывает closeFile()
171   Завершает вызов без значения
174 Вызывает seek(0ul)
175 Записывает в dirty значение false
```

<a id="sym-91092"></a>

## trio::MemoryMappedFileStreamWindows::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 178 · function

```
void trio::MemoryMappedFileStreamWindows::close()
```

AST · строки 178–184

```
179 Записывает в delayedMapping значение false
181 Вызывает flush()
182 Вызывает unmapFile()
183 Вызывает closeFile()
```

<a id="sym-91093"></a>

## trio::MemoryMappedFileStreamWindows::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 186 · function

```
std::uint64_t trio::MemoryMappedFileStreamWindows::tell()
```

AST · строки 186–188

```
187 Возвращает position
```

<a id="sym-91094"></a>

## trio::MemoryMappedFileStreamWindows::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 190 · function

```
void trio::MemoryMappedFileStreamWindows::seek(std::uint64_t position_)
```

AST · строки 190–206

```
191 Объявляет — const bool seekable = ((position_ == 0ul) || (position_ <= size())) && (data != nullptr);
192 Если (!seekable)
193   Вызывает status->set(SeekError, filePath.c_str())
194   Завершает вызов без значения
197 Записывает в position значение position_
198 Если ((position < viewOffset) || (position >= (viewOffset + viewSize)))
199   Вызывает flush()
200   Если (dirty)
201     Завершает вызов без значения
203   Вызывает unmapFile()
204   Вызывает mapFile(position, fileSize - position)
```

<a id="sym-91095"></a>

## trio::MemoryMappedFileStreamWindows::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 208 · function

```
std::size_t trio::MemoryMappedFileStreamWindows::read(char * destination,std::size_t size)
```

AST · строки 208–216

```
209 Если (destination == nullptr)
210   Вызывает status->set(ReadError, filePath.c_str())
211   Возвращает 0ul
214 Объявляет — MemoryWriterWindows writer{destination};
215 Возвращает read(&writer, size)
```

<a id="sym-91096"></a>

## trio::MemoryMappedFileStreamWindows::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 218 · function

```
std::size_t trio::MemoryMappedFileStreamWindows::read(Writable * destination,std::size_t size)
```

AST · строки 218–260

```
219 Если ((destination == nullptr) || !contains(fileAccessMode, AccessMode::Read))
220   Вызывает status->set(ReadError, filePath.c_str())
221   Возвращает 0ul
224 Если (data == nullptr)
225   Если (!delayedMapping)
226     Вызывает status->set(ReadError, filePath.c_str())
228   Возвращает 0ul
231 Объявляет — const std::uint64_t bytesAvailable = fileSize - position;
232 Объявляет — const std::size_t bytesToRead = static_cast<std::size_t>(std::min(static_cast<std::uint64_t>(size), bytesAvailable));
233 Объявляет — std::size_t bytesRead = 0ul;
235 Цикл с условием — while (bytesRead != bytesToRead)
236   Объявляет — const std::size_t bytesRemaining = bytesToRead - bytesRead;
237   Объявляет — std::size_t viewPosition = static_cast<std::size_t>(position - viewOffset);
238   Объявляет — std::size_t bytesReadable = static_cast<std::size_t>(viewSize - viewPosition);
241   Если (bytesReadable == 0ul)
242     Вызывает unmapFile()
243     Вызывает mapFile(position, fileSize - position)
244     Если (data == nullptr)
246       Вызывает status->set(ReadError, filePath.c_str())
247       Выходит из ближайшего цикла или switch — break;
249     Записывает в viewPosition значение static_cast<std::size_t>(position - viewOffset)
250     Записывает в bytesReadable значение static_cast<std::size_t>(viewSize - viewPosition)
253   Объявляет — const std::size_t chunkSize = std::min(bytesRemaining, bytesReadable);
254   Объявляет — const std::size_t chunkCopied = destination->write(static_cast<char*>(data) + viewPosition, chunkSize);
255   Обновляет bytesRead операцией += с chunkCopied
256   Обновляет position операцией += с chunkCopied
259 Возвращает bytesRead
```

<a id="sym-91097"></a>

## trio::MemoryMappedFileStreamWindows::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 262 · function

```
std::size_t trio::MemoryMappedFileStreamWindows::write(const char * source,std::size_t size)
```

AST · строки 262–270

```
263 Если (source == nullptr)
264   Вызывает status->set(WriteError, filePath.c_str())
265   Возвращает 0ul
268 Объявляет — MemoryReaderWindows reader{source};
269 Возвращает write(&reader, size)
```

<a id="sym-91098"></a>

## trio::MemoryMappedFileStreamWindows::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 272 · function

```
std::size_t trio::MemoryMappedFileStreamWindows::write(Readable * source,std::size_t size)
```

AST · строки 272–328

```
273 Если ((source == nullptr) || !contains(fileAccessMode, AccessMode::Write))
274   Вызывает status->set(WriteError, filePath.c_str())
275   Возвращает 0ul
278 Если ((data == nullptr) && !delayedMapping)
279   Вызывает status->set(WriteError, filePath.c_str())
280   Возвращает 0ul
283 Если (size == 0ul)
284   Возвращает 0ul
287 Если (position + size > fileSize)
288   Вызывает resize(position + size)
289   Если (fileSize != (position + size))
291     Возвращает 0ul
295 Объявляет — std::size_t bytesWritten = 0ul;
297 Цикл с условием — while (bytesWritten != size)
298   Объявляет — const std::size_t bytesRemaining = size - bytesWritten;
299   Объявляет — std::size_t viewPosition = static_cast<std::size_t>(position - viewOffset);
300   Объявляет — std::size_t bytesWritable = static_cast<std::size_t>(viewSize - viewPosition);
303   Если (bytesWritable == 0ul)
304     Вызывает flush()
305     Если (dirty)
306       Выходит из ближайшего цикла или switch — break;
308     Вызывает unmapFile()
309     Вызывает mapFile(position, fileSize - position)
310     Если (data == nullptr)
312       Вызывает status->set(WriteError, filePath.c_str())
313       Выходит из ближайшего цикла или switch — break;
315     Записывает в viewPosition значение static_cast<std::size_t>(position - viewOffset)
316     Записывает в bytesWritable значение static_cast<std::size_t>(viewSize - viewPosition)
319   Объявляет — const std::size_t chunkSize = std::min(bytesRemaining, bytesWritable);
320   Объявляет — const std::size_t chunkCopied = source->read(static_cast<char*>(data) + viewPosition, chunkSize);
321   Обновляет bytesWritten операцией += с chunkCopied
322   Обновляет position операцией += с chunkCopied
325 Записывает в dirty значение (bytesWritten > 0ul)
327 Возвращает bytesWritten
```

<a id="sym-91099"></a>

## trio::MemoryMappedFileStreamWindows::flush

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 330 · function

```
void trio::MemoryMappedFileStreamWindows::flush()
```

AST · строки 330–338

```
331 Если ((data != nullptr) && (fileAccessMode != AccessMode::Read))
332   Если (!FlushViewOfFile(data, 0ul))
333     Вызывает status->set(WriteError, filePath.c_str())
334     Завершает вызов без значения
337 Записывает в dirty значение false
```

<a id="sym-91100"></a>

## trio::MemoryMappedFileStreamWindows::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 340 · function

```
void trio::MemoryMappedFileStreamWindows::resize(std::uint64_t size)
```

AST · строки 340–365

```
341 Если (fileAccessMode == AccessMode::Read)
342   Вызывает status->set(WriteError, filePath.c_str())
343   Завершает вызов без значения
346 Вызывает flush()
347 Если (dirty)
348   Завершает вызов без значения
351 Вызывает unmapFile()
353 Вызывает resizeFile(size)
354 Если (fileSize != size)
355   Вызывает status->set(WriteError, filePath.c_str())
356   Завершает вызов без значения
360 Вызывает mapFile(position, fileSize - position)
361 Если (data == nullptr)
362   Вызывает status->set(WriteError, filePath.c_str())
363   Завершает вызов без значения
```

<a id="sym-91101"></a>

## trio::MemoryMappedFileStreamWindows::openFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 367 · function

```
void trio::MemoryMappedFileStreamWindows::openFile()
```

AST · строки 367–383

```
368 Объявляет — DWORD access{GENERIC_READ};
369 Обновляет access операцией |= с (contains(fileAccessMode, AccessMode::Write) ? GENERIC_WRITE : access)
372 Объявляет — DWORD sharing{};
375 Объявляет — DWORD creationDisposition{};
376 Если (fileAccessMode == AccessMode::Read)
377   Записывает в creationDisposition значение static_cast<DWORD>(OPEN_EXISTING)
378 Иначе
379   Записывает в creationDisposition значение static_cast<DWORD>(OPEN_ALWAYS)
382 Записывает в file значение CreateFile(filePath.c_str(), access, sharing, nullptr, creationDisposition, FILE_ATTRIBUTE_NORMAL, nullptr)
```

<a id="sym-91102"></a>

## trio::MemoryMappedFileStreamWindows::closeFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 385 · function

```
void trio::MemoryMappedFileStreamWindows::closeFile()
```

AST · строки 385–390

```
386 Если (file != INVALID_HANDLE_VALUE)
387   Вызывает CloseHandle(file)
388   Записывает в file значение INVALID_HANDLE_VALUE
```

<a id="sym-91103"></a>

## trio::MemoryMappedFileStreamWindows::mapFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 392 · function

```
void trio::MemoryMappedFileStreamWindows::mapFile(std::uint64_t offset,std::uint64_t size)
```

AST · строки 392–429

```
394 Объявляет — const auto protect = static_cast<DWORD>(contains(fileAccessMode, AccessMode::Write) ? PAGE_READWRITE : PAGE_READONLY);
395 Записывает в mapping значение CreateFileMapping(file, nullptr, protect, 0u, 0u, nullptr)
396 Если (mapping == nullptr)
397   Завершает вызов без значения
401 Объявляет — DWORD desiredAccess{};
402 Обновляет desiredAccess операцией |= с (contains(fileAccessMode, AccessMode::Write) ? FILE_MAP_WRITE : desiredAccess)
403 Обновляет desiredAccess операцией |= с (contains(fileAccessMode, AccessMode::Read) ? FILE_MAP_READ : desiredAccess)
405 Объявляет — ULARGE_INTEGER alignedOffset{};
406 Записывает в alignedOffset.QuadPart значение static_cast<decltype(alignedOffset.QuadPart)>(alignOffsetWindows(offset))
409 Объявляет — std::size_t safeSize = static_cast<std::size_t>(std::min(static_cast<std::uint64_t>(std::numeric_limits<std::size_t>::max()), size));
412 Записывает в safeSize значение std::max(static_cast<std::size_t>(safeSize + (offset - alignedOffset.QuadPart)), safeSize)
415 Объявляет — std::size_t nextSize = safeSize;
416 Тело цикла — do
417   Записывает в safeSize значение nextSize
418   Записывает в data значение MapViewOfFile(mapping, desiredAccess, alignedOffset.HighPart, alignedOffset.LowPart, safeSize)
419   Если (data != nullptr)
420     Выходит из ближайшего цикла или switch — break;
422   Записывает в nextSize значение safeSize / 2ul
416 Условие продолжения — (nextSize > minViewSizeWindows)
425 Если (data != nullptr)
426   Записывает в viewOffset значение alignedOffset.QuadPart
427   Записывает в viewSize значение safeSize
```

<a id="sym-91104"></a>

## trio::MemoryMappedFileStreamWindows::unmapFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 431 · function

```
void trio::MemoryMappedFileStreamWindows::unmapFile()
```

AST · строки 431–444

```
432 Если (data != nullptr)
433   Вызывает UnmapViewOfFile(data)
434   Записывает в data значение nullptr
437 Если (mapping != nullptr)
438   Вызывает CloseHandle(mapping)
439   Записывает в mapping значение nullptr
442 Записывает в viewOffset значение 0ul
443 Записывает в viewSize значение 0ul
```

<a id="sym-91105"></a>

## trio::MemoryMappedFileStreamWindows::resizeFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.cpp, строка 446 · function

```
void trio::MemoryMappedFileStreamWindows::resizeFile(std::uint64_t size)
```

AST · строки 446–464

```
447 Если (file == INVALID_HANDLE_VALUE)
448   Завершает вызов без значения
452 Объявляет — LARGE_INTEGER moveBy{};
453 Записывает в moveBy.QuadPart значение static_cast<decltype(moveBy.QuadPart)>(size)
454 Если (SetFilePointerEx(file, moveBy, nullptr, FILE_BEGIN) == 0)
455   Завершает вызов без значения
459 Если (SetEndOfFile(file) == 0)
460   Завершает вызов без значения
463 Записывает в fileSize значение size
```

<a id="sym-91106"></a>

## trio::MemoryMappedFileStreamWindows::MemoryMappedFileStreamWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 23 · prototype

```
trio::MemoryMappedFileStreamWindows::MemoryMappedFileStreamWindows(const char * path_,AccessMode accessMode_,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0092.md#sym-91087)

<a id="sym-91107"></a>

## trio::MemoryMappedFileStreamWindows::~MemoryMappedFileStreamWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 24 · prototype

```
trio::MemoryMappedFileStreamWindows::~MemoryMappedFileStreamWindows()
```

[Разбор связанной реализации](symbols-0092.md#sym-91088)

<a id="sym-91108"></a>

## trio::MemoryMappedFileStreamWindows::MemoryMappedFileStreamWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 26 · prototype

```
trio::MemoryMappedFileStreamWindows::MemoryMappedFileStreamWindows(const MemoryMappedFileStreamWindows &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-91109"></a>

## trio::MemoryMappedFileStreamWindows::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 27 · prototype

```
MemoryMappedFileStreamWindows & trio::MemoryMappedFileStreamWindows::operator =(const MemoryMappedFileStreamWindows &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-91110"></a>

## trio::MemoryMappedFileStreamWindows::MemoryMappedFileStreamWindows

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 29 · prototype

```
trio::MemoryMappedFileStreamWindows::MemoryMappedFileStreamWindows(MemoryMappedFileStreamWindows &&)
```

Явное объявление · строки 29–29

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-91111"></a>

## trio::MemoryMappedFileStreamWindows::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 30 · prototype

```
MemoryMappedFileStreamWindows & trio::MemoryMappedFileStreamWindows::operator =(MemoryMappedFileStreamWindows &&)
```

Явное объявление · строки 30–30

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-91112"></a>

## trio::MemoryMappedFileStreamWindows::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 32 · prototype

```
void trio::MemoryMappedFileStreamWindows::open()
```

[Разбор связанной реализации](symbols-0092.md#sym-91091)

<a id="sym-91113"></a>

## trio::MemoryMappedFileStreamWindows::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 33 · prototype

```
void trio::MemoryMappedFileStreamWindows::close()
```

[Разбор связанной реализации](symbols-0092.md#sym-91092)

<a id="sym-91114"></a>

## trio::MemoryMappedFileStreamWindows::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 34 · prototype

```
std::uint64_t trio::MemoryMappedFileStreamWindows::tell()
```

[Разбор связанной реализации](symbols-0092.md#sym-91093)

<a id="sym-91115"></a>

## trio::MemoryMappedFileStreamWindows::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 35 · prototype

```
void trio::MemoryMappedFileStreamWindows::seek(std::uint64_t position)
```

[Разбор связанной реализации](symbols-0092.md#sym-91094)

<a id="sym-91116"></a>

## trio::MemoryMappedFileStreamWindows::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 36 · prototype

```
std::uint64_t trio::MemoryMappedFileStreamWindows::size()
```

[Разбор связанной реализации](symbols-0092.md#sym-91090)

<a id="sym-91117"></a>

## trio::MemoryMappedFileStreamWindows::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 37 · prototype

```
std::size_t trio::MemoryMappedFileStreamWindows::read(char * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91095)

<a id="sym-91118"></a>

## trio::MemoryMappedFileStreamWindows::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 38 · prototype

```
std::size_t trio::MemoryMappedFileStreamWindows::read(Writable * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91096)

<a id="sym-91119"></a>

## trio::MemoryMappedFileStreamWindows::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 39 · prototype

```
std::size_t trio::MemoryMappedFileStreamWindows::write(const char * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91097)

<a id="sym-91120"></a>

## trio::MemoryMappedFileStreamWindows::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 40 · prototype

```
std::size_t trio::MemoryMappedFileStreamWindows::write(Readable * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91098)

<a id="sym-91121"></a>

## trio::MemoryMappedFileStreamWindows::flush

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 41 · prototype

```
void trio::MemoryMappedFileStreamWindows::flush()
```

[Разбор связанной реализации](symbols-0092.md#sym-91099)

<a id="sym-91122"></a>

## trio::MemoryMappedFileStreamWindows::resize

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 42 · prototype

```
void trio::MemoryMappedFileStreamWindows::resize(std::uint64_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91100)

<a id="sym-91123"></a>

## trio::MemoryMappedFileStreamWindows::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 44 · prototype

```
MemoryResource * trio::MemoryMappedFileStreamWindows::getMemoryResource()
```

[Разбор связанной реализации](symbols-0092.md#sym-91089)

<a id="sym-91124"></a>

## trio::MemoryMappedFileStreamWindows::openFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 47 · prototype

```
void trio::MemoryMappedFileStreamWindows::openFile()
```

[Разбор связанной реализации](symbols-0092.md#sym-91101)

<a id="sym-91125"></a>

## trio::MemoryMappedFileStreamWindows::closeFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 48 · prototype

```
void trio::MemoryMappedFileStreamWindows::closeFile()
```

[Разбор связанной реализации](symbols-0092.md#sym-91102)

<a id="sym-91126"></a>

## trio::MemoryMappedFileStreamWindows::mapFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 49 · prototype

```
void trio::MemoryMappedFileStreamWindows::mapFile(std::uint64_t offset,std::uint64_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91103)

<a id="sym-91127"></a>

## trio::MemoryMappedFileStreamWindows::unmapFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 50 · prototype

```
void trio::MemoryMappedFileStreamWindows::unmapFile()
```

[Разбор связанной реализации](symbols-0092.md#sym-91104)

<a id="sym-91128"></a>

## trio::MemoryMappedFileStreamWindows::resizeFile

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryMappedFileStreamWindows.h, строка 51 · prototype

```
void trio::MemoryMappedFileStreamWindows::resizeFile(std::uint64_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91105)

<a id="sym-91129"></a>

## trio::__anon2c2583270111::MemoryReader::MemoryReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 24 · function

```
trio::__anon2c2583270111::MemoryReader::MemoryReader(const char * source_)
```

AST · строки 24–26

```
24 Инициализирует — : source{source_}
25 Пустое тело функции.
```

<a id="sym-91130"></a>

## trio::__anon2c2583270111::MemoryReader::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 28 · function

```
std::size_t trio::__anon2c2583270111::MemoryReader::read(char * destination,std::size_t size)
```

AST · строки 28–32

```
29 Вызывает std::memcpy(destination, source, size)
30 Обновляет source операцией += с size
31 Возвращает size
```

<a id="sym-91131"></a>

## trio::__anon2c2583270111::MemoryReader::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 34 · function

```
std::size_t trio::__anon2c2583270111::MemoryReader::read(Writable * destination,std::size_t size)
```

AST · строки 34–38

```
35 Вызывает destination->write(source, size)
36 Обновляет source операцией += с size
37 Возвращает size
```

<a id="sym-91132"></a>

## trio::__anon2c2583270111::MemoryWriter::MemoryWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 46 · function

```
trio::__anon2c2583270111::MemoryWriter::MemoryWriter(char * destination_)
```

AST · строки 46–48

```
46 Инициализирует — : destination{destination_}
47 Пустое тело функции.
```

<a id="sym-91133"></a>

## trio::__anon2c2583270111::MemoryWriter::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 50 · function

```
std::size_t trio::__anon2c2583270111::MemoryWriter::write(const char * source,std::size_t size)
```

AST · строки 50–54

```
51 Вызывает std::memcpy(destination, source, size)
52 Обновляет destination операцией += с size
53 Возвращает size
```

<a id="sym-91134"></a>

## trio::__anon2c2583270111::MemoryWriter::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 56 · function

```
std::size_t trio::__anon2c2583270111::MemoryWriter::write(Readable * source,std::size_t size)
```

AST · строки 56–60

```
57 Вызывает source->read(destination, size)
58 Обновляет destination операцией += с size
59 Возвращает size
```

<a id="sym-91135"></a>

## trio::MemoryStream::~MemoryStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 68 · prototype

```
trio::MemoryStream::~MemoryStream()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-91136"></a>

## trio::MemoryStream::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 70 · function

```
MemoryStream * trio::MemoryStream::create(MemoryResource * memRes)
```

Возвращает результат create с аргументами 0ul, memRes. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–72

```
71 Возвращает create(0ul, memRes)
```

<a id="sym-91137"></a>

## trio::MemoryStream::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 74 · function

```
MemoryStream * trio::MemoryStream::create(std::size_t initialSize,MemoryResource * memRes)
```

AST · строки 74–77

```
75 Объявляет — pma::PolyAllocator<MemoryStreamImpl> alloc{memRes};
76 Возвращает alloc.newObject(initialSize, memRes)
```

<a id="sym-91138"></a>

## trio::MemoryStream::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 79 · function

```
void trio::MemoryStream::destroy(MemoryStream * instance)
```

AST · строки 79–84

```
81 Объявляет — auto stream = static_cast<MemoryStreamImpl*>(instance);
82 Объявляет — pma::PolyAllocator<MemoryStreamImpl> alloc{stream->getMemoryResource()};
83 Вызывает alloc.deleteObject(stream)
```

<a id="sym-91139"></a>

## trio::MemoryStreamImpl::MemoryStreamImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 86 · function

```
trio::MemoryStreamImpl::MemoryStreamImpl(std::size_t initialSize,MemoryResource * memRes_)
```

AST · строки 86–90

```
86 Инициализирует — : data{initialSize, static_cast<char>(0), memRes_}, position{}, memRes{memRes_}
89 Пустое тело функции.
```

<a id="sym-91140"></a>

## trio::MemoryStreamImpl::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 92 · function

```
void trio::MemoryStreamImpl::open()
```

Выполняет присваивание position из 0ul. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 92–94

```
93 Записывает в position значение 0ul
```

<a id="sym-91141"></a>

## trio::MemoryStreamImpl::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 96 · function

```
void trio::MemoryStreamImpl::close()
```

Выполняет присваивание position из 0ul. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 96–98

```
97 Записывает в position значение 0ul
```

<a id="sym-91142"></a>

## trio::MemoryStreamImpl::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 100 · function

```
std::uint64_t trio::MemoryStreamImpl::tell()
```

AST · строки 100–102

```
101 Возвращает position
```

<a id="sym-91143"></a>

## trio::MemoryStreamImpl::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 104 · function

```
void trio::MemoryStreamImpl::seek(std::uint64_t position_)
```

AST · строки 104–117

```
105 Если ((position_ == 0ul) || (position_ <= size()))
106   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
107     Операция — #pragma GCC diagnostic push
108     Операция — #pragma GCC diagnostic ignored "-Wuseless-cast"
110   Записывает в position значение static_cast<std::size_t>(position_)
111   Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
112     Операция — #pragma GCC diagnostic pop
114 Иначе
115   Вызывает status->set(SeekError)
```

<a id="sym-91144"></a>

## trio::MemoryStreamImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 119 · function

```
std::size_t trio::MemoryStreamImpl::read(char * destination,std::size_t size)
```

AST · строки 119–127

```
120 Если (destination == nullptr)
121   Вызывает status->set(ReadError)
122   Возвращает 0ul
125 Объявляет — MemoryWriter writer{destination};
126 Возвращает read(&writer, size)
```

<a id="sym-91145"></a>

## trio::MemoryStreamImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 129 · function

```
std::size_t trio::MemoryStreamImpl::read(Writable * destination,std::size_t size)
```

AST · строки 129–140

```
130 Если (destination == nullptr)
131   Вызывает status->set(ReadError)
132   Возвращает 0ul
135 Объявляет — const std::size_t available = data.size() - position;
136 Объявляет — const std::size_t bytesToRead = std::min(size, available);
137 Объявляет — const std::size_t bytesCopied = (bytesToRead > 0ul ? destination->write(&data[position], bytesToRead) : 0ul);
138 Обновляет position операцией += с bytesCopied
139 Возвращает bytesCopied
```

<a id="sym-91146"></a>

## trio::MemoryStreamImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 142 · function

```
std::size_t trio::MemoryStreamImpl::write(const char * source,std::size_t size)
```

AST · строки 142–150

```
143 Если (source == nullptr)
144   Вызывает status->set(WriteError)
145   Возвращает 0ul
148 Объявляет — MemoryReader reader{source};
149 Возвращает write(&reader, size)
```

<a id="sym-91147"></a>

## trio::MemoryStreamImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 152 · function

```
std::size_t trio::MemoryStreamImpl::write(Readable * source,std::size_t size)
```

AST · строки 152–170

```
153 Если (source == nullptr)
154   Вызывает status->set(WriteError)
155   Возвращает 0ul
157 Объявляет — const std::size_t available = data.size() - position;
158 Если (available < size)
159   Объявляет — const std::size_t newSize = data.size() + (size - available);
161   Если (newSize < data.size())
162     Вызывает status->set(WriteError)
163     Возвращает 0ul
165   Вызывает data.resize(newSize)
167 Объявляет — const std::size_t bytesCopied = source->read(&data[position], size);
168 Обновляет position операцией += с bytesCopied
169 Возвращает bytesCopied
```

<a id="sym-91148"></a>

## trio::MemoryStreamImpl::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 172 · function

```
std::uint64_t trio::MemoryStreamImpl::size()
```

Возвращает результат data.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает data.size()
```

<a id="sym-91149"></a>

## trio::MemoryStreamImpl::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.cpp, строка 176 · function

```
MemoryResource * trio::MemoryStreamImpl::getMemoryResource()
```

AST · строки 176–178

```
177 Возвращает memRes
```

<a id="sym-91150"></a>

## trio::MemoryStreamImpl::MemoryStreamImpl

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 26 · prototype

```
trio::MemoryStreamImpl::MemoryStreamImpl(std::size_t initialSize,MemoryResource * memRes_)
```

[Разбор связанной реализации](symbols-0092.md#sym-91139)

<a id="sym-91151"></a>

## trio::MemoryStreamImpl::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 28 · prototype

```
void trio::MemoryStreamImpl::open()
```

[Разбор связанной реализации](symbols-0092.md#sym-91140)

<a id="sym-91152"></a>

## trio::MemoryStreamImpl::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 29 · prototype

```
void trio::MemoryStreamImpl::close()
```

[Разбор связанной реализации](symbols-0092.md#sym-91141)

<a id="sym-91153"></a>

## trio::MemoryStreamImpl::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 30 · prototype

```
std::uint64_t trio::MemoryStreamImpl::tell()
```

[Разбор связанной реализации](symbols-0092.md#sym-91142)

<a id="sym-91154"></a>

## trio::MemoryStreamImpl::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 31 · prototype

```
void trio::MemoryStreamImpl::seek(std::uint64_t position_)
```

[Разбор связанной реализации](symbols-0092.md#sym-91143)

<a id="sym-91155"></a>

## trio::MemoryStreamImpl::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 32 · prototype

```
std::uint64_t trio::MemoryStreamImpl::size()
```

[Разбор связанной реализации](symbols-0092.md#sym-91148)

<a id="sym-91156"></a>

## trio::MemoryStreamImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 33 · prototype

```
std::size_t trio::MemoryStreamImpl::read(char * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91144)

<a id="sym-91157"></a>

## trio::MemoryStreamImpl::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 34 · prototype

```
std::size_t trio::MemoryStreamImpl::read(Writable * destination,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91145)

<a id="sym-91158"></a>

## trio::MemoryStreamImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 35 · prototype

```
std::size_t trio::MemoryStreamImpl::write(const char * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91146)

<a id="sym-91159"></a>

## trio::MemoryStreamImpl::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 36 · prototype

```
std::size_t trio::MemoryStreamImpl::write(Readable * source,std::size_t size)
```

[Разбор связанной реализации](symbols-0092.md#sym-91147)

<a id="sym-91160"></a>

## trio::MemoryStreamImpl::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/MemoryStreamImpl.h, строка 38 · prototype

```
MemoryResource * trio::MemoryStreamImpl::getMemoryResource()
```

[Разбор связанной реализации](symbols-0092.md#sym-91149)

<a id="sym-91161"></a>

## trio::StreamStatus::operator ->

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/streams/StreamStatus.h, строка 13 · function

```
sc::StatusProvider * trio::StreamStatus::operator ->()
```

Применяет унарный оператор & к status и возвращает результат.

AST · строки 13–15

```
14 Возвращает &status
```

<a id="sym-91162"></a>

## trio::StringConverter::from

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/NativeString.h, строка 33 · function

```
StringType trio::StringConverter::from(const char * source,pma::MemoryResource * memRes)
```

AST · строки 33–35

```
34 Возвращает StringType{source, memRes}
```

<a id="sym-91163"></a>

## trio::StringConverter::from

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/NativeString.h, строка 43 · function

```
StringType trio::StringConverter::from(const char * source,pma::MemoryResource * memRes)
```

AST · строки 43–65

```
44 Ветка препроцессора — #ifdef _WIN32
45   Объявляет — const std::size_t length = std::strlen(source);
46   Объявляет — const int neededSize = MultiByteToWideChar(CP_UTF8, 0, source, static_cast<int>(length), nullptr, 0);
47   Объявляет — StringType result{static_cast<std::size_t>(neededSize), 0, memRes};
48   Вызывает MultiByteToWideChar(CP_UTF8, 0, source, static_cast<int>(length), &result[0], neededSize)
49   Возвращает result
50   Ветка препроцессора — #else
51     Объявляет — const char* current = std::setlocale(LC_ALL, nullptr);
52     Вызывает std::setlocale(LC_ALL, "en_US.utf8")
54     Объявляет — std::mbstate_t state{};
55     Объявляет — const std::size_t neededSize = std::mbsrtowcs(nullptr, &source, 0, &state) + 1ul;
56     Объявляет — StringType result{neededSize, 0, memRes};
57     Вызывает std::mbsrtowcs(&result[0], &source, result.size(), &state)
59     Если (current != nullptr)
60       Вызывает std::setlocale(LC_ALL, current)
63     Возвращает result
```

<a id="sym-91164"></a>

## trio::operator &

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/ScopedEnumEx.h, строка 10 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type trio::operator &(TEnum lhs,TEnum rhs)
```

AST · строки 10–13

```
11 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
12 Возвращает static_cast<TEnum>(static_cast<Underlying>(lhs) & static_cast<Underlying>(rhs))
```

<a id="sym-91165"></a>

## trio::operator |

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/ScopedEnumEx.h, строка 16 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type trio::operator |(TEnum lhs,TEnum rhs)
```

AST · строки 16–19

```
17 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
18 Возвращает static_cast<TEnum>(static_cast<Underlying>(lhs) | static_cast<Underlying>(rhs))
```

<a id="sym-91166"></a>

## trio::operator ^

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/ScopedEnumEx.h, строка 22 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type trio::operator ^(TEnum lhs,TEnum rhs)
```

AST · строки 22–25

```
23 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
24 Возвращает static_cast<TEnum>(static_cast<Underlying>(lhs) ^ static_cast<Underlying>(rhs))
```

<a id="sym-91167"></a>

## trio::operator ~

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/ScopedEnumEx.h, строка 28 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type trio::operator ~(TEnum value)
```

AST · строки 28–31

```
29 Операция — using Underlying = typename std::underlying_type<TEnum>::type;
30 Возвращает static_cast<TEnum>(~static_cast<Underlying>(value))
```

<a id="sym-91168"></a>

## trio::operator &=

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/ScopedEnumEx.h, строка 34 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type trio::operator &=(TEnum & lhs,TEnum rhs)
```

AST · строки 34–36

```
35 Возвращает lhs = (lhs & rhs)
```

<a id="sym-91169"></a>

## trio::operator |=

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/ScopedEnumEx.h, строка 39 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type trio::operator |=(TEnum & lhs,TEnum rhs)
```

AST · строки 39–41

```
40 Возвращает lhs = (lhs | rhs)
```

<a id="sym-91170"></a>

## trio::operator ^=

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/ScopedEnumEx.h, строка 44 · function

```
std::enable_if<std::is_enum<TEnum>::value,TEnum>::type trio::operator ^=(TEnum & lhs,TEnum rhs)
```

AST · строки 44–46

```
45 Возвращает lhs = (lhs ^ rhs)
```

<a id="sym-91171"></a>

## trio::contains

Plugins/Animation/RigLogic/Source/RigLogicLib/Private/trio/utils/ScopedEnumEx.h, строка 49 · function

```
std::enable_if<std::is_enum<TEnum>::value,bool>::type trio::contains(TEnum lhs,TEnum rhs)
```

AST · строки 49–51

```
50 Возвращает (lhs & rhs) == rhs
```

<a id="sym-91172"></a>

## FArchiveMemoryStream::FArchiveMemoryStream

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 19 · prototype

```
FArchiveMemoryStream::FArchiveMemoryStream(FArchive * Archive)
```

[Разбор связанной реализации](symbols-0089.md#sym-88387)

<a id="sym-91173"></a>

## FArchiveMemoryStream::seek

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 21 · prototype

```
void FArchiveMemoryStream::seek(std::uint64_t Position)
```

[Разбор связанной реализации](symbols-0089.md#sym-88388)

<a id="sym-91174"></a>

## FArchiveMemoryStream::tell

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 22 · prototype

```
std::uint64_t FArchiveMemoryStream::tell()
```

[Разбор связанной реализации](symbols-0089.md#sym-88389)

<a id="sym-91175"></a>

## FArchiveMemoryStream::open

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 23 · prototype

```
void FArchiveMemoryStream::open()
```

[Разбор связанной реализации](symbols-0089.md#sym-88390)

<a id="sym-91176"></a>

## FArchiveMemoryStream::close

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 24 · prototype

```
void FArchiveMemoryStream::close()
```

[Разбор связанной реализации](symbols-0089.md#sym-88391)

<a id="sym-91177"></a>

## FArchiveMemoryStream::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 25 · prototype

```
size_t FArchiveMemoryStream::read(char * ReadToBuffer,size_t Size)
```

[Разбор связанной реализации](symbols-0089.md#sym-88392)

<a id="sym-91178"></a>

## FArchiveMemoryStream::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 26 · prototype

```
size_t FArchiveMemoryStream::read(Writable * Destination,size_t Size)
```

[Разбор связанной реализации](symbols-0089.md#sym-88393)

<a id="sym-91179"></a>

## FArchiveMemoryStream::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 27 · prototype

```
size_t FArchiveMemoryStream::write(const char * WriteFromBuffer,size_t Size)
```

[Разбор связанной реализации](symbols-0089.md#sym-88394)

<a id="sym-91180"></a>

## FArchiveMemoryStream::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 28 · prototype

```
size_t FArchiveMemoryStream::write(Readable * Source,size_t Size)
```

[Разбор связанной реализации](symbols-0089.md#sym-88395)

<a id="sym-91181"></a>

## FArchiveMemoryStream::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/ArchiveMemoryStream.h, строка 29 · prototype

```
std::uint64_t FArchiveMemoryStream::size()
```

[Разбор связанной реализации](symbols-0089.md#sym-88396)

<a id="sym-91182"></a>

## FMemoryResource::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/FMemoryResource.h, строка 13 · function

```
void * FMemoryResource::allocate(std::size_t size,std::size_t alignment)
```

Возвращает результат FMemory::Malloc с аргументами size, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 13–16

```
15 Возвращает FMemory::Malloc(size, alignment)
```

<a id="sym-91183"></a>

## FMemoryResource::deallocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/FMemoryResource.h, строка 18 · function

```
void FMemoryResource::deallocate(void * ptr,std::size_t size,std::size_t alignment)
```

Передаёт управление FMemory::Free с аргументами ptr. Сам вызов записан как отдельная инструкция.

AST · строки 18–21

```
20 Вызывает FMemory::Free(ptr)
```

<a id="sym-91184"></a>

## FMemoryResource::SharedInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/FMemoryResource.h, строка 23 · function

```
TSharedPtr<FMemoryResource> FMemoryResource::SharedInstance()
```

AST · строки 23–27

```
25 Объявляет — static TSharedPtr<FMemoryResource> MemoryResource = MakeShared<FMemoryResource>();
26 Возвращает MemoryResource
```

<a id="sym-91185"></a>

## FMemoryResource::Instance

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/FMemoryResource.h, строка 29 · function

```
MemoryResource * FMemoryResource::Instance()
```

AST · строки 29–32

```
31 Возвращает SharedInstance().Get()
```

<a id="sym-91186"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/RigLogicLib.h, строка 10 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogRigLogicLib,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-91187"></a>

## FRigLogicLib::StartupModule

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/RigLogicLib.h, строка 15 · prototype

```
void FRigLogicLib::StartupModule()
```

[Разбор связанной реализации](symbols-0089.md#sym-88398)

<a id="sym-91188"></a>

## FRigLogicLib::ShutdownModule

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/RigLogicLib.h, строка 16 · prototype

```
void FRigLogicLib::ShutdownModule()
```

[Разбор связанной реализации](symbols-0089.md#sym-88399)

<a id="sym-91189"></a>

## av::ArrayView::ArrayView

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 68 · prototype

```
av::ArrayView::ArrayView()
```

Явное объявление · строки 68–68

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-91190"></a>

## av::ArrayView::~ArrayView

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 69 · prototype

```
av::ArrayView::~ArrayView()
```

Явное объявление · строки 69–69

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-91191"></a>

## av::ArrayView::ArrayView

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 71 · prototype

```
av::ArrayView::ArrayView(const ArrayView &)
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-91192"></a>

## av::ArrayView::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 72 · prototype

```
ArrayView & av::ArrayView::operator =(const ArrayView &)
```

Явное объявление · строки 72–72

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-91193"></a>

## av::ArrayView::ArrayView

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 74 · prototype

```
av::ArrayView::ArrayView(ArrayView &&)
```

Явное объявление · строки 74–74

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-91194"></a>

## av::ArrayView::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 75 · prototype

```
ArrayView & av::ArrayView::operator =(ArrayView &&)
```

Явное объявление · строки 75–75

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-91195"></a>

## av::ArrayView::ArrayView

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 77 · function

```
av::ArrayView::ArrayView(pointer src,size_type size)
```

AST · строки 77–80

```
77 Инициализирует — : ptr{src}, sz{size}
79 Пустое тело функции.
```

<a id="sym-91196"></a>

## av::ArrayView::ArrayView

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 83 · function

```
av::ArrayView::ArrayView(ArrayView<U> & src)
```

AST · строки 83–85

```
83 Инициализирует — : ArrayView{src.data(), src.size()}
84 Пустое тело функции.
```

<a id="sym-91197"></a>

## av::ArrayView::ArrayView

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 88 · function

```
av::ArrayView::ArrayView(const ArrayView<U> & src)
```

AST · строки 88–90

```
88 Инициализирует — : ArrayView{src.data(), src.size()}
89 Пустое тело функции.
```

<a id="sym-91198"></a>

## av::ArrayView::ArrayView

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 93 · function

```
av::ArrayView::ArrayView(ArrayView<U> && src)
```

AST · строки 93–95

```
93 Инициализирует — : ArrayView{src.data(), src.size()}
94 Пустое тело функции.
```

<a id="sym-91199"></a>

## av::ArrayView::ArrayView

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 101 · function

```
av::ArrayView::ArrayView(U && src)
```

AST · строки 101–103

```
101 Инициализирует — : ArrayView{src.data(), static_cast<size_type>(src.size())}
102 Пустое тело функции.
```

<a id="sym-91200"></a>

## av::ArrayView::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 105 · function

```
size_type av::ArrayView::size() const
```

AST · строки 105–107

```
106 Возвращает sz
```

<a id="sym-91201"></a>

## av::ArrayView::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 109 · function

```
pointer av::ArrayView::data()
```

AST · строки 109–111

```
110 Возвращает ptr
```

<a id="sym-91202"></a>

## av::ArrayView::data

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 113 · function

```
const_pointer av::ArrayView::data() const
```

AST · строки 113–115

```
114 Возвращает ptr
```

<a id="sym-91203"></a>

## av::ArrayView::begin

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 117 · function

```
pointer av::ArrayView::begin()
```

AST · строки 117–119

```
118 Возвращает ptr
```

<a id="sym-91204"></a>

## av::ArrayView::end

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 121 · function

```
pointer av::ArrayView::end()
```

AST · строки 121–123

```
122 Возвращает ptr + sz
```

<a id="sym-91205"></a>

## av::ArrayView::cbegin

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 125 · function

```
const_pointer av::ArrayView::cbegin() const
```

AST · строки 125–127

```
126 Возвращает ptr
```

<a id="sym-91206"></a>

## av::ArrayView::cend

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 129 · function

```
const_pointer av::ArrayView::cend() const
```

AST · строки 129–131

```
130 Возвращает ptr + sz
```

<a id="sym-91207"></a>

## av::ArrayView::begin

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 133 · function

```
const_pointer av::ArrayView::begin() const
```

Возвращает результат cbegin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 133–135

```
134 Возвращает cbegin()
```

<a id="sym-91208"></a>

## av::ArrayView::end

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 137 · function

```
const_pointer av::ArrayView::end() const
```

Возвращает результат cend без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 137–139

```
138 Возвращает cend()
```

<a id="sym-91209"></a>

## av::ArrayView::operator []

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 141 · function

```
reference av::ArrayView::operator [](std::size_t index)
```

AST · строки 141–144

```
142 Вызывает assert(index < sz)
143 Возвращает ptr[index]
```

<a id="sym-91210"></a>

## av::ArrayView::operator []

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 146 · function

```
const_reference av::ArrayView::operator [](std::size_t index) const
```

AST · строки 146–149

```
147 Вызывает assert(index < sz)
148 Возвращает ptr[index]
```

<a id="sym-91211"></a>

## av::ArrayView::at

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 151 · function

```
reference av::ArrayView::at(std::size_t index)
```

AST с фрагментами · строки 151–153

```
152 Возвращает this->operator[](index)
```

<a id="sym-91212"></a>

## av::ArrayView::at

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 155 · function

```
const_reference av::ArrayView::at(std::size_t index) const
```

AST с фрагментами · строки 155–157

```
156 Возвращает this->operator[](index)
```

<a id="sym-91213"></a>

## av::ArrayView::subview

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 159 · function

```
ArrayView av::ArrayView::subview(std::size_t offset,std::size_t count) const
```

AST · строки 159–163

```
160 Вызывает assert(offset <= sz)
161 Вызывает assert((offset + count) <= sz)
162 Возвращает {ptr + offset, count}
```

<a id="sym-91214"></a>

## av::ArrayView::first

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 165 · function

```
ArrayView av::ArrayView::first(std::size_t count) const
```

AST · строки 165–168

```
166 Вызывает assert(count <= sz)
167 Возвращает {ptr, count}
```

<a id="sym-91215"></a>

## av::ArrayView::last

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 170 · function

```
ArrayView av::ArrayView::last(std::size_t count) const
```

AST · строки 170–173

```
171 Вызывает assert(count <= sz)
172 Возвращает {ptr + (sz - count), count}
```

<a id="sym-91216"></a>

## av::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 181 · function

```
bool av::operator ==(const ArrayView<T> & lhs,const ArrayView<U> & rhs)
```

AST · строки 181–195

```
182 Если (lhs.size() != rhs.size())
183   Возвращает false
185 Если (lhs.data() == rhs.data())
186   Возвращает true
188 Ветка препроцессора — #if __cplusplus >= 201402L || (defined(_MSC_VER) && _MSC_VER >= 1900)
191   Возвращает std::equal(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
192   Ветка препроцессора — #else
193     Возвращает std::equal(lhs.begin(), lhs.end(), rhs.begin())
```

<a id="sym-91217"></a>

## av::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 198 · function

```
bool av::operator !=(const ArrayView<T> & lhs,const ArrayView<U> & rhs)
```

AST · строки 198–200

```
199 Возвращает !(lhs == rhs)
```

<a id="sym-91218"></a>

## av::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 203 · function

```
std::enable_if<!std::is_base_of<ArrayView<T>,TContainer>::value,bool>::type av::operator ==(const ArrayView<T> & lhs,const TContainer & rhs)
```

AST · строки 203–215

```
205 Если (lhs.size() != rhs.size())
206   Возвращает false
208 Ветка препроцессора — #if __cplusplus >= 201402L || (defined(_MSC_VER) && _MSC_VER >= 1900)
211   Возвращает std::equal(lhs.begin(), lhs.end(), rhs.begin(), rhs.end())
212   Ветка препроцессора — #else
213     Возвращает std::equal(lhs.begin(), lhs.end(), rhs.begin())
```

<a id="sym-91219"></a>

## av::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 218 · function

```
std::enable_if<!std::is_base_of<ArrayView<T>,TContainer>::value,bool>::type av::operator !=(const ArrayView<T> & lhs,const TContainer & rhs)
```

AST · строки 218–221

```
220 Возвращает !(lhs == rhs)
```

<a id="sym-91220"></a>

## av::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 224 · function

```
std::enable_if<!std::is_base_of<ArrayView<T>,TContainer>::value,bool>::type av::operator ==(const TContainer & lhs,const ArrayView<T> & rhs)
```

AST · строки 224–227

```
226 Возвращает (rhs == lhs)
```

<a id="sym-91221"></a>

## av::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/ArrayView.h, строка 230 · function

```
std::enable_if<!std::is_base_of<ArrayView<T>,TContainer>::value,bool>::type av::operator !=(const TContainer & lhs,const ArrayView<T> & rhs)
```

AST · строки 230–233

```
232 Возвращает !(lhs == rhs)
```

<a id="sym-91222"></a>

## av::StringView::c_str

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/StringView.h, строка 16 · function

```
const char * av::StringView::c_str() const
```

Возвращает результат dataOrEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 16–18

```
17 Возвращает dataOrEmpty()
```

<a id="sym-91223"></a>

## av::StringView::operator const char*

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/StringView.h, строка 20 · function

```
av::StringView::operator const char*() const
```

Возвращает результат dataOrEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 20–22

```
21 Возвращает dataOrEmpty()
```

<a id="sym-91224"></a>

## av::StringView::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/StringView.h, строка 24 · function

```
const char * av::StringView::operator *() const
```

Возвращает результат dataOrEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–26

```
25 Возвращает dataOrEmpty()
```

<a id="sym-91225"></a>

## av::StringView::dataOrEmpty

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/arrayview/StringView.h, строка 29 · function

```
const char * av::StringView::dataOrEmpty() const
```

AST · строки 29–31

```
30 Возвращает (data() == nullptr ? "" : data())
```

<a id="sym-91226"></a>

## dna::BinaryStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/BinaryStreamReader.h, строка 28 · prototype

```
BinaryStreamReader * dna::BinaryStreamReader::create(BoundedIOStream * stream,const Configuration & config={},MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0090.md#sym-89500)

Комментарий исходника

```
@brief Factory method for creation of BinaryStreamReader
@param stream
Source stream from which data is going to be read.
@param config
Specify the filtering and adaptation parameters. @see Configuration
@param memRes
Memory resource to be used for allocations.
@note
If a memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-91227"></a>

## dna::BinaryStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/BinaryStreamReader.h, строка 59 · prototype

```
BinaryStreamReader * dna::BinaryStreamReader::create(BoundedIOStream * stream,DataLayer layer,UnknownLayerPolicy policy=UnknownLayerPolicy::Preserve,std::uint16_t maxLOD=0u,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0090.md#sym-89497)

Комментарий исходника

```
@brief Factory method for creation of BinaryStreamReader
@param stream
Source stream from which data is going to be read.
@param layer
Specify the layer up to which the data needs to be loaded.
@note
The Definition data layer depends on and thus implicitly loads the Descriptor layer.
The Behavior data layer depends on and thus implicitly loads the Definition layer.
The Geometry data layer depends on and thus also implicitly loads the Definition layer.
The MachineLearnedBehavior data layer depends on and thus also implicitly loads the Definition layer.
@param policy
Specify whether unknown layers are to be preserved or just ignored.
@param maxLOD
The maximum level of details to be loaded.
@note
A value of zero indicates to load all LODs.
@warning
The maxLOD value must be less than the value returned by getLODCount.
@see getLODCount
@param memRes
Memory resource to be used for allocations.
@note
If a memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-91228"></a>

## dna::BinaryStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/BinaryStreamReader.h, строка 94 · prototype

```
BinaryStreamReader * dna::BinaryStreamReader::create(BoundedIOStream * stream,DataLayer layer,UnknownLayerPolicy policy,std::uint16_t maxLOD,std::uint16_t minLOD,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0090.md#sym-89498)

Комментарий исходника

```
@brief Factory method for creation of BinaryStreamReader
@param stream
Source stream from which data is going to be read.
@param layer
Specify the layer up to which the data needs to be loaded.
@note
The Definition data layer depends on and thus implicitly loads the Descriptor layer.
The Behavior data layer depends on and thus implicitly loads the Definition layer.
The Geometry data layer depends on and thus also implicitly loads the Definition layer.
The MachineLearnedBehavior data layer depends on and thus also implicitly loads the Definition layer.
@param policy
Specify whether unknown layers are to be preserved or just ignored.
@param maxLOD
The maximum level of details to be loaded.
@param minLOD
The minimum level of details to be loaded.
@note
A range of [0, LOD count - 1] for maxLOD / minLOD respectively indicates to load all LODs.
@warning
Both maxLOD and minLOD values must be less than the value returned by getLODCount.
@see getLODCount
@param memRes
Memory resource to be used for allocations.
@note
If a memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-91229"></a>

## dna::BinaryStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/BinaryStreamReader.h, строка 131 · prototype

```
BinaryStreamReader * dna::BinaryStreamReader::create(BoundedIOStream * stream,DataLayer layer,UnknownLayerPolicy policy,std::uint16_t * lods,std::uint16_t lodCount,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0090.md#sym-89499)

Комментарий исходника

```
@brief Factory method for creation of BinaryStreamReader
@param stream
Source stream from which data is going to be read.
@param layer
Specify the layer up to which the data needs to be loaded.
@note
The Definition data layer depends on and thus implicitly loads the Descriptor layer.
The Behavior data layer depends on and thus implicitly loads the Definition layer.
The Geometry data layer depends on and thus also implicitly loads the Definition layer.
The MachineLearnedBehavior data layer depends on and thus also implicitly loads the Definition layer.
@param policy
Specify whether unknown layers are to be preserved or just ignored.
@param lods
An array specifying which exact lods to load.
@warning
All values in the array must be less than the value returned by getLODCount.
@see getLODCount
@param lodCount
The number of elements in the lods array.
@warning
There cannot be more elements in the array than the value returned by getLODCount.
@see getLODCount
@param memRes
Memory resource to be used for allocations.
@note
If a memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-91230"></a>

## dna::BinaryStreamReader::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/BinaryStreamReader.h, строка 143 · prototype

```
void dna::BinaryStreamReader::destroy(BinaryStreamReader * instance)
```

[Разбор связанной реализации](symbols-0090.md#sym-89501)

Комментарий исходника

```
@brief Method for freeing a BinaryStreamReader instance.
@param instance
Instance of BinaryStreamReader to be freed.
@see create
```

<a id="sym-91231"></a>

## dna::BinaryStreamWriter::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/BinaryStreamWriter.h, строка 28 · prototype

```
BinaryStreamWriter * dna::BinaryStreamWriter::create(BoundedIOStream * stream,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0090.md#sym-89511)

Комментарий исходника

```
@brief Factory method for creation of BinaryStreamWriter
@param stream
Stream into which the data is going to be written.
@param memRes
Memory resource to be used for allocations.
@note
If a memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-91232"></a>

## dna::BinaryStreamWriter::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/BinaryStreamWriter.h, строка 35 · prototype

```
void dna::BinaryStreamWriter::destroy(BinaryStreamWriter * instance)
```

[Разбор связанной реализации](symbols-0090.md#sym-89512)

Комментарий исходника

```
@brief Method for freeing a BinaryStreamWriter instance.
@param instance
Instance of BinaryStreamWriter to be freed.
@see create
```

<a id="sym-91233"></a>

## dna::BinaryStreamWriter::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/BinaryStreamWriter.h, строка 40 · prototype

```
void dna::BinaryStreamWriter::setFrom(const BinaryStreamReader * source,DataLayer layer=DataLayer::All,UnknownLayerPolicy policy=UnknownLayerPolicy::Preserve,MemoryResource * memRes=nullptr)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91234"></a>

## dna::BinaryStreamWriter::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/BinaryStreamWriter.h, строка 45 · prototype

```
void dna::BinaryStreamWriter::setFrom(const JSONStreamReader * source,DataLayer layer=DataLayer::All,UnknownLayerPolicy policy=UnknownLayerPolicy::Preserve,MemoryResource * memRes=nullptr)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91235"></a>

## dna::operator |

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/Configuration.h, строка 24 · function

```
DataLayer dna::operator |(DataLayer lhs,DataLayer rhs)
```

AST · строки 24–26

```
25 Возвращает static_cast<DataLayer>(static_cast<std::uint32_t>(lhs) | static_cast<std::uint32_t>(rhs))
```

<a id="sym-91236"></a>

## dna::JSONStreamReader::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/JSONStreamReader.h, строка 28 · prototype

```
JSONStreamReader * dna::JSONStreamReader::create(BoundedIOStream * stream,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0090.md#sym-89583)

Комментарий исходника

```
@brief Factory method for creation of JSONStreamReader
@param stream
Source stream from which data is going to be read.
@param memRes
Memory resource to be used for allocations.
@note
If a memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-91237"></a>

## dna::JSONStreamReader::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/JSONStreamReader.h, строка 35 · prototype

```
void dna::JSONStreamReader::destroy(JSONStreamReader * instance)
```

[Разбор связанной реализации](symbols-0090.md#sym-89584)

Комментарий исходника

```
@brief Method for freeing a JSONStreamReader instance.
@param instance
Instance of JSONStreamReader to be freed.
@see create
```

<a id="sym-91238"></a>

## dna::JSONStreamWriter::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/JSONStreamWriter.h, строка 33 · prototype

```
JSONStreamWriter * dna::JSONStreamWriter::create(BoundedIOStream * stream,std::uint32_t indentWidth=4u,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0090.md#sym-89592)

Комментарий исходника

```
@brief Factory method for creation of JSONStreamWriter
@param stream
Stream into which the data is going to be written.
@param indentWidth
Number of spaces to use for indentation.
@param memRes
Memory resource to be used for allocations.
@note
If a memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-91239"></a>

## dna::JSONStreamWriter::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/JSONStreamWriter.h, строка 40 · prototype

```
void dna::JSONStreamWriter::destroy(JSONStreamWriter * instance)
```

[Разбор связанной реализации](symbols-0090.md#sym-89593)

Комментарий исходника

```
@brief Method for freeing a JSONStreamWriter instance.
@param instance
Instance of JSONStreamWriter to be freed.
@see create
```

<a id="sym-91240"></a>

## dna::JSONStreamWriter::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/JSONStreamWriter.h, строка 45 · prototype

```
void dna::JSONStreamWriter::setFrom(const BinaryStreamReader * source,DataLayer layer=DataLayer::All,UnknownLayerPolicy policy=UnknownLayerPolicy::Preserve,MemoryResource * memRes=nullptr)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91241"></a>

## dna::JSONStreamWriter::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/JSONStreamWriter.h, строка 49 · prototype

```
void dna::JSONStreamWriter::setFrom(const JSONStreamReader * source,DataLayer layer=DataLayer::All,UnknownLayerPolicy policy=UnknownLayerPolicy::Preserve,MemoryResource * memRes=nullptr)
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91242"></a>

## dna::Reader::unload

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/Reader.h, строка 36 · prototype

```
void dna::Reader::unload(DataLayer layer)
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91243"></a>

## dna::StreamReader::read

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/StreamReader.h, строка 23 · prototype

```
void dna::StreamReader::read()
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91244"></a>

## dna::StreamWriter::write

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/StreamWriter.h, строка 17 · prototype

```
void dna::StreamWriter::write()
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91245"></a>

## dna::Writer::setFrom

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/Writer.h, строка 49 · prototype

```
void dna::Writer::setFrom(const Reader * source,DataLayer layer=DataLayer::All,UnknownLayerPolicy policy=UnknownLayerPolicy::Preserve,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0090.md#sym-89074)

Комментарий исходника

```
@brief Initialize the Writer from the given Reader.
@note
This function copies all the data from the given Reader into the Writer instance,
by calling each getter function of the Reader, and passing the return values to
the matching setter functions in the Writer.
It is implemented in the abstract class itself to provide the functionality for
all DNA Writers.
@param source
The source DNA Reader from which the data needs to be copied.
@param layer
Limit which layers should be taken over from the given source reader.
@param policy
Specify whether unknown layers are to be preserved or just ignored.
@param memRes
Optional memory resource to use for temporary allocations during copying.
```

<a id="sym-91246"></a>

## dna::BehaviorReader::~BehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 21 · prototype

```
dna::BehaviorReader::~BehaviorReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88651)

<a id="sym-91247"></a>

## dna::BehaviorReader::getGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 28 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getGUIToRawInputIndices() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91248"></a>

## dna::BehaviorReader::getGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 33 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getGUIToRawOutputIndices() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91249"></a>

## dna::BehaviorReader::getGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 39 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getGUIToRawFromValues() const
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91250"></a>

## dna::BehaviorReader::getGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 45 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getGUIToRawToValues() const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91251"></a>

## dna::BehaviorReader::getGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 51 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getGUIToRawSlopeValues() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91252"></a>

## dna::BehaviorReader::getGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 57 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getGUIToRawCutValues() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91253"></a>

## dna::BehaviorReader::getPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 61 · prototype

```
std::uint16_t dna::BehaviorReader::getPSDCount() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91254"></a>

## dna::BehaviorReader::getPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 66 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getPSDRowIndices() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91255"></a>

## dna::BehaviorReader::getPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 71 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getPSDColumnIndices() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91256"></a>

## dna::BehaviorReader::getPSDValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 76 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getPSDValues() const
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91257"></a>

## dna::BehaviorReader::getJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 80 · prototype

```
std::uint16_t dna::BehaviorReader::getJointRowCount() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91258"></a>

## dna::BehaviorReader::getJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 84 · prototype

```
std::uint16_t dna::BehaviorReader::getJointColumnCount() const
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91259"></a>

## dna::BehaviorReader::getJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 89 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getJointVariableAttributeIndices(std::uint16_t lod) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91260"></a>

## dna::BehaviorReader::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 93 · prototype

```
std::uint16_t dna::BehaviorReader::getJointGroupCount() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91261"></a>

## dna::BehaviorReader::getJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 109 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getJointGroupLODs(std::uint16_t jointGroupIndex) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91262"></a>

## dna::BehaviorReader::getJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 120 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getJointGroupInputIndices(std::uint16_t jointGroupIndex) const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91263"></a>

## dna::BehaviorReader::getJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 131 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getJointGroupOutputIndices(std::uint16_t jointGroupIndex) const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91264"></a>

## dna::BehaviorReader::getJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 140 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getJointGroupValues(std::uint16_t jointGroupIndex) const
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91265"></a>

## dna::BehaviorReader::getJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 152 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getJointGroupJointIndices(std::uint16_t jointGroupIndex) const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91266"></a>

## dna::BehaviorReader::getBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 163 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getBlendShapeChannelLODs() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91267"></a>

## dna::BehaviorReader::getBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 168 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getBlendShapeChannelInputIndices() const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91268"></a>

## dna::BehaviorReader::getBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 173 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getBlendShapeChannelOutputIndices() const
```

Явное объявление · строки 173–173

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91269"></a>

## dna::BehaviorReader::getAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 182 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getAnimatedMapLODs() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91270"></a>

## dna::BehaviorReader::getAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 187 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getAnimatedMapInputIndices() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91271"></a>

## dna::BehaviorReader::getAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 192 · prototype

```
ConstArrayView<std::uint16_t> dna::BehaviorReader::getAnimatedMapOutputIndices() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91272"></a>

## dna::BehaviorReader::getAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 198 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getAnimatedMapFromValues() const
```

Явное объявление · строки 198–198

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91273"></a>

## dna::BehaviorReader::getAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 204 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getAnimatedMapToValues() const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91274"></a>

## dna::BehaviorReader::getAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 209 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getAnimatedMapSlopeValues() const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91275"></a>

## dna::BehaviorReader::getAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorReader.h, строка 214 · prototype

```
ConstArrayView<float> dna::BehaviorReader::getAnimatedMapCutValues() const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91276"></a>

## dna::BehaviorWriter::~BehaviorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 21 · prototype

```
dna::BehaviorWriter::~BehaviorWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89039)

<a id="sym-91277"></a>

## dna::BehaviorWriter::setGUIToRawInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 31 · prototype

```
void dna::BehaviorWriter::setGUIToRawInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91278"></a>

## dna::BehaviorWriter::setGUIToRawOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 39 · prototype

```
void dna::BehaviorWriter::setGUIToRawOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91279"></a>

## dna::BehaviorWriter::setGUIToRawFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 48 · prototype

```
void dna::BehaviorWriter::setGUIToRawFromValues(const float * fromValues,std::uint16_t count)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91280"></a>

## dna::BehaviorWriter::setGUIToRawToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 57 · prototype

```
void dna::BehaviorWriter::setGUIToRawToValues(const float * toValues,std::uint16_t count)
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91281"></a>

## dna::BehaviorWriter::setGUIToRawSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 66 · prototype

```
void dna::BehaviorWriter::setGUIToRawSlopeValues(const float * slopeValues,std::uint16_t count)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91282"></a>

## dna::BehaviorWriter::setGUIToRawCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 75 · prototype

```
void dna::BehaviorWriter::setGUIToRawCutValues(const float * cutValues,std::uint16_t count)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91283"></a>

## dna::BehaviorWriter::setPSDCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 79 · prototype

```
void dna::BehaviorWriter::setPSDCount(std::uint16_t count)
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91284"></a>

## dna::BehaviorWriter::setPSDRowIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 87 · prototype

```
void dna::BehaviorWriter::setPSDRowIndices(const std::uint16_t * rowIndices,std::uint16_t count)
```

Явное объявление · строки 87–87

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91285"></a>

## dna::BehaviorWriter::setPSDColumnIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 95 · prototype

```
void dna::BehaviorWriter::setPSDColumnIndices(const std::uint16_t * columnIndices,std::uint16_t count)
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91286"></a>

## dna::BehaviorWriter::setPSDValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 103 · prototype

```
void dna::BehaviorWriter::setPSDValues(const float * weights,std::uint16_t count)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91287"></a>

## dna::BehaviorWriter::setJointRowCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 107 · prototype

```
void dna::BehaviorWriter::setJointRowCount(std::uint16_t rowCount)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91288"></a>

## dna::BehaviorWriter::setJointColumnCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 111 · prototype

```
void dna::BehaviorWriter::setJointColumnCount(std::uint16_t columnCount)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91289"></a>

## dna::BehaviorWriter::clearJointGroups

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 115 · prototype

```
void dna::BehaviorWriter::clearJointGroups()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91290"></a>

## dna::BehaviorWriter::deleteJointGroup

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 123 · prototype

```
void dna::BehaviorWriter::deleteJointGroup(std::uint16_t jointGroupIndex)
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91291"></a>

## dna::BehaviorWriter::setJointGroupLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 143 · prototype

```
void dna::BehaviorWriter::setJointGroupLODs(std::uint16_t jointGroupIndex,const std::uint16_t * lods,std::uint16_t count)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91292"></a>

## dna::BehaviorWriter::setJointGroupInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 158 · prototype

```
void dna::BehaviorWriter::setJointGroupInputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91293"></a>

## dna::BehaviorWriter::setJointGroupOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 175 · prototype

```
void dna::BehaviorWriter::setJointGroupOutputIndices(std::uint16_t jointGroupIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

Явное объявление · строки 175–175

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91294"></a>

## dna::BehaviorWriter::setJointGroupValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 190 · prototype

```
void dna::BehaviorWriter::setJointGroupValues(std::uint16_t jointGroupIndex,const float * values,std::uint32_t count)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91295"></a>

## dna::BehaviorWriter::setJointGroupJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 203 · prototype

```
void dna::BehaviorWriter::setJointGroupJointIndices(std::uint16_t jointGroupIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

Явное объявление · строки 203–203

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91296"></a>

## dna::BehaviorWriter::setBlendShapeChannelLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 219 · prototype

```
void dna::BehaviorWriter::setBlendShapeChannelLODs(const std::uint16_t * lods,std::uint16_t count)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91297"></a>

## dna::BehaviorWriter::setBlendShapeChannelInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 227 · prototype

```
void dna::BehaviorWriter::setBlendShapeChannelInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91298"></a>

## dna::BehaviorWriter::setBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 235 · prototype

```
void dna::BehaviorWriter::setBlendShapeChannelOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Явное объявление · строки 235–235

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91299"></a>

## dna::BehaviorWriter::setAnimatedMapLODs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 247 · prototype

```
void dna::BehaviorWriter::setAnimatedMapLODs(const std::uint16_t * lods,std::uint16_t count)
```

Явное объявление · строки 247–247

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91300"></a>

## dna::BehaviorWriter::setAnimatedMapInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 255 · prototype

```
void dna::BehaviorWriter::setAnimatedMapInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91301"></a>

## dna::BehaviorWriter::setAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 263 · prototype

```
void dna::BehaviorWriter::setAnimatedMapOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91302"></a>

## dna::BehaviorWriter::setAnimatedMapFromValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 272 · prototype

```
void dna::BehaviorWriter::setAnimatedMapFromValues(const float * fromValues,std::uint16_t count)
```

Явное объявление · строки 272–272

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91303"></a>

## dna::BehaviorWriter::setAnimatedMapToValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 281 · prototype

```
void dna::BehaviorWriter::setAnimatedMapToValues(const float * toValues,std::uint16_t count)
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91304"></a>

## dna::BehaviorWriter::setAnimatedMapSlopeValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 289 · prototype

```
void dna::BehaviorWriter::setAnimatedMapSlopeValues(const float * slopeValues,std::uint16_t count)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91305"></a>

## dna::BehaviorWriter::setAnimatedMapCutValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/BehaviorWriter.h, строка 297 · prototype

```
void dna::BehaviorWriter::setAnimatedMapCutValues(const float * cutValues,std::uint16_t count)
```

Явное объявление · строки 297–297

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91306"></a>

## dna::DefinitionReader::~DefinitionReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 30 · prototype

```
dna::DefinitionReader::~DefinitionReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88650)

<a id="sym-91307"></a>

## dna::DefinitionReader::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 36 · prototype

```
std::uint16_t dna::DefinitionReader::getGUIControlCount() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91308"></a>

## dna::DefinitionReader::getGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 45 · prototype

```
StringView dna::DefinitionReader::getGUIControlName(std::uint16_t index) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91309"></a>

## dna::DefinitionReader::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 49 · prototype

```
std::uint16_t dna::DefinitionReader::getRawControlCount() const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91310"></a>

## dna::DefinitionReader::getRawControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 58 · prototype

```
StringView dna::DefinitionReader::getRawControlName(std::uint16_t index) const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91311"></a>

## dna::DefinitionReader::getJointCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 62 · prototype

```
std::uint16_t dna::DefinitionReader::getJointCount() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91312"></a>

## dna::DefinitionReader::getJointName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 71 · prototype

```
StringView dna::DefinitionReader::getJointName(std::uint16_t index) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91313"></a>

## dna::DefinitionReader::getJointIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 77 · prototype

```
std::uint16_t dna::DefinitionReader::getJointIndexListCount() const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91314"></a>

## dna::DefinitionReader::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 88 · prototype

```
ConstArrayView<std::uint16_t> dna::DefinitionReader::getJointIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91315"></a>

## dna::DefinitionReader::getJointParentIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 112 · prototype

```
std::uint16_t dna::DefinitionReader::getJointParentIndex(std::uint16_t index) const
```

Явное объявление · строки 112–112

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91316"></a>

## dna::DefinitionReader::getBlendShapeChannelCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 116 · prototype

```
std::uint16_t dna::DefinitionReader::getBlendShapeChannelCount() const
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91317"></a>

## dna::DefinitionReader::getBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 125 · prototype

```
StringView dna::DefinitionReader::getBlendShapeChannelName(std::uint16_t index) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91318"></a>

## dna::DefinitionReader::getBlendShapeChannelIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 131 · prototype

```
std::uint16_t dna::DefinitionReader::getBlendShapeChannelIndexListCount() const
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91319"></a>

## dna::DefinitionReader::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 144 · prototype

```
ConstArrayView<std::uint16_t> dna::DefinitionReader::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91320"></a>

## dna::DefinitionReader::getAnimatedMapCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 148 · prototype

```
std::uint16_t dna::DefinitionReader::getAnimatedMapCount() const
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91321"></a>

## dna::DefinitionReader::getAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 157 · prototype

```
StringView dna::DefinitionReader::getAnimatedMapName(std::uint16_t index) const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91322"></a>

## dna::DefinitionReader::getAnimatedMapIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 163 · prototype

```
std::uint16_t dna::DefinitionReader::getAnimatedMapIndexListCount() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91323"></a>

## dna::DefinitionReader::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 174 · prototype

```
ConstArrayView<std::uint16_t> dna::DefinitionReader::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91324"></a>

## dna::DefinitionReader::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 178 · prototype

```
std::uint16_t dna::DefinitionReader::getMeshCount() const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91325"></a>

## dna::DefinitionReader::getMeshName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 187 · prototype

```
StringView dna::DefinitionReader::getMeshName(std::uint16_t index) const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91326"></a>

## dna::DefinitionReader::getMeshIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 193 · prototype

```
std::uint16_t dna::DefinitionReader::getMeshIndexListCount() const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91327"></a>

## dna::DefinitionReader::getMeshIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 204 · prototype

```
ConstArrayView<std::uint16_t> dna::DefinitionReader::getMeshIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91328"></a>

## dna::DefinitionReader::getMeshBlendShapeChannelMappingCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 208 · prototype

```
std::uint16_t dna::DefinitionReader::getMeshBlendShapeChannelMappingCount() const
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91329"></a>

## dna::DefinitionReader::getMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 216 · prototype

```
MeshBlendShapeChannelMapping dna::DefinitionReader::getMeshBlendShapeChannelMapping(std::uint16_t index) const
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91330"></a>

## dna::DefinitionReader::getMeshBlendShapeChannelMappingIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 230 · prototype

```
ConstArrayView<std::uint16_t> dna::DefinitionReader::getMeshBlendShapeChannelMappingIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 230–230

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91331"></a>

## dna::DefinitionReader::getNeutralJointTranslation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 238 · prototype

```
Vector3 dna::DefinitionReader::getNeutralJointTranslation(std::uint16_t index) const
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91332"></a>

## dna::DefinitionReader::getNeutralJointTranslationXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 246 · prototype

```
ConstArrayView<float> dna::DefinitionReader::getNeutralJointTranslationXs() const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91333"></a>

## dna::DefinitionReader::getNeutralJointTranslationYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 254 · prototype

```
ConstArrayView<float> dna::DefinitionReader::getNeutralJointTranslationYs() const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91334"></a>

## dna::DefinitionReader::getNeutralJointTranslationZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 262 · prototype

```
ConstArrayView<float> dna::DefinitionReader::getNeutralJointTranslationZs() const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91335"></a>

## dna::DefinitionReader::getNeutralJointRotation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 270 · prototype

```
Vector3 dna::DefinitionReader::getNeutralJointRotation(std::uint16_t index) const
```

Явное объявление · строки 270–270

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91336"></a>

## dna::DefinitionReader::getNeutralJointRotationXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 278 · prototype

```
ConstArrayView<float> dna::DefinitionReader::getNeutralJointRotationXs() const
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91337"></a>

## dna::DefinitionReader::getNeutralJointRotationYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 286 · prototype

```
ConstArrayView<float> dna::DefinitionReader::getNeutralJointRotationYs() const
```

Явное объявление · строки 286–286

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91338"></a>

## dna::DefinitionReader::getNeutralJointRotationZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionReader.h, строка 294 · prototype

```
ConstArrayView<float> dna::DefinitionReader::getNeutralJointRotationZs() const
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91339"></a>

## dna::DefinitionWriter::~DefinitionWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 22 · prototype

```
dna::DefinitionWriter::~DefinitionWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89038)

<a id="sym-91340"></a>

## dna::DefinitionWriter::clearGUIControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 28 · prototype

```
void dna::DefinitionWriter::clearGUIControlNames()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91341"></a>

## dna::DefinitionWriter::setGUIControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 41 · prototype

```
void dna::DefinitionWriter::setGUIControlName(std::uint16_t index,const char * name)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91342"></a>

## dna::DefinitionWriter::clearRawControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 45 · prototype

```
void dna::DefinitionWriter::clearRawControlNames()
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91343"></a>

## dna::DefinitionWriter::setRawControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 58 · prototype

```
void dna::DefinitionWriter::setRawControlName(std::uint16_t index,const char * name)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91344"></a>

## dna::DefinitionWriter::clearJointNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 62 · prototype

```
void dna::DefinitionWriter::clearJointNames()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91345"></a>

## dna::DefinitionWriter::setJointName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 75 · prototype

```
void dna::DefinitionWriter::setJointName(std::uint16_t index,const char * name)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91346"></a>

## dna::DefinitionWriter::clearJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 79 · prototype

```
void dna::DefinitionWriter::clearJointIndices()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91347"></a>

## dna::DefinitionWriter::setJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 98 · prototype

```
void dna::DefinitionWriter::setJointIndices(std::uint16_t index,const std::uint16_t * jointIndices,std::uint16_t count)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91348"></a>

## dna::DefinitionWriter::clearLODJointMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 102 · prototype

```
void dna::DefinitionWriter::clearLODJointMappings()
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91349"></a>

## dna::DefinitionWriter::setLODJointMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 111 · prototype

```
void dna::DefinitionWriter::setLODJointMapping(std::uint16_t lod,std::uint16_t index)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91350"></a>

## dna::DefinitionWriter::clearBlendShapeChannelNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 115 · prototype

```
void dna::DefinitionWriter::clearBlendShapeChannelNames()
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91351"></a>

## dna::DefinitionWriter::setBlendShapeChannelName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 128 · prototype

```
void dna::DefinitionWriter::setBlendShapeChannelName(std::uint16_t index,const char * name)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91352"></a>

## dna::DefinitionWriter::clearBlendShapeChannelIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 132 · prototype

```
void dna::DefinitionWriter::clearBlendShapeChannelIndices()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91353"></a>

## dna::DefinitionWriter::setBlendShapeChannelIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 151 · prototype

```
void dna::DefinitionWriter::setBlendShapeChannelIndices(std::uint16_t index,const std::uint16_t * blendShapeChannelIndices,std::uint16_t count)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91354"></a>

## dna::DefinitionWriter::clearLODBlendShapeChannelMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 157 · prototype

```
void dna::DefinitionWriter::clearLODBlendShapeChannelMappings()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91355"></a>

## dna::DefinitionWriter::setLODBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 168 · prototype

```
void dna::DefinitionWriter::setLODBlendShapeChannelMapping(std::uint16_t lod,std::uint16_t index)
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91356"></a>

## dna::DefinitionWriter::clearAnimatedMapNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 172 · prototype

```
void dna::DefinitionWriter::clearAnimatedMapNames()
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91357"></a>

## dna::DefinitionWriter::setAnimatedMapName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 185 · prototype

```
void dna::DefinitionWriter::setAnimatedMapName(std::uint16_t index,const char * name)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91358"></a>

## dna::DefinitionWriter::clearAnimatedMapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 189 · prototype

```
void dna::DefinitionWriter::clearAnimatedMapIndices()
```

Явное объявление · строки 189–189

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91359"></a>

## dna::DefinitionWriter::setAnimatedMapIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 208 · prototype

```
void dna::DefinitionWriter::setAnimatedMapIndices(std::uint16_t index,const std::uint16_t * animatedMapIndices,std::uint16_t count)
```

Явное объявление · строки 208–208

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91360"></a>

## dna::DefinitionWriter::clearLODAnimatedMapMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 212 · prototype

```
void dna::DefinitionWriter::clearLODAnimatedMapMappings()
```

Явное объявление · строки 212–212

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91361"></a>

## dna::DefinitionWriter::setLODAnimatedMapMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 221 · prototype

```
void dna::DefinitionWriter::setLODAnimatedMapMapping(std::uint16_t lod,std::uint16_t index)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91362"></a>

## dna::DefinitionWriter::clearMeshNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 225 · prototype

```
void dna::DefinitionWriter::clearMeshNames()
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91363"></a>

## dna::DefinitionWriter::setMeshName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 238 · prototype

```
void dna::DefinitionWriter::setMeshName(std::uint16_t index,const char * name)
```

Явное объявление · строки 238–238

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91364"></a>

## dna::DefinitionWriter::clearMeshIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 242 · prototype

```
void dna::DefinitionWriter::clearMeshIndices()
```

Явное объявление · строки 242–242

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91365"></a>

## dna::DefinitionWriter::setMeshIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 261 · prototype

```
void dna::DefinitionWriter::setMeshIndices(std::uint16_t index,const std::uint16_t * meshIndices,std::uint16_t count)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91366"></a>

## dna::DefinitionWriter::clearLODMeshMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 265 · prototype

```
void dna::DefinitionWriter::clearLODMeshMappings()
```

Явное объявление · строки 265–265

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91367"></a>

## dna::DefinitionWriter::setLODMeshMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 274 · prototype

```
void dna::DefinitionWriter::setLODMeshMapping(std::uint16_t lod,std::uint16_t index)
```

Явное объявление · строки 274–274

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91368"></a>

## dna::DefinitionWriter::clearMeshBlendShapeChannelMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 278 · prototype

```
void dna::DefinitionWriter::clearMeshBlendShapeChannelMappings()
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91369"></a>

## dna::DefinitionWriter::setMeshBlendShapeChannelMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 288 · prototype

```
void dna::DefinitionWriter::setMeshBlendShapeChannelMapping(std::uint32_t index,std::uint16_t meshIndex,std::uint16_t blendShapeChannelIndex)
```

Явное объявление · строки 288–288

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91370"></a>

## dna::DefinitionWriter::setJointHierarchy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 313 · prototype

```
void dna::DefinitionWriter::setJointHierarchy(const std::uint16_t * jointIndices,std::uint16_t count)
```

Явное объявление · строки 313–313

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91371"></a>

## dna::DefinitionWriter::setNeutralJointTranslations

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 320 · prototype

```
void dna::DefinitionWriter::setNeutralJointTranslations(const Vector3 * translations,std::uint16_t count)
```

Явное объявление · строки 320–320

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91372"></a>

## dna::DefinitionWriter::setNeutralJointRotations

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DefinitionWriter.h, строка 327 · prototype

```
void dna::DefinitionWriter::setNeutralJointRotations(const Vector3 * rotations,std::uint16_t count)
```

Явное объявление · строки 327–327

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91373"></a>

## dna::DescriptorReader::~DescriptorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 22 · prototype

```
dna::DescriptorReader::~DescriptorReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88649)

<a id="sym-91374"></a>

## dna::DescriptorReader::getName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 25 · prototype

```
StringView dna::DescriptorReader::getName() const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91375"></a>

## dna::DescriptorReader::getArchetype

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 26 · prototype

```
Archetype dna::DescriptorReader::getArchetype() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91376"></a>

## dna::DescriptorReader::getGender

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 27 · prototype

```
Gender dna::DescriptorReader::getGender() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91377"></a>

## dna::DescriptorReader::getAge

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 28 · prototype

```
std::uint16_t dna::DescriptorReader::getAge() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91378"></a>

## dna::DescriptorReader::getMetaDataCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 29 · prototype

```
std::uint32_t dna::DescriptorReader::getMetaDataCount() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91379"></a>

## dna::DescriptorReader::getMetaDataKey

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 37 · prototype

```
StringView dna::DescriptorReader::getMetaDataKey(std::uint32_t index) const
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91380"></a>

## dna::DescriptorReader::getMetaDataValue

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 49 · prototype

```
StringView dna::DescriptorReader::getMetaDataValue(const char * key) const
```

Явное объявление · строки 49–49

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91381"></a>

## dna::DescriptorReader::getTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 50 · prototype

```
TranslationUnit dna::DescriptorReader::getTranslationUnit() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91382"></a>

## dna::DescriptorReader::getRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 51 · prototype

```
RotationUnit dna::DescriptorReader::getRotationUnit() const
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91383"></a>

## dna::DescriptorReader::getCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 52 · prototype

```
CoordinateSystem dna::DescriptorReader::getCoordinateSystem() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91384"></a>

## dna::DescriptorReader::getRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 53 · prototype

```
RotationSequence dna::DescriptorReader::getRotationSequence() const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91385"></a>

## dna::DescriptorReader::getRotationSign

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 54 · prototype

```
RotationSign dna::DescriptorReader::getRotationSign() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91386"></a>

## dna::DescriptorReader::getFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 55 · prototype

```
FaceWindingOrder dna::DescriptorReader::getFaceWindingOrder() const
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91387"></a>

## dna::DescriptorReader::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 61 · prototype

```
std::uint16_t dna::DescriptorReader::getLODCount() const
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91388"></a>

## dna::DescriptorReader::getDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 67 · prototype

```
std::uint16_t dna::DescriptorReader::getDBMaxLOD() const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91389"></a>

## dna::DescriptorReader::getDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 73 · prototype

```
StringView dna::DescriptorReader::getDBComplexity() const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91390"></a>

## dna::DescriptorReader::getDBName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorReader.h, строка 80 · prototype

```
StringView dna::DescriptorReader::getDBName() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91391"></a>

## dna::DescriptorWriter::~DescriptorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 22 · prototype

```
dna::DescriptorWriter::~DescriptorWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89037)

<a id="sym-91392"></a>

## dna::DescriptorWriter::setName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 31 · prototype

```
void dna::DescriptorWriter::setName(const char * name)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91393"></a>

## dna::DescriptorWriter::setArchetype

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 32 · prototype

```
void dna::DescriptorWriter::setArchetype(Archetype archetype)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91394"></a>

## dna::DescriptorWriter::setGender

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 33 · prototype

```
void dna::DescriptorWriter::setGender(Gender gender)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91395"></a>

## dna::DescriptorWriter::setAge

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 34 · prototype

```
void dna::DescriptorWriter::setAge(std::uint16_t age)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91396"></a>

## dna::DescriptorWriter::clearMetaData

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 38 · prototype

```
void dna::DescriptorWriter::clearMetaData()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91397"></a>

## dna::DescriptorWriter::setMetaData

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 50 · prototype

```
void dna::DescriptorWriter::setMetaData(const char * key,const char * value)
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91398"></a>

## dna::DescriptorWriter::setTranslationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 51 · prototype

```
void dna::DescriptorWriter::setTranslationUnit(TranslationUnit unit)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91399"></a>

## dna::DescriptorWriter::setRotationUnit

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 52 · prototype

```
void dna::DescriptorWriter::setRotationUnit(RotationUnit unit)
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91400"></a>

## dna::DescriptorWriter::setCoordinateSystem

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 53 · prototype

```
void dna::DescriptorWriter::setCoordinateSystem(CoordinateSystem system)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91401"></a>

## dna::DescriptorWriter::setRotationSequence

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 54 · prototype

```
void dna::DescriptorWriter::setRotationSequence(RotationSequence rotationSequence)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91402"></a>

## dna::DescriptorWriter::setRotationSign

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 55 · prototype

```
void dna::DescriptorWriter::setRotationSign(const RotationSign & rotationSign)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91403"></a>

## dna::DescriptorWriter::setFaceWindingOrder

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 56 · prototype

```
void dna::DescriptorWriter::setFaceWindingOrder(FaceWindingOrder faceWindingOrder)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91404"></a>

## dna::DescriptorWriter::setLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 64 · prototype

```
void dna::DescriptorWriter::setLODCount(std::uint16_t lodCount)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91405"></a>

## dna::DescriptorWriter::setDBMaxLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 68 · prototype

```
void dna::DescriptorWriter::setDBMaxLOD(std::uint16_t lod)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91406"></a>

## dna::DescriptorWriter::setDBComplexity

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 76 · prototype

```
void dna::DescriptorWriter::setDBComplexity(const char * name)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91407"></a>

## dna::DescriptorWriter::setDBName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/DescriptorWriter.h, строка 84 · prototype

```
void dna::DescriptorWriter::setDBName(const char * name)
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91408"></a>

## dna::GeometryReader::~GeometryReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 21 · prototype

```
dna::GeometryReader::~GeometryReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88652)

<a id="sym-91409"></a>

## dna::GeometryReader::getVertexPositionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 31 · prototype

```
std::uint32_t dna::GeometryReader::getVertexPositionCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91410"></a>

## dna::GeometryReader::getVertexPosition

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 45 · prototype

```
Position dna::GeometryReader::getVertexPosition(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91411"></a>

## dna::GeometryReader::getVertexPositionXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 57 · prototype

```
ConstArrayView<float> dna::GeometryReader::getVertexPositionXs(std::uint16_t meshIndex) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91412"></a>

## dna::GeometryReader::getVertexPositionYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 69 · prototype

```
ConstArrayView<float> dna::GeometryReader::getVertexPositionYs(std::uint16_t meshIndex) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91413"></a>

## dna::GeometryReader::getVertexPositionZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 81 · prototype

```
ConstArrayView<float> dna::GeometryReader::getVertexPositionZs(std::uint16_t meshIndex) const
```

Явное объявление · строки 81–81

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91414"></a>

## dna::GeometryReader::getVertexTextureCoordinateCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 89 · prototype

```
std::uint32_t dna::GeometryReader::getVertexTextureCoordinateCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91415"></a>

## dna::GeometryReader::getVertexTextureCoordinate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 101 · prototype

```
TextureCoordinate dna::GeometryReader::getVertexTextureCoordinate(std::uint16_t meshIndex,std::uint32_t textureCoordinateIndex) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91416"></a>

## dna::GeometryReader::getVertexTextureCoordinateUs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 113 · prototype

```
ConstArrayView<float> dna::GeometryReader::getVertexTextureCoordinateUs(std::uint16_t meshIndex) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91417"></a>

## dna::GeometryReader::getVertexTextureCoordinateVs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 125 · prototype

```
ConstArrayView<float> dna::GeometryReader::getVertexTextureCoordinateVs(std::uint16_t meshIndex) const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91418"></a>

## dna::GeometryReader::getVertexNormalCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 133 · prototype

```
std::uint32_t dna::GeometryReader::getVertexNormalCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91419"></a>

## dna::GeometryReader::getVertexNormal

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 145 · prototype

```
Normal dna::GeometryReader::getVertexNormal(std::uint16_t meshIndex,std::uint32_t normalIndex) const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91420"></a>

## dna::GeometryReader::getVertexNormalXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 157 · prototype

```
ConstArrayView<float> dna::GeometryReader::getVertexNormalXs(std::uint16_t meshIndex) const
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91421"></a>

## dna::GeometryReader::getVertexNormalYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 169 · prototype

```
ConstArrayView<float> dna::GeometryReader::getVertexNormalYs(std::uint16_t meshIndex) const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91422"></a>

## dna::GeometryReader::getVertexNormalZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 181 · prototype

```
ConstArrayView<float> dna::GeometryReader::getVertexNormalZs(std::uint16_t meshIndex) const
```

Явное объявление · строки 181–181

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91423"></a>

## dna::GeometryReader::getVertexLayoutCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 191 · prototype

```
std::uint32_t dna::GeometryReader::getVertexLayoutCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91424"></a>

## dna::GeometryReader::getVertexLayout

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 210 · prototype

```
VertexLayout dna::GeometryReader::getVertexLayout(std::uint16_t meshIndex,std::uint32_t layoutIndex) const
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91425"></a>

## dna::GeometryReader::getVertexLayoutPositionIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 222 · prototype

```
ConstArrayView<std::uint32_t> dna::GeometryReader::getVertexLayoutPositionIndices(std::uint16_t meshIndex) const
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91426"></a>

## dna::GeometryReader::getVertexLayoutTextureCoordinateIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 234 · prototype

```
ConstArrayView<std::uint32_t> dna::GeometryReader::getVertexLayoutTextureCoordinateIndices(std::uint16_t meshIndex) const
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91427"></a>

## dna::GeometryReader::getVertexLayoutNormalIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 246 · prototype

```
ConstArrayView<std::uint32_t> dna::GeometryReader::getVertexLayoutNormalIndices(std::uint16_t meshIndex) const
```

Явное объявление · строки 246–246

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91428"></a>

## dna::GeometryReader::getFaceCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 254 · prototype

```
std::uint32_t dna::GeometryReader::getFaceCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 254–254

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91429"></a>

## dna::GeometryReader::getFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 269 · prototype

```
ConstArrayView<std::uint32_t> dna::GeometryReader::getFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex) const
```

Явное объявление · строки 269–269

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91430"></a>

## dna::GeometryReader::getMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 277 · prototype

```
std::uint16_t dna::GeometryReader::getMaximumInfluencePerVertex(std::uint16_t meshIndex) const
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91431"></a>

## dna::GeometryReader::getSkinWeightsCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 285 · prototype

```
std::uint32_t dna::GeometryReader::getSkinWeightsCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91432"></a>

## dna::GeometryReader::getSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 298 · prototype

```
ConstArrayView<float> dna::GeometryReader::getSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Явное объявление · строки 298–298

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91433"></a>

## dna::GeometryReader::getSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 314 · prototype

```
ConstArrayView<std::uint16_t> dna::GeometryReader::getSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex) const
```

Явное объявление · строки 314–314

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91434"></a>

## dna::GeometryReader::getBlendShapeTargetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 323 · prototype

```
std::uint16_t dna::GeometryReader::getBlendShapeTargetCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 323–323

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91435"></a>

## dna::GeometryReader::getBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 335 · prototype

```
std::uint16_t dna::GeometryReader::getBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Явное объявление · строки 335–335

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91436"></a>

## dna::GeometryReader::getBlendShapeTargetDeltaCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 347 · prototype

```
std::uint32_t dna::GeometryReader::getBlendShapeTargetDeltaCount(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Явное объявление · строки 347–347

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91437"></a>

## dna::GeometryReader::getBlendShapeTargetDelta

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 363 · prototype

```
Delta dna::GeometryReader::getBlendShapeTargetDelta(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint32_t deltaIndex) const
```

Явное объявление · строки 363–363

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91438"></a>

## dna::GeometryReader::getBlendShapeTargetDeltaXs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 381 · prototype

```
ConstArrayView<float> dna::GeometryReader::getBlendShapeTargetDeltaXs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Явное объявление · строки 381–381

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91439"></a>

## dna::GeometryReader::getBlendShapeTargetDeltaYs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 398 · prototype

```
ConstArrayView<float> dna::GeometryReader::getBlendShapeTargetDeltaYs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Явное объявление · строки 398–398

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91440"></a>

## dna::GeometryReader::getBlendShapeTargetDeltaZs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 415 · prototype

```
ConstArrayView<float> dna::GeometryReader::getBlendShapeTargetDeltaZs(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Явное объявление · строки 415–415

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91441"></a>

## dna::GeometryReader::getBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryReader.h, строка 434 · prototype

```
ConstArrayView<std::uint32_t> dna::GeometryReader::getBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex) const
```

Явное объявление · строки 434–434

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91442"></a>

## dna::GeometryWriter::~GeometryWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 21 · prototype

```
dna::GeometryWriter::~GeometryWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89040)

<a id="sym-91443"></a>

## dna::GeometryWriter::clearMeshes

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 27 · prototype

```
void dna::GeometryWriter::clearMeshes()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91444"></a>

## dna::GeometryWriter::deleteMesh

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 35 · prototype

```
void dna::GeometryWriter::deleteMesh(std::uint16_t meshIndex)
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91445"></a>

## dna::GeometryWriter::setVertexPositions

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 48 · prototype

```
void dna::GeometryWriter::setVertexPositions(std::uint16_t meshIndex,const Position * positions,std::uint32_t count)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91446"></a>

## dna::GeometryWriter::setVertexTextureCoordinates

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 61 · prototype

```
void dna::GeometryWriter::setVertexTextureCoordinates(std::uint16_t meshIndex,const TextureCoordinate * textureCoordinates,std::uint32_t count)
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91447"></a>

## dna::GeometryWriter::setVertexNormals

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 76 · prototype

```
void dna::GeometryWriter::setVertexNormals(std::uint16_t meshIndex,const Normal * normals,std::uint32_t count)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91448"></a>

## dna::GeometryWriter::setVertexLayouts

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 89 · prototype

```
void dna::GeometryWriter::setVertexLayouts(std::uint16_t meshIndex,const VertexLayout * layouts,std::uint32_t count)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91449"></a>

## dna::GeometryWriter::clearFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 97 · prototype

```
void dna::GeometryWriter::clearFaceVertexLayoutIndices(std::uint16_t meshIndex)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91450"></a>

## dna::GeometryWriter::setFaceVertexLayoutIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 116 · prototype

```
void dna::GeometryWriter::setFaceVertexLayoutIndices(std::uint16_t meshIndex,std::uint32_t faceIndex,const std::uint32_t * layoutIndices,std::uint32_t count)
```

Явное объявление · строки 116–116

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91451"></a>

## dna::GeometryWriter::setMaximumInfluencePerVertex

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 126 · prototype

```
void dna::GeometryWriter::setMaximumInfluencePerVertex(std::uint16_t meshIndex,std::uint16_t maxInfluenceCount)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91452"></a>

## dna::GeometryWriter::clearSkinWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 134 · prototype

```
void dna::GeometryWriter::clearSkinWeights(std::uint16_t meshIndex)
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91453"></a>

## dna::GeometryWriter::setSkinWeightsValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 152 · prototype

```
void dna::GeometryWriter::setSkinWeightsValues(std::uint16_t meshIndex,std::uint32_t vertexIndex,const float * weights,std::uint16_t count)
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91454"></a>

## dna::GeometryWriter::setSkinWeightsJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 174 · prototype

```
void dna::GeometryWriter::setSkinWeightsJointIndices(std::uint16_t meshIndex,std::uint32_t vertexIndex,const std::uint16_t * jointIndices,std::uint16_t count)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91455"></a>

## dna::GeometryWriter::clearBlendShapeTargets

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 185 · prototype

```
void dna::GeometryWriter::clearBlendShapeTargets(std::uint16_t meshIndex)
```

Явное объявление · строки 185–185

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91456"></a>

## dna::GeometryWriter::setBlendShapeChannelIndex

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 201 · prototype

```
void dna::GeometryWriter::setBlendShapeChannelIndex(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,std::uint16_t blendShapeChannelIndex)
```

Явное объявление · строки 201–201

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91457"></a>

## dna::GeometryWriter::setBlendShapeTargetDeltas

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 219 · prototype

```
void dna::GeometryWriter::setBlendShapeTargetDeltas(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const Delta * deltas,std::uint32_t count)
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91458"></a>

## dna::GeometryWriter::setBlendShapeTargetVertexIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/GeometryWriter.h, строка 241 · prototype

```
void dna::GeometryWriter::setBlendShapeTargetVertexIndices(std::uint16_t meshIndex,std::uint16_t blendShapeTargetIndex,const std::uint32_t * vertexIndices,std::uint32_t count)
```

Явное объявление · строки 241–241

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91459"></a>

## dna::HeaderReader::~HeaderReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/HeaderReader.h, строка 18 · prototype

```
dna::HeaderReader::~HeaderReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88648)

<a id="sym-91460"></a>

## dna::HeaderReader::getFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/HeaderReader.h, строка 21 · prototype

```
std::uint16_t dna::HeaderReader::getFileFormatGeneration() const
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91461"></a>

## dna::HeaderReader::getFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/HeaderReader.h, строка 22 · prototype

```
std::uint16_t dna::HeaderReader::getFileFormatVersion() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91462"></a>

## dna::HeaderWriter::~HeaderWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/HeaderWriter.h, строка 19 · prototype

```
dna::HeaderWriter::~HeaderWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89036)

<a id="sym-91463"></a>

## dna::HeaderWriter::setFileFormatGeneration

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/HeaderWriter.h, строка 22 · prototype

```
void dna::HeaderWriter::setFileFormatGeneration(std::uint16_t generation)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91464"></a>

## dna::HeaderWriter::setFileFormatVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/HeaderWriter.h, строка 23 · prototype

```
void dna::HeaderWriter::setFileFormatVersion(std::uint16_t version)
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91465"></a>

## dna::JointBehaviorMetadataReader::~JointBehaviorMetadataReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/JointBehaviorMetadataReader.h, строка 19 · prototype

```
dna::JointBehaviorMetadataReader::~JointBehaviorMetadataReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88656)

<a id="sym-91466"></a>

## dna::JointBehaviorMetadataReader::getJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/JointBehaviorMetadataReader.h, строка 33 · prototype

```
TranslationRepresentation dna::JointBehaviorMetadataReader::getJointTranslationRepresentation(std::uint16_t jointIndex) const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91467"></a>

## dna::JointBehaviorMetadataReader::getJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/JointBehaviorMetadataReader.h, строка 45 · prototype

```
RotationRepresentation dna::JointBehaviorMetadataReader::getJointRotationRepresentation(std::uint16_t jointIndex) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91468"></a>

## dna::JointBehaviorMetadataReader::getJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/JointBehaviorMetadataReader.h, строка 57 · prototype

```
ScaleRepresentation dna::JointBehaviorMetadataReader::getJointScaleRepresentation(std::uint16_t jointIndex) const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91469"></a>

## dna::JointBehaviorMetadataWriter::~JointBehaviorMetadataWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/JointBehaviorMetadataWriter.h, строка 19 · prototype

```
dna::JointBehaviorMetadataWriter::~JointBehaviorMetadataWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89044)

<a id="sym-91470"></a>

## dna::JointBehaviorMetadataWriter::clearJointRepresentations

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/JointBehaviorMetadataWriter.h, строка 25 · prototype

```
void dna::JointBehaviorMetadataWriter::clearJointRepresentations()
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91471"></a>

## dna::JointBehaviorMetadataWriter::setJointTranslationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/JointBehaviorMetadataWriter.h, строка 38 · prototype

```
void dna::JointBehaviorMetadataWriter::setJointTranslationRepresentation(std::uint16_t jointIndex,TranslationRepresentation representation)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91472"></a>

## dna::JointBehaviorMetadataWriter::setJointRotationRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/JointBehaviorMetadataWriter.h, строка 51 · prototype

```
void dna::JointBehaviorMetadataWriter::setJointRotationRepresentation(std::uint16_t jointIndex,RotationRepresentation representation)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91473"></a>

## dna::JointBehaviorMetadataWriter::setJointScaleRepresentation

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/JointBehaviorMetadataWriter.h, строка 64 · prototype

```
void dna::JointBehaviorMetadataWriter::setJointScaleRepresentation(std::uint16_t jointIndex,ScaleRepresentation representation)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91474"></a>

## dna::MachineLearnedBehaviorExtReader::~MachineLearnedBehaviorExtReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 22 · prototype

```
dna::MachineLearnedBehaviorExtReader::~MachineLearnedBehaviorExtReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88657)

<a id="sym-91475"></a>

## dna::MachineLearnedBehaviorExtReader::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 28 · prototype

```
std::uint16_t dna::MachineLearnedBehaviorExtReader::getMLTypeCount() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91476"></a>

## dna::MachineLearnedBehaviorExtReader::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 38 · prototype

```
std::uint16_t dna::MachineLearnedBehaviorExtReader::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91477"></a>

## dna::MachineLearnedBehaviorExtReader::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 50 · prototype

```
std::uint16_t dna::MachineLearnedBehaviorExtReader::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91478"></a>

## dna::MachineLearnedBehaviorExtReader::getMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 67 · prototype

```
MachineLearnedBehaviorOperationType dna::MachineLearnedBehaviorExtReader::getMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91479"></a>

## dna::MachineLearnedBehaviorExtReader::getMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 86 · prototype

```
ConstArrayView<std::uint32_t> dna::MachineLearnedBehaviorExtReader::getMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91480"></a>

## dna::MachineLearnedBehaviorExtReader::getMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 111 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorExtReader::getMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91481"></a>

## dna::MachineLearnedBehaviorExtReader::getMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 136 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorExtReader::getMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91482"></a>

## dna::MachineLearnedBehaviorExtReader::getMLOperationIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 151 · prototype

```
std::uint16_t dna::MachineLearnedBehaviorExtReader::getMLOperationIndexListCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91483"></a>

## dna::MachineLearnedBehaviorExtReader::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 169 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorExtReader::getMLOperationIndicesForLOD(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod) const
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91484"></a>

## dna::MachineLearnedBehaviorExtReader::getMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 177 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorExtReader::getMLJointsInputIndices() const
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91485"></a>

## dna::MachineLearnedBehaviorExtReader::getMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 182 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorExtReader::getMLJointsOutputIndices() const
```

Явное объявление · строки 182–182

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91486"></a>

## dna::MachineLearnedBehaviorExtReader::getMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 187 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorExtReader::getMLJointsParameterKeys() const
```

Явное объявление · строки 187–187

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91487"></a>

## dna::MachineLearnedBehaviorExtReader::getMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtReader.h, строка 192 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorExtReader::getMLJointsParameterValues() const
```

Явное объявление · строки 192–192

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91488"></a>

## dna::MachineLearnedBehaviorExtWriter::~MachineLearnedBehaviorExtWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 21 · prototype

```
dna::MachineLearnedBehaviorExtWriter::~MachineLearnedBehaviorExtWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89045)

<a id="sym-91489"></a>

## dna::MachineLearnedBehaviorExtWriter::clearMLExtData

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 27 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::clearMLExtData()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91490"></a>

## dna::MachineLearnedBehaviorExtWriter::clearMLOperationSets

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 33 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::clearMLOperationSets(std::uint16_t mlTypeIndex)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91491"></a>

## dna::MachineLearnedBehaviorExtWriter::clearMLOperations

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 41 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::clearMLOperations(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91492"></a>

## dna::MachineLearnedBehaviorExtWriter::setMLOperationType

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 56 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setMLOperationType(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,MachineLearnedBehaviorOperationType operationType)
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91493"></a>

## dna::MachineLearnedBehaviorExtWriter::setMLOperationParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 76 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setMLOperationParameters(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint32_t * parameters,std::uint16_t count)
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91494"></a>

## dna::MachineLearnedBehaviorExtWriter::setMLOperationDependencyOperationSetIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 100 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setMLOperationDependencyOperationSetIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91495"></a>

## dna::MachineLearnedBehaviorExtWriter::setMLOperationDependencyOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 124 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setMLOperationDependencyOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex,const std::uint16_t * indices,std::uint16_t count)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91496"></a>

## dna::MachineLearnedBehaviorExtWriter::clearMLOperationIndicesAndLODMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 132 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::clearMLOperationIndicesAndLODMappings()
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91497"></a>

## dna::MachineLearnedBehaviorExtWriter::clearMLOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 140 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::clearMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91498"></a>

## dna::MachineLearnedBehaviorExtWriter::clearLODMLOperationMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 148 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::clearLODMLOperationMappings(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex)
```

Явное объявление · строки 148–148

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91499"></a>

## dna::MachineLearnedBehaviorExtWriter::setMLOperationIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 174 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setMLOperationIndices(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t index,const std::uint16_t * mlOperationIndices,std::uint16_t count)
```

Явное объявление · строки 174–174

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91500"></a>

## dna::MachineLearnedBehaviorExtWriter::setLODMLOperationMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 191 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setLODMLOperationMapping(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t lod,std::uint16_t index)
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91501"></a>

## dna::MachineLearnedBehaviorExtWriter::setMLJointsInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 204 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setMLJointsInputIndices(const std::uint16_t * inputIndices,std::uint16_t count)
```

Явное объявление · строки 204–204

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91502"></a>

## dna::MachineLearnedBehaviorExtWriter::setMLJointsOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 213 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setMLJointsOutputIndices(const std::uint16_t * outputIndices,std::uint16_t count)
```

Явное объявление · строки 213–213

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91503"></a>

## dna::MachineLearnedBehaviorExtWriter::setMLJointsParameterKeys

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 222 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setMLJointsParameterKeys(const std::uint16_t * parameterKeys,std::uint16_t count)
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91504"></a>

## dna::MachineLearnedBehaviorExtWriter::setMLJointsParameterValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorExtWriter.h, строка 231 · prototype

```
void dna::MachineLearnedBehaviorExtWriter::setMLJointsParameterValues(const std::uint16_t * parameterValues,std::uint16_t count)
```

Явное объявление · строки 231–231

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91505"></a>

## dna::MachineLearnedBehaviorReader::~MachineLearnedBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 21 · prototype

```
dna::MachineLearnedBehaviorReader::~MachineLearnedBehaviorReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88653)

<a id="sym-91506"></a>

## dna::MachineLearnedBehaviorReader::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 27 · prototype

```
std::uint16_t dna::MachineLearnedBehaviorReader::getMLControlCount() const
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91507"></a>

## dna::MachineLearnedBehaviorReader::getMLControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 36 · prototype

```
StringView dna::MachineLearnedBehaviorReader::getMLControlName(std::uint16_t index) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91508"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 40 · prototype

```
std::uint16_t dna::MachineLearnedBehaviorReader::getNeuralNetworkCount() const
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91509"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 46 · prototype

```
std::uint16_t dna::MachineLearnedBehaviorReader::getNeuralNetworkIndexListCount() const
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91510"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 56 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorReader::getNeuralNetworkIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91511"></a>

## dna::MachineLearnedBehaviorReader::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 64 · prototype

```
std::uint16_t dna::MachineLearnedBehaviorReader::getMeshRegionCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91512"></a>

## dna::MachineLearnedBehaviorReader::getMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 77 · prototype

```
StringView dna::MachineLearnedBehaviorReader::getMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

Явное объявление · строки 77–77

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91513"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 92 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorReader::getNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex) const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91514"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 103 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorReader::getNeuralNetworkInputIndices(std::uint16_t netIndex) const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91515"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 113 · prototype

```
ConstArrayView<std::uint16_t> dna::MachineLearnedBehaviorReader::getNeuralNetworkOutputIndices(std::uint16_t netIndex) const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91516"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 122 · prototype

```
std::uint16_t dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerCount(std::uint16_t netIndex) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91517"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 136 · prototype

```
ActivationFunction dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Явное объявление · строки 136–136

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91518"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 152 · prototype

```
ConstArrayView<float> dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Явное объявление · строки 152–152

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91519"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 168 · prototype

```
ConstArrayView<float> dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Явное объявление · строки 168–168

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91520"></a>

## dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorReader.h, строка 183 · prototype

```
ConstArrayView<float> dna::MachineLearnedBehaviorReader::getNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex) const
```

Явное объявление · строки 183–183

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91521"></a>

## dna::MachineLearnedBehaviorWriter::~MachineLearnedBehaviorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 21 · prototype

```
dna::MachineLearnedBehaviorWriter::~MachineLearnedBehaviorWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89041)

<a id="sym-91522"></a>

## dna::MachineLearnedBehaviorWriter::clearMLControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 27 · prototype

```
void dna::MachineLearnedBehaviorWriter::clearMLControlNames()
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91523"></a>

## dna::MachineLearnedBehaviorWriter::setMLControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 40 · prototype

```
void dna::MachineLearnedBehaviorWriter::setMLControlName(std::uint16_t index,const char * name)
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91524"></a>

## dna::MachineLearnedBehaviorWriter::clearNeuralNetworks

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 44 · prototype

```
void dna::MachineLearnedBehaviorWriter::clearNeuralNetworks()
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91525"></a>

## dna::MachineLearnedBehaviorWriter::clearNeuralNetworkIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 48 · prototype

```
void dna::MachineLearnedBehaviorWriter::clearNeuralNetworkIndices()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91526"></a>

## dna::MachineLearnedBehaviorWriter::setNeuralNetworkIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 67 · prototype

```
void dna::MachineLearnedBehaviorWriter::setNeuralNetworkIndices(std::uint16_t index,const std::uint16_t * netIndices,std::uint16_t count)
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91527"></a>

## dna::MachineLearnedBehaviorWriter::clearLODNeuralNetworkMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 71 · prototype

```
void dna::MachineLearnedBehaviorWriter::clearLODNeuralNetworkMappings()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91528"></a>

## dna::MachineLearnedBehaviorWriter::setLODNeuralNetworkMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 80 · prototype

```
void dna::MachineLearnedBehaviorWriter::setLODNeuralNetworkMapping(std::uint16_t lod,std::uint16_t index)
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91529"></a>

## dna::MachineLearnedBehaviorWriter::clearMeshRegionNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 84 · prototype

```
void dna::MachineLearnedBehaviorWriter::clearMeshRegionNames()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91530"></a>

## dna::MachineLearnedBehaviorWriter::clearMeshRegionNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 92 · prototype

```
void dna::MachineLearnedBehaviorWriter::clearMeshRegionNames(std::uint16_t meshIndex)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91531"></a>

## dna::MachineLearnedBehaviorWriter::setMeshRegionName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 107 · prototype

```
void dna::MachineLearnedBehaviorWriter::setMeshRegionName(std::uint16_t meshIndex,std::uint16_t regionIndex,const char * name)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91532"></a>

## dna::MachineLearnedBehaviorWriter::clearNeuralNetworkIndicesPerMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 111 · prototype

```
void dna::MachineLearnedBehaviorWriter::clearNeuralNetworkIndicesPerMeshRegion()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91533"></a>

## dna::MachineLearnedBehaviorWriter::setNeuralNetworkIndicesForMeshRegion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 128 · prototype

```
void dna::MachineLearnedBehaviorWriter::setNeuralNetworkIndicesForMeshRegion(std::uint16_t meshIndex,std::uint16_t regionIndex,const std::uint16_t * netIndices,std::uint16_t count)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91534"></a>

## dna::MachineLearnedBehaviorWriter::deleteNeuralNetwork

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 140 · prototype

```
void dna::MachineLearnedBehaviorWriter::deleteNeuralNetwork(std::uint16_t netIndex)
```

Явное объявление · строки 140–140

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91535"></a>

## dna::MachineLearnedBehaviorWriter::setNeuralNetworkInputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 153 · prototype

```
void dna::MachineLearnedBehaviorWriter::setNeuralNetworkInputIndices(std::uint16_t netIndex,const std::uint16_t * inputIndices,std::uint16_t count)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91536"></a>

## dna::MachineLearnedBehaviorWriter::setNeuralNetworkOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 166 · prototype

```
void dna::MachineLearnedBehaviorWriter::setNeuralNetworkOutputIndices(std::uint16_t netIndex,const std::uint16_t * outputIndices,std::uint16_t count)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91537"></a>

## dna::MachineLearnedBehaviorWriter::clearNeuralNetworkLayers

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 177 · prototype

```
void dna::MachineLearnedBehaviorWriter::clearNeuralNetworkLayers(std::uint16_t netIndex)
```

Явное объявление · строки 177–177

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91538"></a>

## dna::MachineLearnedBehaviorWriter::setNeuralNetworkLayerActivationFunction

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 190 · prototype

```
void dna::MachineLearnedBehaviorWriter::setNeuralNetworkLayerActivationFunction(std::uint16_t netIndex,std::uint16_t layerIndex,ActivationFunction function)
```

Явное объявление · строки 190–190

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91539"></a>

## dna::MachineLearnedBehaviorWriter::setNeuralNetworkLayerActivationFunctionParameters

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 207 · prototype

```
void dna::MachineLearnedBehaviorWriter::setNeuralNetworkLayerActivationFunctionParameters(std::uint16_t netIndex,std::uint16_t layerIndex,const float * activationFunctionParameters,std::uint16_t count)
```

Явное объявление · строки 207–207

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91540"></a>

## dna::MachineLearnedBehaviorWriter::setNeuralNetworkLayerBiases

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 225 · prototype

```
void dna::MachineLearnedBehaviorWriter::setNeuralNetworkLayerBiases(std::uint16_t netIndex,std::uint16_t layerIndex,const float * biases,std::uint32_t count)
```

Явное объявление · строки 225–225

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91541"></a>

## dna::MachineLearnedBehaviorWriter::setNeuralNetworkLayerWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/MachineLearnedBehaviorWriter.h, строка 243 · prototype

```
void dna::MachineLearnedBehaviorWriter::setNeuralNetworkLayerWeights(std::uint16_t netIndex,std::uint16_t layerIndex,const float * weights,std::uint32_t count)
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91542"></a>

## dna::RBFBehaviorReader::~RBFBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 23 · prototype

```
dna::RBFBehaviorReader::~RBFBehaviorReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88654)

<a id="sym-91543"></a>

## dna::RBFBehaviorReader::getRBFPoseCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 26 · prototype

```
std::uint16_t dna::RBFBehaviorReader::getRBFPoseCount() const
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91544"></a>

## dna::RBFBehaviorReader::getRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 35 · prototype

```
StringView dna::RBFBehaviorReader::getRBFPoseName(std::uint16_t poseIndex) const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91545"></a>

## dna::RBFBehaviorReader::getRBFPoseJointOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 45 · prototype

```
ConstArrayView<std::uint16_t> dna::RBFBehaviorReader::getRBFPoseJointOutputIndices(std::uint16_t poseIndex) const
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91546"></a>

## dna::RBFBehaviorReader::getRBFPoseBlendShapeChannelOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 54 · prototype

```
ConstArrayView<std::uint16_t> dna::RBFBehaviorReader::getRBFPoseBlendShapeChannelOutputIndices(std::uint16_t poseIndex) const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91547"></a>

## dna::RBFBehaviorReader::getRBFPoseAnimatedMapOutputIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 63 · prototype

```
ConstArrayView<std::uint16_t> dna::RBFBehaviorReader::getRBFPoseAnimatedMapOutputIndices(std::uint16_t poseIndex) const
```

Явное объявление · строки 63–63

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91548"></a>

## dna::RBFBehaviorReader::getRBFPoseJointOutputValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 71 · prototype

```
ConstArrayView<float> dna::RBFBehaviorReader::getRBFPoseJointOutputValues(std::uint16_t poseIndex) const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91549"></a>

## dna::RBFBehaviorReader::getRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 79 · prototype

```
float dna::RBFBehaviorReader::getRBFPoseScale(std::uint16_t poseIndex) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91550"></a>

## dna::RBFBehaviorReader::getRBFPoseControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 86 · prototype

```
std::uint16_t dna::RBFBehaviorReader::getRBFPoseControlCount() const
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91551"></a>

## dna::RBFBehaviorReader::getRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 95 · prototype

```
StringView dna::RBFBehaviorReader::getRBFPoseControlName(std::uint16_t poseControlIndex) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91552"></a>

## dna::RBFBehaviorReader::getRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 108 · prototype

```
ConstArrayView<std::uint16_t> dna::RBFBehaviorReader::getRBFPoseInputControlIndices(std::uint16_t poseIndex) const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91553"></a>

## dna::RBFBehaviorReader::getRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 123 · prototype

```
ConstArrayView<std::uint16_t> dna::RBFBehaviorReader::getRBFPoseOutputControlIndices(std::uint16_t poseIndex) const
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91554"></a>

## dna::RBFBehaviorReader::getRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 135 · prototype

```
ConstArrayView<float> dna::RBFBehaviorReader::getRBFPoseOutputControlWeights(std::uint16_t poseIndex) const
```

Явное объявление · строки 135–135

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91555"></a>

## dna::RBFBehaviorReader::getRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 139 · prototype

```
std::uint16_t dna::RBFBehaviorReader::getRBFSolverCount() const
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91556"></a>

## dna::RBFBehaviorReader::getRBFSolverIndexListCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 145 · prototype

```
std::uint16_t dna::RBFBehaviorReader::getRBFSolverIndexListCount() const
```

Явное объявление · строки 145–145

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91557"></a>

## dna::RBFBehaviorReader::getRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 155 · prototype

```
ConstArrayView<std::uint16_t> dna::RBFBehaviorReader::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 155–155

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91558"></a>

## dna::RBFBehaviorReader::getRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 164 · prototype

```
StringView dna::RBFBehaviorReader::getRBFSolverName(std::uint16_t solverIndex) const
```

Явное объявление · строки 164–164

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91559"></a>

## dna::RBFBehaviorReader::getRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 191 · prototype

```
ConstArrayView<std::uint16_t> dna::RBFBehaviorReader::getRBFSolverRawControlIndices(std::uint16_t solverIndex) const
```

Явное объявление · строки 191–191

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91560"></a>

## dna::RBFBehaviorReader::getRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 200 · prototype

```
ConstArrayView<std::uint16_t> dna::RBFBehaviorReader::getRBFSolverPoseIndices(std::uint16_t solverIndex) const
```

Явное объявление · строки 200–200

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91561"></a>

## dna::RBFBehaviorReader::getRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 209 · prototype

```
ConstArrayView<float> dna::RBFBehaviorReader::getRBFSolverRawControlValues(std::uint16_t solverIndex) const
```

Явное объявление · строки 209–209

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91562"></a>

## dna::RBFBehaviorReader::getRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 220 · prototype

```
RBFSolverType dna::RBFBehaviorReader::getRBFSolverType(std::uint16_t solverIndex) const
```

Явное объявление · строки 220–220

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91563"></a>

## dna::RBFBehaviorReader::getRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 228 · prototype

```
float dna::RBFBehaviorReader::getRBFSolverRadius(std::uint16_t solverIndex) const
```

Явное объявление · строки 228–228

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91564"></a>

## dna::RBFBehaviorReader::getRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 236 · prototype

```
AutomaticRadius dna::RBFBehaviorReader::getRBFSolverAutomaticRadius(std::uint16_t solverIndex) const
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91565"></a>

## dna::RBFBehaviorReader::getRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 244 · prototype

```
float dna::RBFBehaviorReader::getRBFSolverWeightThreshold(std::uint16_t solverIndex) const
```

Явное объявление · строки 244–244

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91566"></a>

## dna::RBFBehaviorReader::getRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 252 · prototype

```
RBFDistanceMethod dna::RBFBehaviorReader::getRBFSolverDistanceMethod(std::uint16_t solverIndex) const
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91567"></a>

## dna::RBFBehaviorReader::getRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 263 · prototype

```
RBFNormalizeMethod dna::RBFBehaviorReader::getRBFSolverNormalizeMethod(std::uint16_t solverIndex) const
```

Явное объявление · строки 263–263

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91568"></a>

## dna::RBFBehaviorReader::getRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 271 · prototype

```
RBFFunctionType dna::RBFBehaviorReader::getRBFSolverFunctionType(std::uint16_t solverIndex) const
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91569"></a>

## dna::RBFBehaviorReader::getRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorReader.h, строка 279 · prototype

```
TwistAxis dna::RBFBehaviorReader::getRBFSolverTwistAxis(std::uint16_t solverIndex) const
```

Явное объявление · строки 279–279

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91570"></a>

## dna::RBFBehaviorWriter::~RBFBehaviorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 23 · prototype

```
dna::RBFBehaviorWriter::~RBFBehaviorWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89042)

<a id="sym-91571"></a>

## dna::RBFBehaviorWriter::clearRBFPoses

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 29 · prototype

```
void dna::RBFBehaviorWriter::clearRBFPoses()
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91572"></a>

## dna::RBFBehaviorWriter::setRBFPoseName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 42 · prototype

```
void dna::RBFBehaviorWriter::setRBFPoseName(std::uint16_t poseIndex,const char * name)
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91573"></a>

## dna::RBFBehaviorWriter::setRBFPoseScale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 53 · prototype

```
void dna::RBFBehaviorWriter::setRBFPoseScale(std::uint16_t poseIndex,float scale)
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91574"></a>

## dna::RBFBehaviorWriter::clearRBFPoseControlNames

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 57 · prototype

```
void dna::RBFBehaviorWriter::clearRBFPoseControlNames()
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91575"></a>

## dna::RBFBehaviorWriter::setRBFPoseControlName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 70 · prototype

```
void dna::RBFBehaviorWriter::setRBFPoseControlName(std::uint16_t poseControlIndex,const char * name)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91576"></a>

## dna::RBFBehaviorWriter::setRBFPoseInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 86 · prototype

```
void dna::RBFBehaviorWriter::setRBFPoseInputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

Явное объявление · строки 86–86

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91577"></a>

## dna::RBFBehaviorWriter::setRBFPoseOutputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 107 · prototype

```
void dna::RBFBehaviorWriter::setRBFPoseOutputControlIndices(std::uint16_t poseIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91578"></a>

## dna::RBFBehaviorWriter::setRBFPoseOutputControlWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 124 · prototype

```
void dna::RBFBehaviorWriter::setRBFPoseOutputControlWeights(std::uint16_t poseIndex,const float * controlWeights,std::uint16_t controlWeightCount)
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91579"></a>

## dna::RBFBehaviorWriter::clearRBFSolvers

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 130 · prototype

```
void dna::RBFBehaviorWriter::clearRBFSolvers()
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91580"></a>

## dna::RBFBehaviorWriter::clearRBFSolverIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 134 · prototype

```
void dna::RBFBehaviorWriter::clearRBFSolverIndices()
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91581"></a>

## dna::RBFBehaviorWriter::setRBFSolverIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 153 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverIndices(std::uint16_t index,const std::uint16_t * solverIndices,std::uint16_t count)
```

Явное объявление · строки 153–153

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91582"></a>

## dna::RBFBehaviorWriter::clearLODRBFSolverMappings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 157 · prototype

```
void dna::RBFBehaviorWriter::clearLODRBFSolverMappings()
```

Явное объявление · строки 157–157

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91583"></a>

## dna::RBFBehaviorWriter::setLODRBFSolverMapping

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 166 · prototype

```
void dna::RBFBehaviorWriter::setLODRBFSolverMapping(std::uint16_t lod,std::uint16_t index)
```

Явное объявление · строки 166–166

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91584"></a>

## dna::RBFBehaviorWriter::setRBFSolverName

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 179 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverName(std::uint16_t solverIndex,const char * name)
```

Явное объявление · строки 179–179

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91585"></a>

## dna::RBFBehaviorWriter::setRBFSolverRawControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 210 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverRawControlIndices(std::uint16_t solverIndex,const std::uint16_t * rawControlIndices,std::uint16_t count)
```

Явное объявление · строки 210–210

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91586"></a>

## dna::RBFBehaviorWriter::setRBFSolverPoseIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 221 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverPoseIndices(std::uint16_t solverIndex,const std::uint16_t * poseIndices,std::uint16_t count)
```

Явное объявление · строки 221–221

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91587"></a>

## dna::RBFBehaviorWriter::setRBFSolverRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 234 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverRawControlValues(std::uint16_t solverIndex,const float * values,std::uint16_t count)
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91588"></a>

## dna::RBFBehaviorWriter::setRBFSolverType

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 245 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverType(std::uint16_t solverIndex,RBFSolverType type)
```

Явное объявление · строки 245–245

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91589"></a>

## dna::RBFBehaviorWriter::setRBFSolverRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 256 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverRadius(std::uint16_t solverIndex,float radius)
```

Явное объявление · строки 256–256

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91590"></a>

## dna::RBFBehaviorWriter::setRBFSolverAutomaticRadius

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 267 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverAutomaticRadius(std::uint16_t solverIndex,AutomaticRadius automaticRadius)
```

Явное объявление · строки 267–267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91591"></a>

## dna::RBFBehaviorWriter::setRBFSolverWeightThreshold

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 278 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverWeightThreshold(std::uint16_t solverIndex,float weightThreshold)
```

Явное объявление · строки 278–278

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91592"></a>

## dna::RBFBehaviorWriter::setRBFSolverDistanceMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 289 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverDistanceMethod(std::uint16_t solverIndex,RBFDistanceMethod distanceMethod)
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91593"></a>

## dna::RBFBehaviorWriter::setRBFSolverNormalizeMethod

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 300 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverNormalizeMethod(std::uint16_t solverIndex,RBFNormalizeMethod normalizeMethod)
```

Явное объявление · строки 300–300

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91594"></a>

## dna::RBFBehaviorWriter::setRBFSolverFunctionType

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 311 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverFunctionType(std::uint16_t solverIndex,RBFFunctionType functionType)
```

Явное объявление · строки 311–311

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91595"></a>

## dna::RBFBehaviorWriter::setRBFSolverTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/RBFBehaviorWriter.h, строка 322 · prototype

```
void dna::RBFBehaviorWriter::setRBFSolverTwistAxis(std::uint16_t solverIndex,TwistAxis twistAxis)
```

Явное объявление · строки 322–322

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91596"></a>

## dna::TwistSwingBehaviorReader::~TwistSwingBehaviorReader

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 22 · prototype

```
dna::TwistSwingBehaviorReader::~TwistSwingBehaviorReader()
```

[Разбор связанной реализации](symbols-0089.md#sym-88655)

<a id="sym-91597"></a>

## dna::TwistSwingBehaviorReader::getTwistCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 28 · prototype

```
std::uint16_t dna::TwistSwingBehaviorReader::getTwistCount() const
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91598"></a>

## dna::TwistSwingBehaviorReader::getTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 36 · prototype

```
TwistAxis dna::TwistSwingBehaviorReader::getTwistSetupTwistAxis(std::uint16_t twistIndex) const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91599"></a>

## dna::TwistSwingBehaviorReader::getTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 47 · prototype

```
ConstArrayView<std::uint16_t> dna::TwistSwingBehaviorReader::getTwistInputControlIndices(std::uint16_t twistIndex) const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91600"></a>

## dna::TwistSwingBehaviorReader::getTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 56 · prototype

```
ConstArrayView<std::uint16_t> dna::TwistSwingBehaviorReader::getTwistOutputJointIndices(std::uint16_t twistIndex) const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91601"></a>

## dna::TwistSwingBehaviorReader::getTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 67 · prototype

```
ConstArrayView<float> dna::TwistSwingBehaviorReader::getTwistBlendWeights(std::uint16_t twistIndex) const
```

Явное объявление · строки 67–67

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91602"></a>

## dna::TwistSwingBehaviorReader::getSwingCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 71 · prototype

```
std::uint16_t dna::TwistSwingBehaviorReader::getSwingCount() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91603"></a>

## dna::TwistSwingBehaviorReader::getSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 79 · prototype

```
TwistAxis dna::TwistSwingBehaviorReader::getSwingSetupTwistAxis(std::uint16_t swingIndex) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91604"></a>

## dna::TwistSwingBehaviorReader::getSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 90 · prototype

```
ConstArrayView<std::uint16_t> dna::TwistSwingBehaviorReader::getSwingInputControlIndices(std::uint16_t swingIndex) const
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91605"></a>

## dna::TwistSwingBehaviorReader::getSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 99 · prototype

```
ConstArrayView<std::uint16_t> dna::TwistSwingBehaviorReader::getSwingOutputJointIndices(std::uint16_t swingIndex) const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91606"></a>

## dna::TwistSwingBehaviorReader::getSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorReader.h, строка 110 · prototype

```
ConstArrayView<float> dna::TwistSwingBehaviorReader::getSwingBlendWeights(std::uint16_t swingIndex) const
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91607"></a>

## dna::TwistSwingBehaviorWriter::~TwistSwingBehaviorWriter

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 22 · prototype

```
dna::TwistSwingBehaviorWriter::~TwistSwingBehaviorWriter()
```

[Разбор связанной реализации](symbols-0090.md#sym-89043)

<a id="sym-91608"></a>

## dna::TwistSwingBehaviorWriter::clearTwists

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 28 · prototype

```
void dna::TwistSwingBehaviorWriter::clearTwists()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91609"></a>

## dna::TwistSwingBehaviorWriter::deleteTwist

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 34 · prototype

```
void dna::TwistSwingBehaviorWriter::deleteTwist(std::uint16_t twistIndex)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91610"></a>

## dna::TwistSwingBehaviorWriter::setTwistSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 45 · prototype

```
void dna::TwistSwingBehaviorWriter::setTwistSetupTwistAxis(std::uint16_t twistIndex,TwistAxis twistAxis)
```

Явное объявление · строки 45–45

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91611"></a>

## dna::TwistSwingBehaviorWriter::setTwistInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 60 · prototype

```
void dna::TwistSwingBehaviorWriter::setTwistInputControlIndices(std::uint16_t twistIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91612"></a>

## dna::TwistSwingBehaviorWriter::setTwistOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 75 · prototype

```
void dna::TwistSwingBehaviorWriter::setTwistOutputJointIndices(std::uint16_t twistIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91613"></a>

## dna::TwistSwingBehaviorWriter::setTwistBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 92 · prototype

```
void dna::TwistSwingBehaviorWriter::setTwistBlendWeights(std::uint16_t twistIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91614"></a>

## dna::TwistSwingBehaviorWriter::clearSwings

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 96 · prototype

```
void dna::TwistSwingBehaviorWriter::clearSwings()
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91615"></a>

## dna::TwistSwingBehaviorWriter::deleteSwing

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 102 · prototype

```
void dna::TwistSwingBehaviorWriter::deleteSwing(std::uint16_t swingIndex)
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91616"></a>

## dna::TwistSwingBehaviorWriter::setSwingSetupTwistAxis

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 113 · prototype

```
void dna::TwistSwingBehaviorWriter::setSwingSetupTwistAxis(std::uint16_t swingIndex,TwistAxis twistAxis)
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91617"></a>

## dna::TwistSwingBehaviorWriter::setSwingInputControlIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 128 · prototype

```
void dna::TwistSwingBehaviorWriter::setSwingInputControlIndices(std::uint16_t swingIndex,const std::uint16_t * controlIndices,std::uint16_t controlIndexCount)
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91618"></a>

## dna::TwistSwingBehaviorWriter::setSwingOutputJointIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 143 · prototype

```
void dna::TwistSwingBehaviorWriter::setSwingOutputJointIndices(std::uint16_t swingIndex,const std::uint16_t * jointIndices,std::uint16_t jointIndexCount)
```

Явное объявление · строки 143–143

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91619"></a>

## dna::TwistSwingBehaviorWriter::setSwingBlendWeights

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/layers/TwistSwingBehaviorWriter.h, строка 160 · prototype

```
void dna::TwistSwingBehaviorWriter::setSwingBlendWeights(std::uint16_t swingIndex,const float * blendWeights,std::uint16_t blendWeightCount)
```

Явное объявление · строки 160–160

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91620"></a>

## dna::Vector3::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 12 · function

```
Vector3 & dna::Vector3::operator +=(const Vector3 & rhs)
```

Границы Ctags · строки 12–17

```
13 Обновляет x операцией += с rhs.x
14 Обновляет y операцией += с rhs.y
15 Обновляет z операцией += с rhs.z
16 Возвращает *this
```

<a id="sym-91621"></a>

## dna::Vector3::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 19 · function

```
Vector3 & dna::Vector3::operator -=(const Vector3 & rhs)
```

Границы Ctags · строки 19–24

```
20 Обновляет x операцией -= с rhs.x
21 Обновляет y операцией -= с rhs.y
22 Обновляет z операцией -= с rhs.z
23 Возвращает *this
```

<a id="sym-91622"></a>

## dna::Vector3::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 26 · function

```
Vector3 & dna::Vector3::operator *=(const Vector3 & rhs)
```

Границы Ctags · строки 26–31

```
27 Обновляет x операцией *= с rhs.x
28 Обновляет y операцией *= с rhs.y
29 Обновляет z операцией *= с rhs.z
30 Возвращает *this
```

<a id="sym-91623"></a>

## dna::Vector3::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 33 · function

```
Vector3 & dna::Vector3::operator /=(const Vector3 & rhs)
```

Границы Ctags · строки 33–38

```
34 Обновляет x операцией /= с rhs.x
35 Обновляет y операцией /= с rhs.y
36 Обновляет z операцией /= с rhs.z
37 Возвращает *this
```

<a id="sym-91624"></a>

## dna::Vector3::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 40 · function

```
Vector3 & dna::Vector3::operator +=(float rhs)
```

Границы Ctags · строки 40–45

```
41 Обновляет x операцией += с rhs
42 Обновляет y операцией += с rhs
43 Обновляет z операцией += с rhs
44 Возвращает *this
```

<a id="sym-91625"></a>

## dna::Vector3::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 47 · function

```
Vector3 & dna::Vector3::operator -=(float rhs)
```

Границы Ctags · строки 47–52

```
48 Обновляет x операцией -= с rhs
49 Обновляет y операцией -= с rhs
50 Обновляет z операцией -= с rhs
51 Возвращает *this
```

<a id="sym-91626"></a>

## dna::Vector3::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 54 · function

```
Vector3 & dna::Vector3::operator *=(float rhs)
```

Границы Ctags · строки 54–59

```
55 Обновляет x операцией *= с rhs
56 Обновляет y операцией *= с rhs
57 Обновляет z операцией *= с rhs
58 Возвращает *this
```

<a id="sym-91627"></a>

## dna::Vector3::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 61 · function

```
Vector3 & dna::Vector3::operator /=(float rhs)
```

Границы Ctags · строки 61–66

```
62 Обновляет x операцией /= с rhs
63 Обновляет y операцией /= с rhs
64 Обновляет z операцией /= с rhs
65 Возвращает *this
```

<a id="sym-91628"></a>

## dna::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 69 · function

```
Vector3 dna::operator +(Vector3 lhs,const Vector3 & rhs)
```

AST · строки 69–71

```
70 Возвращает (lhs += rhs)
```

<a id="sym-91629"></a>

## dna::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 73 · function

```
Vector3 dna::operator -(Vector3 lhs,const Vector3 & rhs)
```

AST · строки 73–75

```
74 Возвращает (lhs -= rhs)
```

<a id="sym-91630"></a>

## dna::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 77 · function

```
Vector3 dna::operator *(Vector3 lhs,const Vector3 & rhs)
```

AST · строки 77–79

```
78 Возвращает (lhs *= rhs)
```

<a id="sym-91631"></a>

## dna::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 81 · function

```
Vector3 dna::operator /(Vector3 lhs,const Vector3 & rhs)
```

AST · строки 81–83

```
82 Возвращает (lhs /= rhs)
```

<a id="sym-91632"></a>

## dna::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 85 · function

```
Vector3 dna::operator +(Vector3 lhs,float rhs)
```

AST · строки 85–87

```
86 Возвращает (lhs += rhs)
```

<a id="sym-91633"></a>

## dna::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 89 · function

```
Vector3 dna::operator -(Vector3 lhs,float rhs)
```

AST · строки 89–91

```
90 Возвращает (lhs -= rhs)
```

<a id="sym-91634"></a>

## dna::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 93 · function

```
Vector3 dna::operator *(Vector3 lhs,float rhs)
```

AST · строки 93–95

```
94 Возвращает (lhs *= rhs)
```

<a id="sym-91635"></a>

## dna::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 97 · function

```
Vector3 dna::operator /(Vector3 lhs,float rhs)
```

AST · строки 97–99

```
98 Возвращает (lhs /= rhs)
```

<a id="sym-91636"></a>

## dna::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 101 · function

```
bool dna::operator ==(const Vector3 & lhs,const Vector3 & rhs)
```

AST · строки 101–103

```
102 Возвращает (lhs.x == rhs.x && lhs.y == rhs.y && lhs.z == rhs.z)
```

<a id="sym-91637"></a>

## dna::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/types/Vector3.h, строка 105 · function

```
bool dna::operator !=(const Vector3 & lhs,const Vector3 & rhs)
```

AST · строки 105–107

```
106 Возвращает !(lhs == rhs)
```

<a id="sym-91638"></a>

## dna::VersionInfo::getMajorVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/version/VersionInfo.h, строка 11 · prototype

```
int dna::VersionInfo::getMajorVersion()
```

[Разбор связанной реализации](symbols-0090.md#sym-89676)

<a id="sym-91639"></a>

## dna::VersionInfo::getMinorVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/version/VersionInfo.h, строка 12 · prototype

```
int dna::VersionInfo::getMinorVersion()
```

[Разбор связанной реализации](symbols-0090.md#sym-89677)

<a id="sym-91640"></a>

## dna::VersionInfo::getPatchVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/version/VersionInfo.h, строка 13 · prototype

```
int dna::VersionInfo::getPatchVersion()
```

[Разбор связанной реализации](symbols-0090.md#sym-89678)

<a id="sym-91641"></a>

## dna::VersionInfo::getVersionString

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/dna/version/VersionInfo.h, строка 14 · prototype

```
StringView dna::VersionInfo::getVersionString()
```

[Разбор связанной реализации](symbols-0090.md#sym-89679)

<a id="sym-91642"></a>

## pma::MemoryResource::~MemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/MemoryResource.h, строка 19 · prototype

```
pma::MemoryResource::~MemoryResource()
```

[Разбор связанной реализации](symbols-0090.md#sym-89680)

<a id="sym-91643"></a>

## pma::MemoryResource::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/MemoryResource.h, строка 20 · prototype

```
void * pma::MemoryResource::allocate(std::size_t size,std::size_t alignment)
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91644"></a>

## pma::MemoryResource::deallocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/MemoryResource.h, строка 21 · prototype

```
void pma::MemoryResource::deallocate(void * ptr,std::size_t size,std::size_t alignment)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91645"></a>

## pma::impl::PolyAllocator::PolyAllocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 44 · function

```
pma::impl::PolyAllocator::PolyAllocator()
```

AST · строки 44–54

```
45 Ветка препроцессора — #ifdef __clang__
46   Операция — #pragma clang diagnostic push
47   Операция — #pragma clang diagnostic ignored "-Wexit-time-destructors"
49 Объявляет — static TDefaultMemoryResource dmr;
50 Ветка препроцессора — #ifdef __clang__
51   Операция — #pragma clang diagnostic pop
53 Записывает в pMemRes значение &dmr
```

<a id="sym-91646"></a>

## pma::impl::PolyAllocator::PolyAllocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 56 · function

```
pma::impl::PolyAllocator::PolyAllocator(MemoryResource * memRes)
```

AST · строки 56–61

```
56 Инициализирует — : PolyAllocator{}
58 Если (memRes != nullptr)
59   Записывает в pMemRes значение memRes
```

<a id="sym-91647"></a>

## pma::impl::PolyAllocator::PolyAllocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 63 · function

```
pma::impl::PolyAllocator::PolyAllocator(std::nullptr_t)
```

AST · строки 63–65

```
63 Инициализирует — : PolyAllocator{}
64 Пустое тело функции.
```

<a id="sym-91648"></a>

## pma::impl::PolyAllocator::PolyAllocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 68 · function

```
pma::impl::PolyAllocator::PolyAllocator(const PolyAllocator<U,UAlignment,UDefaultMemoryResource> & rhs)
```

AST · строки 68–70

```
68 Инициализирует — : pMemRes{rhs.pMemRes}
69 Пустое тело функции.
```

<a id="sym-91649"></a>

## pma::impl::PolyAllocator::allocateBytes

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 72 · function

```
void * pma::impl::PolyAllocator::allocateBytes(std::size_t size,std::size_t alignment=Alignment)
```

Возвращает результат pMemRes->allocate с аргументами size, alignment. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–74

```
73 Возвращает pMemRes->allocate(size, alignment)
```

<a id="sym-91650"></a>

## pma::impl::PolyAllocator::deallocateBytes

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 76 · function

```
void pma::impl::PolyAllocator::deallocateBytes(void * ptr,std::size_t size,std::size_t alignment=Alignment)
```

Передаёт управление pMemRes->deallocate с аргументами ptr, size, alignment. Сам вызов записан как отдельная инструкция.

AST · строки 76–78

```
77 Вызывает pMemRes->deallocate(ptr, size, alignment)
```

<a id="sym-91651"></a>

## pma::impl::PolyAllocator::allocateObject

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 81 · function

```
std::enable_if<!std::is_void<U>::value,U * >::type pma::impl::PolyAllocator::allocateObject(std::size_t count,std::size_t alignment=Alignment)
```

AST · строки 81–84

```
83 Возвращает static_cast<U*>(allocateBytes(count * sizeof(U), alignment))
```

<a id="sym-91652"></a>

## pma::impl::PolyAllocator::deallocateObject

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 87 · function

```
std::enable_if<!std::is_void<U>::value>::type pma::impl::PolyAllocator::deallocateObject(U * ptr,std::size_t count,std::size_t alignment=Alignment)
```

AST · строки 87–91

```
90 Вызывает deallocateBytes(static_cast<void*>(ptr), count * sizeof(U), alignment)
```

<a id="sym-91653"></a>

## pma::impl::PolyAllocator::newObject

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 94 · function

```
U * pma::impl::PolyAllocator::newObject(Args &&...args)
```

AST · строки 94–99

```
95 Объявляет — auto ptr = traits_type::allocate(*this, 1ul);
96 Вызывает assert(ptr != nullptr)
97 Вызывает traits_type::construct(*this, ptr, std::forward<Args>(args)...)
98 Возвращает ptr
```

<a id="sym-91654"></a>

## pma::impl::PolyAllocator::deleteObject

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 102 · function

```
void pma::impl::PolyAllocator::deleteObject(U * ptr)
```

AST · строки 102–105

```
103 Вызывает traits_type::destroy(*this, ptr)
104 Вызывает traits_type::deallocate(*this, ptr, 1ul)
```

<a id="sym-91655"></a>

## pma::impl::PolyAllocator::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 108 · function

```
value_type * pma::impl::PolyAllocator::allocate(std::size_t count)
```

Возвращает результат allocateObject с аргументами count. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 108–110

```
109 Возвращает allocateObject(count)
```

<a id="sym-91656"></a>

## pma::impl::PolyAllocator::deallocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 113 · function

```
void pma::impl::PolyAllocator::deallocate(value_type * ptr,std::size_t count)
```

Передаёт управление deallocateObject с аргументами ptr, count. Сам вызов записан как отдельная инструкция.

AST · строки 113–115

```
114 Вызывает deallocateObject(ptr, count)
```

<a id="sym-91657"></a>

## pma::impl::PolyAllocator::getAlignment

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 117 · function

```
std::size_t pma::impl::PolyAllocator::getAlignment()
```

AST · строки 117–119

```
118 Возвращает Alignment
```

<a id="sym-91658"></a>

## pma::impl::PolyAllocator::getMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 121 · function

```
MemoryResource * pma::impl::PolyAllocator::getMemoryResource() const
```

AST · строки 121–123

```
122 Возвращает pMemRes
```

<a id="sym-91659"></a>

## pma::PolyAllocator::PolyAllocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 145 · prototype

```
pma::PolyAllocator::PolyAllocator()
```

Явное объявление · строки 145–145

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-91660"></a>

## pma::PolyAllocator::PolyAllocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 147 · function

```
pma::PolyAllocator::PolyAllocator(MemoryResource * memRes)
```

AST · строки 147–149

```
147 Инициализирует — : Base{Impl{memRes}}
148 Пустое тело функции.
```

<a id="sym-91661"></a>

## pma::PolyAllocator::PolyAllocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 152 · function

```
pma::PolyAllocator::PolyAllocator(const PolyAllocator<U,UAlignment,UDefaultMemoryResource> & rhs)
```

AST · строки 152–154

```
152 Инициализирует — : Base{rhs}
153 Пустое тело функции.
```

<a id="sym-91662"></a>

## pma::PolyAllocator::PolyAllocator

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 157 · function

```
pma::PolyAllocator::PolyAllocator(const impl::PolyAllocator<U,UAlignment,UDefaultMemoryResource> & rhs)
```

AST · строки 157–159

```
157 Инициализирует — : Base{rhs}
158 Пустое тело функции.
```

<a id="sym-91663"></a>

## pma::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 168 · function

```
bool pma::operator ==(const PolyAllocator<T,TAlignment,TDefaultMemoryResource> & lhs,const PolyAllocator<U,UAlignment,UDefaultMemoryResource> & rhs)
```

AST · строки 168–171

```
170 Возвращает (TAlignment == UAlignment && lhs.getMemoryResource() == rhs.getMemoryResource())
```

<a id="sym-91664"></a>

## pma::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/PolyAllocator.h, строка 179 · function

```
bool pma::operator !=(const PolyAllocator<T,TAlignment,TDefaultMemoryResource> & lhs,const PolyAllocator<U,UAlignment,UDefaultMemoryResource> & rhs)
```

AST · строки 179–182

```
181 Возвращает !(lhs == rhs)
```

<a id="sym-91665"></a>

## pma::New::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 19 · function

```
B * pma::New::operator ()(Args &&...args)
```

AST · строки 19–21

```
20 Возвращает new T{std::forward<Args>(args)...}
```

<a id="sym-91666"></a>

## pma::Delete::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 26 · function

```
void pma::Delete::operator ()(B * ptr)
```

AST · строки 26–39

```
29 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
30   Операция — #pragma GCC diagnostic push
31   Операция — #pragma GCC diagnostic ignored "-Wsign-conversion"
33 Операция — using complete_type_checker = char[sizeof(T) ? 1 : -1];
34 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
35   Операция — #pragma GCC diagnostic pop
37 Вызывает static_cast<void>(sizeof(complete_type_checker))
38 Операция — delete ptr
```

<a id="sym-91667"></a>

## pma::New::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 44 · function

```
T * pma::New::operator ()(std::size_t size)
```

AST · строки 44–46

```
45 Возвращает new T[size]{}
```

<a id="sym-91668"></a>

## pma::Delete::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 51 · function

```
void pma::Delete::operator ()(T * ptr)
```

AST · строки 51–64

```
54 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
55   Операция — #pragma GCC diagnostic push
56   Операция — #pragma GCC diagnostic ignored "-Wsign-conversion"
58 Операция — using complete_type_checker = char[sizeof(T) ? 1 : -1];
59 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
60   Операция — #pragma GCC diagnostic pop
62 Вызывает static_cast<void>(sizeof(complete_type_checker))
63 Операция — delete[] ptr
```

<a id="sym-91669"></a>

## pma::FactoryCreate::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 70 · function

```
B * pma::FactoryCreate::operator ()(Args &&...args)
```

AST · строки 70–72

```
71 Возвращает T::create(std::forward<Args>(args)...)
```

<a id="sym-91670"></a>

## pma::FactoryDestroy::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 77 · function

```
void pma::FactoryDestroy::operator ()(B * ptr)
```

AST · строки 77–79

```
78 Вызывает T::destroy(static_cast<T*>(ptr))
```

<a id="sym-91671"></a>

## pma::ScopedPtr::ScopedPtr

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 135 · function

```
pma::ScopedPtr::ScopedPtr()
```

AST · строки 135–137

```
135 Инициализирует — : ptr{nullptr}
136 Пустое тело функции.
```

<a id="sym-91672"></a>

## pma::ScopedPtr::ScopedPtr

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 139 · function

```
pma::ScopedPtr::ScopedPtr(pointer ptr_)
```

AST · строки 139–141

```
139 Инициализирует — : ptr{ptr_}
140 Пустое тело функции.
```

<a id="sym-91673"></a>

## pma::ScopedPtr::ScopedPtr

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 143 · function

```
pma::ScopedPtr::ScopedPtr(pointer ptr_,destroyer_type && destroyer)
```

AST · строки 143–146

```
143 Инициализирует — : destroyer_type{std::move(destroyer)}, ptr{ptr_}
145 Пустое тело функции.
```

<a id="sym-91674"></a>

## pma::ScopedPtr::~ScopedPtr

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 148 · function

```
pma::ScopedPtr::~ScopedPtr()
```

AST · строки 148–153

```
149 Если (ptr)
150   Вызывает destroyer_type::operator()(ptr)
151   Записывает в ptr значение pointer{}
```

<a id="sym-91675"></a>

## pma::ScopedPtr::ScopedPtr

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 155 · function

```
pma::ScopedPtr::ScopedPtr(std::nullptr_t)
```

AST · строки 155–157

```
155 Инициализирует — : ptr{nullptr}
156 Пустое тело функции.
```

<a id="sym-91676"></a>

## pma::ScopedPtr::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 159 · function

```
ScopedPtr & pma::ScopedPtr::operator =(std::nullptr_t)
```

Границы Ctags · строки 159–162

```
160 Вызывает reset()
161 Возвращает *this
```

<a id="sym-91677"></a>

## pma::ScopedPtr::ScopedPtr

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 164 · prototype

```
pma::ScopedPtr::ScopedPtr(const ScopedPtr &)
```

Явное объявление · строки 164–164

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-91678"></a>

## pma::ScopedPtr::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 165 · prototype

```
ScopedPtr & pma::ScopedPtr::operator =(const ScopedPtr &)
```

Явное объявление · строки 165–165

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-91679"></a>

## pma::ScopedPtr::ScopedPtr

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 167 · function

```
pma::ScopedPtr::ScopedPtr(ScopedPtr && rhs)
```

AST · строки 167–170

```
167 Инициализирует — : ptr{nullptr}
169 Вызывает rhs.swap(*this)
```

<a id="sym-91680"></a>

## pma::ScopedPtr::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 172 · function

```
ScopedPtr & pma::ScopedPtr::operator =(ScopedPtr && rhs)
```

Границы Ctags · строки 172–175

```
173 Вызывает rhs.swap(*this)
174 Возвращает *this
```

<a id="sym-91681"></a>

## pma::ScopedPtr::ScopedPtr

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 178 · function

```
pma::ScopedPtr::ScopedPtr(ScopedPtr<U,UDestroyer> && rhs)
```

AST · строки 178–182

```
178 Инициализирует — : ptr{nullptr}
180 Объявляет — ScopedPtr<T, destroyer_type> tmp{rhs.release(), static_cast<UDestroyer&&>(rhs)};
181 Вызывает tmp.swap(*this)
```

<a id="sym-91682"></a>

## pma::ScopedPtr::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 185 · function

```
ScopedPtr & pma::ScopedPtr::operator =(ScopedPtr<U,UDestroyer> && rhs)
```

Границы Ctags · строки 185–189

```
186 Объявляет — ScopedPtr<T, destroyer_type> tmp{rhs.release(), static_cast<UDestroyer&&>(rhs)};
187 Вызывает tmp.swap(*this)
188 Возвращает *this
```

<a id="sym-91683"></a>

## pma::ScopedPtr::operator []

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 192 · function

```
std::enable_if<IA::value,element_type &>::type pma::ScopedPtr::operator [](std::size_t index) const
```

Возвращает результат индексирования ptr значением index. Проверка допустимости индекса внутри оператора [] зависит от типа ptr.

AST · строки 192–194

```
193 Возвращает ptr[index]
```

<a id="sym-91684"></a>

## pma::ScopedPtr::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 197 · function

```
std::enable_if<!IA::value,element_type &>::type pma::ScopedPtr::operator *() const
```

AST · строки 197–199

```
198 Возвращает *ptr
```

<a id="sym-91685"></a>

## pma::ScopedPtr::operator ->

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 201 · function

```
pointer pma::ScopedPtr::operator ->() const
```

AST · строки 201–203

```
202 Возвращает ptr
```

<a id="sym-91686"></a>

## pma::ScopedPtr::operator bool

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 205 · function

```
pma::ScopedPtr::operator bool() const
```

Результат определяет оператор != для левого операнда ptr и правого операнда nullptr.

Границы Ctags · строки 205–207

```
206 Возвращает ptr != nullptr
```

<a id="sym-91687"></a>

## pma::ScopedPtr::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 209 · function

```
pointer pma::ScopedPtr::get() const
```

AST · строки 209–211

```
210 Возвращает ptr
```

<a id="sym-91688"></a>

## pma::ScopedPtr::release

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 213 · function

```
pointer pma::ScopedPtr::release()
```

AST · строки 213–217

```
214 Объявляет — pointer result = nullptr;
215 Вызывает std::swap(result, ptr)
216 Возвращает result
```

<a id="sym-91689"></a>

## pma::ScopedPtr::reset

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 219 · function

```
void pma::ScopedPtr::reset(pointer rhs=pointer ())
```

AST · строки 219–225

```
220 Объявляет — pointer old = release();
221 Записывает в ptr значение rhs
222 Если (old)
223   Вызывает destroyer_type::operator()(old)
```

<a id="sym-91690"></a>

## pma::ScopedPtr::swap

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 227 · function

```
void pma::ScopedPtr::swap(ScopedPtr & rhs)
```

AST · строки 227–230

```
228 Вызывает std::swap(static_cast<destroyer_type&>(*this), static_cast<destroyer_type&>(rhs))
229 Вызывает std::swap(ptr, rhs.ptr)
```

<a id="sym-91691"></a>

## pma::makeScoped

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 256 · function

```
ScopedPtr<Base,TDestroyer> pma::makeScoped(Args &&...args)
```

AST · строки 256–261

```
257 Операция — static_assert(std::is_same<Base, T>::value || std::is_base_of<Base, T>::value || std::is_convertible<T, typename std::add_pointer<Base>::type>::value, "Incompatible types.");
260 Возвращает ScopedPtr<Base, TDestroyer>{TCreator{}(std::forward<Args>(args)...)}
```

<a id="sym-91692"></a>

## pma::makeScoped

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 264 · function

```
ScopedPtr<T,TDestroyerTemplate<T>> pma::makeScoped(Args &&...args)
```

AST · строки 264–268

```
265 Операция — using TCreator = TCreatorTemplate<T>;
266 Операция — using TDestroyer = TDestroyerTemplate<T>;
267 Возвращает makeScoped<T, TCreator, TDestroyer>(std::forward<Args>(args)...)
```

<a id="sym-91693"></a>

## pma::makeScoped

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/ScopedPtr.h, строка 271 · function

```
ScopedPtr<T,typename DefaultInstanceDestroyer<T>::type> pma::makeScoped(Args &&...args)
```

AST · строки 271–275

```
272 Операция — using TCreator = typename DefaultInstanceCreator<T>::type;
273 Операция — using TDestroyer = typename DefaultInstanceDestroyer<T>::type;
274 Возвращает makeScoped<T, TCreator, TDestroyer>(std::forward<Args>(args)...)
```

<a id="sym-91694"></a>

## pma::AlignedMemoryResource::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/AlignedMemoryResource.h, строка 18 · prototype

```
void * pma::AlignedMemoryResource::allocate(std::size_t size,std::size_t alignment)
```

[Разбор связанной реализации](symbols-0090.md#sym-89685)

<a id="sym-91695"></a>

## pma::AlignedMemoryResource::deallocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/AlignedMemoryResource.h, строка 19 · prototype

```
void pma::AlignedMemoryResource::deallocate(void * ptr,std::size_t size,std::size_t alignment)
```

[Разбор связанной реализации](symbols-0090.md#sym-89686)

<a id="sym-91696"></a>

## pma::ArenaMemoryResource::ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 37 · prototype

```
PMAAPI pma::ArenaMemoryResource::ArenaMemoryResource(std::size_t initialSize,std::size_t regionSize,float growthFactor,MemoryResource * upstream)
```

Комментарий исходника

```
@brief Constructor
@param initialSize
The size of the first allocated region from which allocation requests are served.
@param regionSize
When a memory region backing allocation requests has not enough free space to serve an
allocation, an additional region is allocated for both the current and all subsequent allocations.
This parameter denotes the size of these additionally allocated regions.
@param growthFactor
It describes by which factor should each subsequently allocated region be scaled,
relative to the previous region. A list of possible region allocation would look like:

regions = {initialSize, regionSize, regions[1] * growthFactor, regions[2] * growthFactor, ... , regions[n - 1] *
growthFactor}

@param upstream
The backing memory region will be allocated using the given upstream MemoryResource.
```

<a id="sym-91697"></a>

## pma::ArenaMemoryResource::ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 54 · prototype

```
PMAAPI pma::ArenaMemoryResource::ArenaMemoryResource(std::size_t regionSize,float growthFactor,MemoryResource * upstream)
```

Комментарий исходника

```
@brief Constructor
@param regionSize
When a memory region backing allocation requests has not enough free space to serve an
allocation, an additional region is allocated for both the current and all subsequent allocations.
This parameter denotes the size of the initial and all subsequently allocated regions.
@param growthFactor
It describes by which factor should each subsequently allocated region be scaled,
relative to the previous region. A list of possible region allocation would look like:

regions = {initialSize, regionSize, regions[1] * growthFactor, regions[2] * growthFactor, ... , regions[n - 1] *
growthFactor}

@param upstream
The backing memory region will be allocated using the given upstream MemoryResource.
```

<a id="sym-91698"></a>

## pma::ArenaMemoryResource::ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 66 · prototype

```
PMAAPI pma::ArenaMemoryResource::ArenaMemoryResource(std::size_t regionSize,MemoryResource * upstream)
```

Комментарий исходника

```
@brief Constructor
@param regionSize
When a memory region backing allocation requests has not enough free space to serve an
allocation, an additional region is allocated for both the current and all subsequent allocations.
This parameter denotes the size of the initial and all subsequently allocated regions.
@note
The growth factor in this case will be 1.0, i.e. no growth.
@param upstream
The backing memory region will be allocated using the given upstream MemoryResource.
```

<a id="sym-91699"></a>

## pma::ArenaMemoryResource::~ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 68 · prototype

```
PMAAPI pma::ArenaMemoryResource::~ArenaMemoryResource()
```

Реализация для этой записи пока не установлена.

<a id="sym-91700"></a>

## pma::ArenaMemoryResource::ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 70 · prototype

```
pma::ArenaMemoryResource::ArenaMemoryResource(const ArenaMemoryResource &)
```

Явное объявление · строки 70–70

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-91701"></a>

## pma::ArenaMemoryResource::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 71 · prototype

```
ArenaMemoryResource & pma::ArenaMemoryResource::operator =(const ArenaMemoryResource &)
```

Явное объявление · строки 71–71

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-91702"></a>

## pma::ArenaMemoryResource::ArenaMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 73 · prototype

```
PMAAPI pma::ArenaMemoryResource::ArenaMemoryResource(ArenaMemoryResource &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-91703"></a>

## pma::ArenaMemoryResource::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 74 · prototype

```
PMAAPI ArenaMemoryResource & pma::ArenaMemoryResource::operator =(ArenaMemoryResource &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-91704"></a>

## pma::ArenaMemoryResource::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 79 · prototype

```
PMAAPI void * pma::ArenaMemoryResource::allocate(std::size_t size,std::size_t alignment)
```

Комментарий исходника

```
@brief All allocations will be served from the currently active memory region.
```

<a id="sym-91705"></a>

## pma::ArenaMemoryResource::deallocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 83 · prototype

```
PMAAPI void pma::ArenaMemoryResource::deallocate(void * ptr,std::size_t size,std::size_t alignment)
```

Комментарий исходника

```
@brief This is a no-op, and the regions are only freed when the arena itself is destroyed.
```

<a id="sym-91706"></a>

## pma::ArenaMemoryResource::getUpstreamMemoryResource

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/ArenaMemoryResource.h, строка 87 · prototype

```
PMAAPI MemoryResource * pma::ArenaMemoryResource::getUpstreamMemoryResource() const
```

Комментарий исходника

```
@brief The upstream memory resource was passed through the constructor and is backing all arena allocations.
```

<a id="sym-91707"></a>

## pma::DefaultMemoryResource::allocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/DefaultMemoryResource.h, строка 18 · prototype

```
void * pma::DefaultMemoryResource::allocate(std::size_t size,std::size_t alignment)
```

[Разбор связанной реализации](symbols-0090.md#sym-89709)

<a id="sym-91708"></a>

## pma::DefaultMemoryResource::deallocate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/resources/DefaultMemoryResource.h, строка 19 · prototype

```
void pma::DefaultMemoryResource::deallocate(void * ptr,std::size_t size,std::size_t alignment)
```

[Разбор связанной реализации](symbols-0090.md#sym-89710)

<a id="sym-91709"></a>

## pma::impl::ManagedInstance::ManagedInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/utils/ManagedInstance.h, строка 30 · function

```
pma::impl::ManagedInstance::ManagedInstance(MemoryResource * memRes)
```

AST · строки 30–32

```
30 Инициализирует — : pMemRes{memRes}
31 Пустое тело функции.
```

<a id="sym-91710"></a>

## pma::impl::ManagedInstance::with

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/utils/ManagedInstance.h, строка 35 · function

```
ManagedInstance pma::impl::ManagedInstance::with(MemoryResource * memRes)
```

AST · строки 35–37

```
36 Возвращает ManagedInstance{memRes}
```

<a id="sym-91711"></a>

## pma::impl::ManagedInstance::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/utils/ManagedInstance.h, строка 40 · function

```
PointerType pma::impl::ManagedInstance::create(Args &&...args)
```

AST · строки 40–44

```
41 Объявляет — pma::PolyAllocator<TTarget> alloc{pMemRes};
42 Объявляет — auto deleter = [alloc](TBase* ptr) mutable { alloc.deleteObject(static_cast<TTarget*>(ptr)); };
43 Возвращает {alloc.newObject(std::forward<Args>(args)...), deleter}
```

<a id="sym-91712"></a>

## pma::impl::ManagedInstance::create::__anon9db3bb2d0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/pma/utils/ManagedInstance.h, строка 42 · function

```
pma::impl::ManagedInstance::create::__anon9db3bb2d0102(TBase* ptr)
```

Лямбда AST · строки 42–42

```
42 Захват лямбды — [alloc]
42 Вызывает alloc.deleteObject(static_cast<TTarget*>(ptr))
```

<a id="sym-91713"></a>

## rl4::RigInstance::~RigInstance

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 25 · prototype

```
rl4::RigInstance::~RigInstance()
```

[Разбор связанной реализации](symbols-0091.md#sym-90692)

<a id="sym-91714"></a>

## rl4::RigInstance::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 45 · prototype

```
RigInstance * rl4::RigInstance::create(RigLogic * rigLogic,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0091.md#sym-90690)

Комментарий исходника

```
@brief Factory method for the creation of rig instances.
@note
Rig instances are all tied to their parent RigLogic instance.
All rig instances created through a particular RigLogic instance are based on the same DNA.
@warning
It is not possible to evaluate a rig instance created through one RigLogic instance by another RigLogic instance.
@param rigLogic
The RigLogic instance upon which this RigInstance should be based.
@param memRes
A custom memory resource to be used for the allocation of the rig instance resources.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-91715"></a>

## rl4::RigInstance::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 50 · prototype

```
void rl4::RigInstance::destroy(RigInstance * instance)
```

[Разбор связанной реализации](symbols-0091.md#sym-90691)

Комментарий исходника

```
@brief Method for freeing rig instances.
@see create
```

<a id="sym-91716"></a>

## rl4::RigInstance::getGUIControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 52 · prototype

```
std::uint16_t rl4::RigInstance::getGUIControlCount() const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91717"></a>

## rl4::RigInstance::getGUIControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 53 · prototype

```
float rl4::RigInstance::getGUIControl(std::uint16_t index) const
```

Явное объявление · строки 53–53

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91718"></a>

## rl4::RigInstance::setGUIControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 54 · prototype

```
void rl4::RigInstance::setGUIControl(std::uint16_t index,float value)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91719"></a>

## rl4::RigInstance::getGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 55 · prototype

```
ArrayView<float> rl4::RigInstance::getGUIControlValues()
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91720"></a>

## rl4::RigInstance::getGUIControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 56 · prototype

```
ConstArrayView<float> rl4::RigInstance::getGUIControlValues() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91721"></a>

## rl4::RigInstance::getRawControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 58 · prototype

```
std::uint16_t rl4::RigInstance::getRawControlCount() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91722"></a>

## rl4::RigInstance::getRawControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 59 · prototype

```
float rl4::RigInstance::getRawControl(std::uint16_t index) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91723"></a>

## rl4::RigInstance::setRawControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 60 · prototype

```
void rl4::RigInstance::setRawControl(std::uint16_t index,float value)
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91724"></a>

## rl4::RigInstance::getRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 61 · prototype

```
ArrayView<float> rl4::RigInstance::getRawControlValues()
```

Явное объявление · строки 61–61

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91725"></a>

## rl4::RigInstance::getRawControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 62 · prototype

```
ConstArrayView<float> rl4::RigInstance::getRawControlValues() const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91726"></a>

## rl4::RigInstance::getPSDControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 64 · prototype

```
std::uint16_t rl4::RigInstance::getPSDControlCount() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91727"></a>

## rl4::RigInstance::getPSDControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 65 · prototype

```
float rl4::RigInstance::getPSDControl(std::uint16_t index) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91728"></a>

## rl4::RigInstance::getPSDControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 66 · prototype

```
ConstArrayView<float> rl4::RigInstance::getPSDControlValues() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91729"></a>

## rl4::RigInstance::getMLControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 68 · prototype

```
std::uint16_t rl4::RigInstance::getMLControlCount() const
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91730"></a>

## rl4::RigInstance::getMLControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 69 · prototype

```
float rl4::RigInstance::getMLControl(std::uint16_t index) const
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91731"></a>

## rl4::RigInstance::getMLControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 70 · prototype

```
ConstArrayView<float> rl4::RigInstance::getMLControlValues() const
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91732"></a>

## rl4::RigInstance::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 72 · prototype

```
std::uint16_t rl4::RigInstance::getMLTypeCount() const
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91733"></a>

## rl4::RigInstance::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 73 · prototype

```
std::uint16_t rl4::RigInstance::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91734"></a>

## rl4::RigInstance::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 74 · prototype

```
std::uint16_t rl4::RigInstance::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91735"></a>

## rl4::RigInstance::getMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 75 · prototype

```
ConstArrayView<float> rl4::RigInstance::getMLMaskValues() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91736"></a>

## rl4::RigInstance::getMLMaskValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 76 · prototype

```
ArrayView<float> rl4::RigInstance::getMLMaskValues()
```

Явное объявление · строки 76–76

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91737"></a>

## rl4::RigInstance::getRBFControlCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 78 · prototype

```
std::uint16_t rl4::RigInstance::getRBFControlCount() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91738"></a>

## rl4::RigInstance::getRBFControl

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 79 · prototype

```
float rl4::RigInstance::getRBFControl(std::uint16_t index) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91739"></a>

## rl4::RigInstance::getRBFControlValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 80 · prototype

```
ConstArrayView<float> rl4::RigInstance::getRBFControlValues() const
```

Явное объявление · строки 80–80

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91740"></a>

## rl4::RigInstance::getJointOutputs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 88 · prototype

```
ConstArrayView<float> rl4::RigInstance::getJointOutputs() const
```

Явное объявление · строки 88–88

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91741"></a>

## rl4::RigInstance::getBlendShapeOutputs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 93 · prototype

```
ConstArrayView<float> rl4::RigInstance::getBlendShapeOutputs() const
```

Явное объявление · строки 93–93

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91742"></a>

## rl4::RigInstance::getAnimatedMapOutputs

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 98 · prototype

```
ConstArrayView<float> rl4::RigInstance::getAnimatedMapOutputs() const
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91743"></a>

## rl4::RigInstance::getLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 102 · prototype

```
std::uint16_t rl4::RigInstance::getLOD() const
```

Явное объявление · строки 102–102

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91744"></a>

## rl4::RigInstance::setLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigInstance.h, строка 108 · prototype

```
void rl4::RigInstance::setLOD(std::uint16_t level)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91745"></a>

## rl4::RigLogic::~RigLogic

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 29 · prototype

```
rl4::RigLogic::~RigLogic()
```

[Разбор связанной реализации](symbols-0091.md#sym-90770)

<a id="sym-91746"></a>

## rl4::RigLogic::create

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 47 · prototype

```
RigLogic * rl4::RigLogic::create(const dna::Reader * reader,const Configuration & config={},MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0091.md#sym-90771)

Комментарий исходника

```
@brief Factory method for the creation of RigLogic.
@param reader
Source from which to copy and optimize DNA data, which is used for rig evaluation
@param config
Determines which algorithm implementation is used for rig evaluation and which submodules to load (affects memory
allocations)
@param memRes
A custom memory resource to be used for allocations.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see destroy
```

<a id="sym-91747"></a>

## rl4::RigLogic::destroy

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 54 · prototype

```
void rl4::RigLogic::destroy(RigLogic * instance)
```

[Разбор связанной реализации](symbols-0091.md#sym-90772)

Комментарий исходника

```
@brief Method for freeing RigLogic.
@param instance
Instance of RigLogic to be freed.
@see create
```

<a id="sym-91748"></a>

## rl4::RigLogic::restore

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 72 · prototype

```
RigLogic * rl4::RigLogic::restore(BoundedIOStream * source,MemoryResource * memRes=nullptr)
```

[Разбор связанной реализации](symbols-0091.md#sym-90773)

Комментарий исходника

```
@brief Factory method for restoring an instance of RigLogic from a memory dump.
@note
This form of creation allows faster instantiation of RigLogic, as it doesn't need to
go through the storage optimization phase, it just loads an earlier dumped state of
a RigLogic instance back into memory.
@param source
Source stream from which to restore the state, obtained by calling dump.
@param memRes
A custom memory resource to be used for allocations.
@note
If a custom memory resource is not given, a default allocation mechanism will be used.
@warning
User is responsible for releasing the returned pointer by calling destroy.
@see dump
@see destroy
```

<a id="sym-91749"></a>

## rl4::RigLogic::dump

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 79 · prototype

```
void rl4::RigLogic::dump(BoundedIOStream * destination) const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91750"></a>

## rl4::RigLogic::getConfiguration

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 83 · prototype

```
const Configuration & rl4::RigLogic::getConfiguration() const
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91751"></a>

## rl4::RigLogic::getLODCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 89 · prototype

```
std::uint16_t rl4::RigLogic::getLODCount() const
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91752"></a>

## rl4::RigLogic::getRBFSolverIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 95 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogic::getRBFSolverIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 95–95

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91753"></a>

## rl4::RigLogic::getMLOperationIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 101 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogic::getMLOperationIndicesForLOD(std::uint16_t lod,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Явное объявление · строки 101–101

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91754"></a>

## rl4::RigLogic::getBlendShapeChannelIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 109 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogic::getBlendShapeChannelIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91755"></a>

## rl4::RigLogic::getAnimatedMapIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 115 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogic::getAnimatedMapIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91756"></a>

## rl4::RigLogic::getJointIndicesForLOD

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 121 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogic::getJointIndicesForLOD(std::uint16_t lod) const
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91757"></a>

## rl4::RigLogic::getNeutralJointValues

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 128 · prototype

```
ConstArrayView<float> rl4::RigLogic::getNeutralJointValues() const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91758"></a>

## rl4::RigLogic::getJointVariableAttributeIndices

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 132 · prototype

```
ConstArrayView<std::uint16_t> rl4::RigLogic::getJointVariableAttributeIndices(std::uint16_t lod) const
```

Явное объявление · строки 132–132

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91759"></a>

## rl4::RigLogic::getJointGroupCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 137 · prototype

```
std::uint16_t rl4::RigLogic::getJointGroupCount() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91760"></a>

## rl4::RigLogic::getRBFSolverCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 142 · prototype

```
std::uint16_t rl4::RigLogic::getRBFSolverCount() const
```

Явное объявление · строки 142–142

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91761"></a>

## rl4::RigLogic::getTwistCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 146 · prototype

```
std::uint16_t rl4::RigLogic::getTwistCount() const
```

Явное объявление · строки 146–146

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91762"></a>

## rl4::RigLogic::getSwingCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 150 · prototype

```
std::uint16_t rl4::RigLogic::getSwingCount() const
```

Явное объявление · строки 150–150

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91763"></a>

## rl4::RigLogic::getMeshCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 154 · prototype

```
std::uint16_t rl4::RigLogic::getMeshCount() const
```

Явное объявление · строки 154–154

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91764"></a>

## rl4::RigLogic::getMeshRegionCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 158 · prototype

```
std::uint16_t rl4::RigLogic::getMeshRegionCount(std::uint16_t meshIndex) const
```

Явное объявление · строки 158–158

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91765"></a>

## rl4::RigLogic::getMLTypeCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 163 · prototype

```
std::uint16_t rl4::RigLogic::getMLTypeCount() const
```

Явное объявление · строки 163–163

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91766"></a>

## rl4::RigLogic::getMLOperationSetCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 167 · prototype

```
std::uint16_t rl4::RigLogic::getMLOperationSetCount(std::uint16_t mlTypeIndex) const
```

Явное объявление · строки 167–167

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91767"></a>

## rl4::RigLogic::getMLOperationCount

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 172 · prototype

```
std::uint16_t rl4::RigLogic::getMLOperationCount(std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex) const
```

Явное объявление · строки 172–172

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91768"></a>

## rl4::RigLogic::mapGUIToRawControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 178 · prototype

```
void rl4::RigLogic::mapGUIToRawControls(RigInstance * instance) const
```

Явное объявление · строки 178–178

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91769"></a>

## rl4::RigLogic::mapRawToGUIControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 184 · prototype

```
void rl4::RigLogic::mapRawToGUIControls(RigInstance * instance) const
```

Явное объявление · строки 184–184

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91770"></a>

## rl4::RigLogic::calculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 193 · prototype

```
void rl4::RigLogic::calculateMLControls(RigInstance * instance) const
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91771"></a>

## rl4::RigLogic::calculateMLControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 202 · prototype

```
void rl4::RigLogic::calculateMLControls(RigInstance * instance,std::uint16_t mlTypeIndex,std::uint16_t mlOperationSetIndex,std::uint16_t mlOperationIndex) const
```

Явное объявление · строки 202–202

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91772"></a>

## rl4::RigLogic::calculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 214 · prototype

```
void rl4::RigLogic::calculateRBFControls(RigInstance * instance) const
```

Явное объявление · строки 214–214

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91773"></a>

## rl4::RigLogic::calculateRBFControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 227 · prototype

```
void rl4::RigLogic::calculateRBFControls(RigInstance * instance,std::uint16_t solverIndex) const
```

Явное объявление · строки 227–227

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91774"></a>

## rl4::RigLogic::calculatePSDControls

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 239 · prototype

```
void rl4::RigLogic::calculatePSDControls(RigInstance * instance) const
```

Явное объявление · строки 239–239

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91775"></a>

## rl4::RigLogic::calculateJoints

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 248 · prototype

```
void rl4::RigLogic::calculateJoints(RigInstance * instance) const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91776"></a>

## rl4::RigLogic::calculateJoints

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 264 · prototype

```
void rl4::RigLogic::calculateJoints(RigInstance * instance,std::uint16_t jointGroupIndex) const
```

Явное объявление · строки 264–264

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91777"></a>

## rl4::RigLogic::calculateBlendShapes

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 273 · prototype

```
void rl4::RigLogic::calculateBlendShapes(RigInstance * instance) const
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91778"></a>

## rl4::RigLogic::calculateAnimatedMaps

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 282 · prototype

```
void rl4::RigLogic::calculateAnimatedMaps(RigInstance * instance) const
```

Явное объявление · строки 282–282

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91779"></a>

## rl4::RigLogic::calculate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 294 · prototype

```
void rl4::RigLogic::calculate(RigInstance * instance) const
```

Явное объявление · строки 294–294

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91780"></a>

## rl4::RigLogic::collectCalculationStats

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/riglogic/RigLogic.h, строка 302 · prototype

```
void rl4::RigLogic::collectCalculationStats(const RigInstance * instance,Stats * stats) const
```

Явное объявление · строки 302–302

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-91781"></a>

## rl4::VersionInfo::getMajorVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/version/VersionInfo.h, строка 11 · prototype

```
int rl4::VersionInfo::getMajorVersion()
```

[Разбор связанной реализации](symbols-0091.md#sym-90920)

<a id="sym-91782"></a>

## rl4::VersionInfo::getMinorVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/version/VersionInfo.h, строка 12 · prototype

```
int rl4::VersionInfo::getMinorVersion()
```

[Разбор связанной реализации](symbols-0091.md#sym-90921)

<a id="sym-91783"></a>

## rl4::VersionInfo::getPatchVersion

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/version/VersionInfo.h, строка 13 · prototype

```
int rl4::VersionInfo::getPatchVersion()
```

[Разбор связанной реализации](symbols-0091.md#sym-90922)

<a id="sym-91784"></a>

## rl4::VersionInfo::getVersionString

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/riglogic/version/VersionInfo.h, строка 14 · prototype

```
StringView rl4::VersionInfo::getVersionString()
```

[Разбор связанной реализации](symbols-0091.md#sym-90923)

<a id="sym-91785"></a>

## sc::impl::ISeq::size

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 25 · function

```
std::size_t sc::impl::ISeq::size()
```

AST · строки 25–27

```
26 Возвращает sizeof...(Is)
```

<a id="sym-91786"></a>

## sc::StatusProvider::StatusProvider

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 45 · prototype

```
sc::StatusProvider::StatusProvider(std::initializer_list<StatusCode> statuses)
```

[Разбор связанной реализации](symbols-0091.md#sym-90924)

<a id="sym-91787"></a>

## sc::StatusProvider::reset

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 47 · prototype

```
void sc::StatusProvider::reset()
```

[Разбор связанной реализации](symbols-0091.md#sym-90925)

<a id="sym-91788"></a>

## sc::StatusProvider::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 48 · prototype

```
StatusCode sc::StatusProvider::get()
```

[Разбор связанной реализации](symbols-0091.md#sym-90926)

<a id="sym-91789"></a>

## sc::StatusProvider::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 49 · prototype

```
bool sc::StatusProvider::isOk()
```

[Разбор связанной реализации](symbols-0091.md#sym-90927)

<a id="sym-91790"></a>

## sc::StatusProvider::set

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 50 · prototype

```
void sc::StatusProvider::set(StatusCode status)
```

[Разбор связанной реализации](symbols-0091.md#sym-90928)

<a id="sym-91791"></a>

## sc::StatusProvider::set

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 53 · function

```
void sc::StatusProvider::set(StatusCode status,impl::ISeq<Is...>,Args &&...args)
```

AST · строки 53–75

```
54 Объявляет — constexpr std::size_t bufferSize = 512ul;
55 Объявляет — char buffer[bufferSize] = {};
56 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
57   Операция — #pragma GCC diagnostic push
58   Операция — #pragma GCC diagnostic ignored "-Wformat-security"
62 Записывает в status.message значение execHook(status, 0ul, status.message)
64 Объявляет — const auto neededSize = snprintf(nullptr, 0ul, status.message, execHook(status, Is, args)...) + 1;
65 Объявляет — const auto size = std::min(bufferSize, static_cast<std::size_t>(neededSize));
69 Вызывает snprintf(buffer, size, status.message, execHook(status, Is, args)...)
70 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
71   Операция — #pragma GCC diagnostic pop
73 Записывает в status.message значение buffer
74 Вызывает execSet(status)
```

<a id="sym-91792"></a>

## sc::StatusProvider::set

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 78 · function

```
void sc::StatusProvider::set(StatusCode status,Args &&...args)
```

AST · строки 78–82

```
80 Операция — using ArgIndices = impl::MakeISeq<sizeof...(Args), static_cast<std::size_t>(1)>;
81 Вызывает set(status, ArgIndices{}, args...)
```

<a id="sym-91793"></a>

## sc::StatusProvider::execSet

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 85 · prototype

```
void sc::StatusProvider::execSet(StatusCode status)
```

[Разбор связанной реализации](symbols-0091.md#sym-90929)

<a id="sym-91794"></a>

## sc::StatusProvider::execHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 86 · prototype

```
const char * sc::StatusProvider::execHook(StatusCode status,std::size_t index,const char * data)
```

[Разбор связанной реализации](symbols-0091.md#sym-90930)

<a id="sym-91795"></a>

## sc::StatusProvider::execHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Provider.h, строка 89 · function

```
T && sc::StatusProvider::execHook(StatusCode,std::size_t,T && data)
```

Границы Ctags · строки 89–91

```
90 Возвращает data
```

<a id="sym-91796"></a>

## sc::Status::isOk

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Status.h, строка 31 · prototype

```
bool sc::Status::isOk()
```

[Разбор связанной реализации](symbols-0091.md#sym-90937)

<a id="sym-91797"></a>

## sc::Status::get

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Status.h, строка 32 · prototype

```
StatusCode sc::Status::get()
```

[Разбор связанной реализации](symbols-0091.md#sym-90936)

<a id="sym-91798"></a>

## sc::Status::getHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Status.h, строка 33 · prototype

```
HookFunction sc::Status::getHook()
```

[Разбор связанной реализации](symbols-0091.md#sym-90938)

<a id="sym-91799"></a>

## sc::Status::setHook

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/Status.h, строка 34 · prototype

```
void sc::Status::setHook(HookFunction hook)
```

[Разбор связанной реализации](symbols-0091.md#sym-90939)

<a id="sym-91800"></a>

## sc::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/StatusCode.h, строка 16 · function

```
bool sc::operator ==(const StatusCode & lhs,const StatusCode & rhs)
```

AST · строки 16–18

```
17 Возвращает (lhs.code == rhs.code)
```

<a id="sym-91801"></a>

## sc::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/status/StatusCode.h, строка 20 · function

```
bool sc::operator !=(const StatusCode & lhs,const StatusCode & rhs)
```

AST · строки 20–22

```
21 Возвращает !(lhs == rhs)
```

<a id="sym-91802"></a>

## tdm::pi

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 23 · function

```
double tdm::pi()
```

AST · строки 23–25

```
24 Возвращает 3.14159265358979323846
```

<a id="sym-91803"></a>

## tdm::degrees

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 28 · function

```
std::enable_if<std::is_floating_point<T>::value,T>::type tdm::degrees(T radians)
```

AST · строки 28–31

```
29 Объявляет — static constexpr const auto c = static_cast<T>(180.0 / pi());
30 Возвращает c * radians
```

<a id="sym-91804"></a>

## tdm::radians

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 34 · function

```
std::enable_if<std::is_floating_point<T>::value,T>::type tdm::radians(T degrees)
```

AST · строки 34–37

```
35 Объявляет — static constexpr const auto c = static_cast<T>(pi() / 180.0);
36 Возвращает c * degrees
```

<a id="sym-91805"></a>

## tdm::ang::ang

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 45 · function

```
tdm::ang::ang()
```

AST · строки 45–47

```
45 Инициализирует — : value{}
46 Пустое тело функции.
```

<a id="sym-91806"></a>

## tdm::ang::ang

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 49 · function

```
tdm::ang::ang(value_type val)
```

AST · строки 49–51

```
49 Инициализирует — : value{val}
50 Пустое тело функции.
```

<a id="sym-91807"></a>

## tdm::ang::ang

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 53 · function

```
tdm::ang::ang(const ang<value_type,TUnit> & other)
```

AST · строки 53–55

```
53 Инициализирует — : value{other.value}
54 Пустое тело функции.
```

<a id="sym-91808"></a>

## tdm::ang::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 57 · function

```
ang<value_type,TUnit> & tdm::ang::operator =(const ang<value_type,TUnit> & other)
```

Границы Ctags · строки 57–60

```
58 Записывает в value значение other.value
59 Возвращает *this
```

<a id="sym-91809"></a>

## tdm::ang::ang

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 65 · function

```
tdm::ang::ang(const ang<U,impl::radians> & other)
```

AST · строки 65–67

```
65 Инициализирует — : value{static_cast<value_type>(180.0 / tdm::pi()) * static_cast<value_type>(other.value)}
66 Пустое тело функции.
```

<a id="sym-91810"></a>

## tdm::ang::ang

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 72 · function

```
tdm::ang::ang(const ang<U,impl::degrees> & other)
```

AST · строки 72–74

```
72 Инициализирует — : value{static_cast<value_type>(tdm::pi() / 180.0) * static_cast<value_type>(other.value)}
73 Пустое тело функции.
```

<a id="sym-91811"></a>

## tdm::ang::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 76 · function

```
ang & tdm::ang::operator +=(const ang & rhs)
```

Границы Ctags · строки 76–79

```
77 Обновляет value операцией += с rhs.value
78 Возвращает *this
```

<a id="sym-91812"></a>

## tdm::ang::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 81 · function

```
ang & tdm::ang::operator -=(const ang & rhs)
```

Границы Ctags · строки 81–84

```
82 Обновляет value операцией -= с rhs.value
83 Возвращает *this
```

<a id="sym-91813"></a>

## tdm::ang::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 86 · function

```
ang & tdm::ang::operator *=(value_type val)
```

Границы Ctags · строки 86–89

```
87 Обновляет value операцией *= с val
88 Возвращает *this
```

<a id="sym-91814"></a>

## tdm::ang::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 91 · function

```
ang & tdm::ang::operator /=(value_type val)
```

Границы Ctags · строки 91–94

```
92 Обновляет value операцией /= с val
93 Возвращает *this
```

<a id="sym-91815"></a>

## tdm::ang::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 96 · function

```
ang tdm::ang::operator -() const
```

AST · строки 96–98

```
97 Возвращает ang{-value}
```

<a id="sym-91816"></a>

## tdm::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 106 · function

```
bool tdm::operator ==(const ang<T,TUnit> & lhs,const ang<T,TUnit> & rhs)
```

Результат определяет оператор == для левого операнда lhs.value и правого операнда rhs.value.

AST · строки 106–108

```
107 Возвращает lhs.value == rhs.value
```

<a id="sym-91817"></a>

## tdm::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 111 · function

```
bool tdm::operator !=(const ang<T,TUnit> & lhs,const ang<T,TUnit> & rhs)
```

AST · строки 111–113

```
112 Возвращает !(lhs == rhs)
```

<a id="sym-91818"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 116 · function

```
ang<T,TUnit> tdm::operator +(const ang<T,TUnit> & lhs,const ang<T,TUnit> & rhs)
```

AST · строки 116–118

```
117 Возвращает ang<T, TUnit>(lhs) += rhs
```

<a id="sym-91819"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 121 · function

```
ang<T,TUnit> tdm::operator -(const ang<T,TUnit> & lhs,const ang<T,TUnit> & rhs)
```

AST · строки 121–123

```
122 Возвращает ang<T, TUnit>(lhs) -= rhs
```

<a id="sym-91820"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 126 · function

```
ang<T,TUnit> tdm::operator *(const ang<T,TUnit> & lhs,T rhs)
```

AST · строки 126–128

```
127 Возвращает ang<T, TUnit>(lhs) *= rhs
```

<a id="sym-91821"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 131 · function

```
ang<T,TUnit> tdm::operator *(T lhs,const ang<T,TUnit> & rhs)
```

AST · строки 131–133

```
132 Возвращает ang<T, TUnit>(rhs) *= lhs
```

<a id="sym-91822"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 136 · function

```
ang<T,TUnit> tdm::operator /(const ang<T,TUnit> & lhs,T rhs)
```

AST · строки 136–138

```
137 Возвращает ang<T, TUnit>(lhs) /= rhs
```

<a id="sym-91823"></a>

## tdm::ang_literals::operator ""_fdeg

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 142 · function

```
fdeg tdm::ang_literals::operator ""_fdeg(long double angle)
```

AST · строки 142–144

```
143 Возвращает fdeg{static_cast<float>(angle)}
```

<a id="sym-91824"></a>

## tdm::ang_literals::operator ""_frad

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Ang.h, строка 146 · function

```
frad tdm::ang_literals::operator ""_frad(long double angle)
```

AST · строки 146–148

```
147 Возвращает frad{static_cast<float>(angle)}
```

<a id="sym-91825"></a>

## tdm::cross

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 23 · function

```
vec3<T> tdm::cross(const vec3<T> & lhs,const vec3<T> & rhs)
```

AST · строки 23–25

```
24 Возвращает vec3<T>{lhs[1] * rhs[2] - lhs[2] * rhs[1], lhs[2] * rhs[0] - lhs[0] * rhs[2], lhs[0] * rhs[1] - lhs[1] * rhs[0]}
```

<a id="sym-91826"></a>

## tdm::dot

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 28 · function

```
T tdm::dot(const vec<L,T> & lhs,const vec<L,T> & rhs)
```

AST · строки 28–30

```
29 Возвращает (lhs * rhs).sum()
```

<a id="sym-91827"></a>

## tdm::dot

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 33 · function

```
T tdm::dot(const quat<T> & q1,const quat<T> & q2)
```

AST · строки 33–35

```
34 Возвращает q1.x * q2.x + q1.y * q2.y + q1.z * q2.z + q1.w * q2.w
```

<a id="sym-91828"></a>

## tdm::negate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 38 · function

```
vec<L,T> tdm::negate(vec<L,T> v)
```

Возвращает результат v.negate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 38–40

```
39 Возвращает v.negate()
```

<a id="sym-91829"></a>

## tdm::negate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 43 · function

```
mat<R,C,T> tdm::negate(mat<R,C,T> m)
```

Возвращает результат m.negate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 43–45

```
44 Возвращает m.negate()
```

<a id="sym-91830"></a>

## tdm::negate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 48 · function

```
quat<T> tdm::negate(quat<T> q)
```

Возвращает результат q.negate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–50

```
49 Возвращает q.negate()
```

<a id="sym-91831"></a>

## tdm::length

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 53 · function

```
std::enable_if<std::is_floating_point<T>::value,T>::type tdm::length(const vec<L,T> & v)
```

Возвращает результат v.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–55

```
54 Возвращает v.length()
```

<a id="sym-91832"></a>

## tdm::length

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 58 · function

```
std::enable_if<std::is_floating_point<T>::value,T>::type tdm::length(const quat<T> & q)
```

Возвращает результат q.length без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–60

```
59 Возвращает q.length()
```

<a id="sym-91833"></a>

## tdm::normalize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 63 · function

```
std::enable_if<std::is_floating_point<T>::value,vec<L,T>>::type tdm::normalize(vec<L,T> v)
```

Возвращает результат v.normalize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–65

```
64 Возвращает v.normalize()
```

<a id="sym-91834"></a>

## tdm::normalize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 68 · function

```
std::enable_if<std::is_floating_point<T>::value,quat<T>>::type tdm::normalize(quat<T> q)
```

Возвращает результат q.normalize без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–70

```
69 Возвращает q.normalize()
```

<a id="sym-91835"></a>

## tdm::conjugate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 73 · function

```
quat<T> tdm::conjugate(const quat<T> & q)
```

AST · строки 73–75

```
74 Возвращает quat<T>{-q.x, -q.y, -q.z, q.w}
```

<a id="sym-91836"></a>

## tdm::inverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 78 · function

```
quat<T> tdm::inverse(const quat<T> & q)
```

AST · строки 78–80

```
79 Возвращает conjugate(q) * (static_cast<T>(1.0) / q.length2())
```

<a id="sym-91837"></a>

## tdm::lerp

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 83 · function

```
quat<T> tdm::lerp(const quat<T> & q1,const quat<T> & q2,T t)
```

AST · строки 83–85

```
84 Возвращает q1 * (static_cast<T>(1.0) - t) + q2 * t
```

<a id="sym-91838"></a>

## tdm::slerp

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 88 · function

```
quat<T> tdm::slerp(const quat<T> & q1,const quat<T> & q2,T t)
```

AST · строки 88–109

```
89 Объявляет — T costheta = dot(q1, q2);
90 Объявляет — quat<T> tmp = q2;
91 Если (costheta < static_cast<T>(0.0))
92   Вызывает tmp.negate()
93   Записывает в costheta значение -costheta
96 Объявляет — T t1;
97 Объявляет — T t2;
98 Если (costheta > (static_cast<T>(1.0) - std::numeric_limits<T>::epsilon()))
99   Записывает в t1 значение static_cast<T>(1.0) - t
100   Записывает в t2 значение t
101 Иначе
102   Объявляет — const T theta = std::acos(costheta);
103   Объявляет — const T sintheta = std::sin(theta);
104   Объявляет — const T rsintheta = static_cast<T>(1.0) / sintheta;
105   Записывает в t1 значение std::sin((static_cast<T>(1.0) - t) * theta) * rsintheta
106   Записывает в t2 значение std::sin(t * theta) * rsintheta
108 Возвращает q1 * t1 + tmp * t2
```

<a id="sym-91839"></a>

## tdm::transpose

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 112 · function

```
mat<C,R,T> tdm::transpose(const mat<R,C,T> & m)
```

AST · строки 112–117

```
113 Операция — using row_type = typename mat<C, R, T>::row_type;
114 Объявляет — mat<C, R, T> ret;
115 Вызывает ret.apply([&m](row_type& row, dim_t i) { row = m.column(i); })
116 Возвращает ret
```

<a id="sym-91840"></a>

## tdm::transpose::__anon41fb4b380102

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 115 · function

```
tdm::transpose::__anon41fb4b380102(row_type& row, dim_t i)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [&m]
115 Записывает в row значение m.column(i)
```

<a id="sym-91841"></a>

## tdm::impl::minor

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 125 · function

```
void tdm::impl::minor(const mat<N,N,T> & input,dim_t dimensions,dim_t i,dim_t j,mat<N,N,T> & output)
```

AST · строки 125–138

```
126 Цикл — for (dim_t outRow{}, inRow{}; inRow < dimensions; ++inRow)
127   Цикл — for (dim_t outCol{}, inCol{}; inCol < dimensions; ++inCol)
128     Если ((inRow != i) && (inCol != j))
129       Записывает в output(outRow, outCol) значение input(inRow, inCol)
130       Операция — ++outCol
131       Если (outCol == (dimensions - static_cast<dim_t>(1)))
132         Записывает в outCol значение {}
133         Операция — ++outRow
```

<a id="sym-91842"></a>

## tdm::impl::determinant

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 141 · function

```
T tdm::impl::determinant(const mat<N,N,T> & m,dim_t dimensions)
```

AST · строки 141–157

```
142 Если (dimensions == static_cast<dim_t>(1))
143   Возвращает m(0, 0)
146 Объявляет — T result{};
147 Объявляет — mat<N, N, T> temp;
148 Объявляет — auto sign = static_cast<T>(1);
149 Объявляет — const dim_t i{};
150 Цикл — for (dim_t j{}; j < dimensions; ++j)
151   Вызывает minor(m, dimensions, i, j, temp)
152   Обновляет result операцией += с (sign * m(i, j) * determinant(temp, dimensions - 1))
153   Записывает в sign значение -sign
156 Возвращает result
```

<a id="sym-91843"></a>

## tdm::impl::adjoint

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 160 · function

```
mat<N,N,T> tdm::impl::adjoint(const mat<N,N,T> & m)
```

AST · строки 160–175

```
161 Если (m.rows() == static_cast<dim_t>(1))
162   Возвращает mat<N, N, T>{static_cast<T>(1)}
165 Объявляет — mat<N, N, T> result;
166 Объявляет — mat<N, N, T> temp;
167 Цикл — for (dim_t row{}; row < m.rows(); ++row)
168   Цикл — for (dim_t col{}; col < m.columns(); ++col)
169     Вызывает minor(m, N, row, col, temp)
170     Объявляет — const T sign = static_cast<T>((row + col) % 2u == 0u ? 1 : -1);
171     Записывает в result(col, row) значение (sign * determinant(temp, N - 1))
174 Возвращает result
```

<a id="sym-91844"></a>

## tdm::determinant

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 182 · function

```
T tdm::determinant(const mat<N,N,T> & m)
```

Возвращает результат impl::determinant с аргументами m, N. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 182–184

```
183 Возвращает impl::determinant(m, N)
```

<a id="sym-91845"></a>

## tdm::inverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 187 · function

```
mat<N,N,T> tdm::inverse(const mat<N,N,T> & m)
```

AST · строки 187–201

```
188 Объявляет — T det = determinant(m);
189 Если (det == T{})
190   Возвращает {}
193 Объявляет — mat<N, N, T> adj = impl::adjoint(m);
194 Объявляет — mat<N, N, T> inv;
195 Цикл — for (dim_t row{}; row < m.rows(); ++row)
196   Цикл — for (dim_t col{}; col < m.columns(); ++col)
197     Записывает в inv(row, col) значение adj(row, col) / det
200 Возвращает inv
```

<a id="sym-91846"></a>

## tdm::trace

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 204 · function

```
T tdm::trace(const mat<N,N,T> & m)
```

AST · строки 204–210

```
205 Объявляет — T trace{0};
206 Цикл — for (dim_t row{}; row < m.rows(); ++row)
207   Обновляет trace операцией += с m(row, row)
209 Возвращает trace
```

<a id="sym-91847"></a>

## tdm::lu::decompose

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 218 · function

```
bool tdm::lu::decompose(mat<N,N,T> & a,vec<N,dim_t> & permute)
```

AST · строки 218–282

```
219 Объявляет — constexpr T absmin = static_cast<T>(1.0e-20);
221 Объявляет — vec<N, T> scale;
223 Цикл — for (dim_t i = {}; i < N; ++i)
224   Объявляет — T rowMax = {};
225   Цикл — for (dim_t j = {}; j < N; ++j)
226     Записывает в rowMax значение std::max(rowMax, std::abs(a(i, j)))
229   Если (rowMax == static_cast<T>(0.0))
230     Возвращает false
232   Записывает в scale[i] значение static_cast<T>(1.0) / rowMax
235 Цикл — for (dim_t j = {}; j < N; ++j)
236   Цикл — for (dim_t i = {}; i < j; ++i)
237     Объявляет — T sum = a(i, j);
238     Цикл — for (dim_t k = {}; k < i; ++k)
239       Обновляет sum операцией -= с a(i, k) * a(k, j)
241     Записывает в a(i, j) значение sum
244   Объявляет — dim_t iMax = {};
245   Объявляет — T colMax = {};
246   Цикл — for (dim_t i = j; i < N; ++i)
247     Объявляет — T sum = a(i, j);
248     Цикл — for (dim_t k = {}; k < j; ++k)
249       Обновляет sum операцией -= с a(i, k) * a(k, j)
251     Записывает в a(i, j) значение sum
253     Объявляет — const T temp = scale[i] * std::abs(sum);
254     Если (temp >= colMax)
255       Записывает в colMax значение temp
256       Записывает в iMax значение i
260   Если (j != iMax)
261     Цикл — for (dim_t k = {}; k < N; ++k)
262       Вызывает std::swap(a(iMax, k), a(j, k))
264     Записывает в scale[iMax] значение scale[j]
267   Записывает в permute[j] значение iMax
269   Если (a[j][j] == static_cast<T>(0.0))
270     Записывает в a[j][j] значение absmin
273   Если (j != (N - 1))
274     Объявляет — const T temp = static_cast<T>(1.0) / a(j, j);
275     Цикл — for (dim_t i = j + 1; i < N; ++i)
276       Обновляет a(i, j) операцией *= с temp
281 Возвращает true
```

<a id="sym-91848"></a>

## tdm::lu::substitute

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 285 · function

```
void tdm::lu::substitute(const mat<N,N,T> & a,const vec<N,dim_t> & permute,vec<N,T> & b)
```

AST · строки 285–309

```
286 Объявляет — dim_t ii = {};
287 Цикл — for (dim_t i = {}; i < N; ++i)
288   Объявляет — const dim_t ip = permute[i];
289   Объявляет — T sum = b[ip];
290   Записывает в b[ip] значение b[i]
291   Если (ii)
292     Цикл — for (dim_t j = (ii - 1); j < i; ++j)
293       Обновляет sum операцией -= с a(i, j) * b[j]
295   Иначе
295     Если (sum != static_cast<T>(0.0))
296       Записывает в ii значение i + 1
298   Записывает в b[i] значение sum
301 Цикл — for (dim_t ipo = N; ipo > 0; --ipo)
302   Объявляет — const dim_t i = ipo - 1;
303   Объявляет — T sum = b[i];
304   Цикл — for (dim_t j = i + 1; j < N; ++j)
305     Обновляет sum операцией -= с a(i, j) * b[j]
307   Записывает в b[i] значение sum / a(i, i)
```

<a id="sym-91849"></a>

## tdm::lu::inverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Computations.h, строка 312 · function

```
mat<N,N,T> tdm::lu::inverse(mat<N,N,T> m)
```

AST · строки 312–328

```
313 Объявляет — vec<N, dim_t> permute;
314 Если (!decompose(m, permute))
315   Возвращает {}
318 Объявляет — mat<N, N, T> inv;
319 Цикл — for (dim_t j = {}; j < N; ++j)
320   Объявляет — vec<N, T> col;
321   Записывает в col[j] значение static_cast<T>(1.0)
322   Вызывает substitute(m, permute, col)
323   Цикл — for (dim_t i = {}; i < N; ++i)
324     Записывает в inv[i][j] значение col[i]
327 Возвращает inv
```

<a id="sym-91850"></a>

## tdm::impl::axis_vector

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/CoordSys.h, строка 12 · function

```
vec3<T> tdm::impl::axis_vector(axis_dir axis)
```

AST · строки 12–28

```
13 Выбор ветви — switch (axis)
14   Ветка axis_dir::right
15     Возвращает {static_cast<T>(1.0), static_cast<T>(0.0), static_cast<T>(0.0)}
16   Ветка axis_dir::left
17     Возвращает {static_cast<T>(-1.0), static_cast<T>(0.0), static_cast<T>(0.0)}
18   Ветка axis_dir::up
19     Возвращает {static_cast<T>(0.0), static_cast<T>(1.0), static_cast<T>(0.0)}
20   Ветка axis_dir::down
21     Возвращает {static_cast<T>(0.0), static_cast<T>(-1.0), static_cast<T>(0.0)}
22   Ветка axis_dir::front
23     Возвращает {static_cast<T>(0.0), static_cast<T>(0.0), static_cast<T>(1.0)}
24   Ветка axis_dir::back
25     Возвращает {static_cast<T>(0.0), static_cast<T>(0.0), static_cast<T>(-1.0)}
27 Возвращает {static_cast<T>(0.0), static_cast<T>(0.0), static_cast<T>(0.0)}
```

<a id="sym-91851"></a>

## tdm::coord_sys::basis

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/CoordSys.h, строка 38 · function

```
mat3<T> tdm::coord_sys::basis() const
```

AST · строки 38–45

```
41 Объявляет — const vec3<T> vx = impl::axis_vector<T>(x);
42 Объявляет — const vec3<T> vy = impl::axis_vector<T>(y);
43 Объявляет — const vec3<T> vz = impl::axis_vector<T>(z);
44 Возвращает mat3<T>{vx, vy, vz}
```

<a id="sym-91852"></a>

## tdm::coord_sys::handedness

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/CoordSys.h, строка 48 · function

```
chirality tdm::coord_sys::handedness() const
```

AST · строки 48–58

```
56 Объявляет — const T det = determinant(basis<T>());
57 Возвращает (det < static_cast<T>(0)) ? chirality::right : chirality::left
```

<a id="sym-91853"></a>

## tdm::coord_sys::valid

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/CoordSys.h, строка 61 · function

```
bool tdm::coord_sys::valid() const
```

AST · строки 61–64

```
62 Объявляет — const T det = determinant(basis<T>());
63 Возвращает std::fabs(std::fabs(det) - static_cast<T>(1)) < static_cast<T>(1e-6)
```

<a id="sym-91854"></a>

## tdm::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/CoordSys.h, строка 67 · function

```
bool tdm::operator ==(const coord_sys & lhs,const coord_sys & rhs)
```

AST · строки 67–69

```
68 Возвращает lhs.x == rhs.x && lhs.y == rhs.y && lhs.z == rhs.z
```

<a id="sym-91855"></a>

## tdm::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/CoordSys.h, строка 71 · function

```
bool tdm::operator !=(const coord_sys & lhs,const coord_sys & rhs)
```

AST · строки 71–73

```
72 Возвращает !(lhs == rhs)
```

<a id="sym-91856"></a>

## tdm::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/CoordSys.h, строка 75 · function

```
bool tdm::operator ==(const rot_sign & lhs,const rot_sign & rhs)
```

AST · строки 75–77

```
76 Возвращает lhs.x == rhs.x && lhs.y == rhs.y && lhs.z == rhs.z
```

<a id="sym-91857"></a>

## tdm::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/CoordSys.h, строка 79 · function

```
bool tdm::operator !=(const rot_sign & lhs,const rot_sign & rhs)
```

AST · строки 79–81

```
80 Возвращает !(lhs == rhs)
```

<a id="sym-91858"></a>

## tdm::transpose

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 30 · prototype

```
mat<C,R,T> tdm::transpose(const mat<R,C,T> & m)
```

[Разбор связанной реализации](symbols-0092.md#sym-91839)

<a id="sym-91859"></a>

## tdm::inverse

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 33 · prototype

```
mat<N,N,T> tdm::inverse(const mat<N,N,T> & m)
```

[Разбор связанной реализации](symbols-0092.md#sym-91845)

<a id="sym-91860"></a>

## tdm::mat::rows

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 41 · function

```
dim_t tdm::mat::rows()
```

Возвращает результат column_type::dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 41–43

```
42 Возвращает column_type::dimensions()
```

<a id="sym-91861"></a>

## tdm::mat::columns

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 45 · function

```
dim_t tdm::mat::columns()
```

Возвращает результат row_type::dimensions без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 45–47

```
46 Возвращает row_type::dimensions()
```

<a id="sym-91862"></a>

## tdm::mat::mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 53 · function

```
tdm::mat::mat()
```

AST · строки 53–55

```
53 Инициализирует — : values{}
54 Пустое тело функции.
```

<a id="sym-91863"></a>

## tdm::mat::~mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 57 · prototype

```
tdm::mat::~mat()
```

Явное объявление · строки 57–57

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-91864"></a>

## tdm::mat::mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 59 · prototype

```
tdm::mat::mat(const mat &)
```

Явное объявление · строки 59–59

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-91865"></a>

## tdm::mat::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 60 · prototype

```
mat & tdm::mat::operator =(const mat &)
```

Явное объявление · строки 60–60

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-91866"></a>

## tdm::mat::mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 62 · prototype

```
tdm::mat::mat(mat &&)
```

Явное объявление · строки 62–62

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-91867"></a>

## tdm::mat::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 63 · prototype

```
mat & tdm::mat::operator =(mat &&)
```

Явное объявление · строки 63–63

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-91868"></a>

## tdm::mat::mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 66 · function

```
tdm::mat::mat(U scalar)
```

AST · строки 66–68

```
67 Вызывает apply([scalar](row_type& row, dim_t /*unused*/) { row = row_type{scalar}; })
```

<a id="sym-91869"></a>

## tdm::mat::mat::__anond17afbd40102

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 67 · function

```
tdm::mat::mat::__anond17afbd40102(row_type& row, dim_t )
```

Лямбда AST · строки 67–67

```
67 Захват лямбды — [scalar]
67 Записывает в row значение row_type{scalar}
```

<a id="sym-91870"></a>

## tdm::mat::mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 72 · function

```
tdm::mat::mat(Us...scalars)
```

AST · строки 72–77

```
73 Объявляет — T tmp[sizeof...(Us)] = {static_cast<T>(scalars)...};
74 Вызывает apply([&tmp](row_type& row, dim_t ri) { row.apply([&tmp, ri](value_type& value, dim_t ci) { value = tmp[ri * columns() + ci]; }); })
```

<a id="sym-91871"></a>

## tdm::mat::mat::__anond17afbd40202

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 74 · function

```
tdm::mat::mat::__anond17afbd40202(row_type& row, dim_t ri)
```

Лямбда AST · строки 74–76

```
74 Захват лямбды — [&tmp]
75 Вызывает row.apply([&tmp, ri](value_type& value, dim_t ci) { value = tmp[ri * columns() + ci]; })
```

<a id="sym-91872"></a>

## tdm::mat::mat::__anond17afbd40202::__anond17afbd40302

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 75 · function

```
tdm::mat::mat::__anond17afbd40202::__anond17afbd40302(value_type& value, dim_t ci)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [&tmp, ri]
75 Записывает в value значение tmp[ri * columns() + ci]
```

<a id="sym-91873"></a>

## tdm::mat::mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 80 · function

```
tdm::mat::mat(const mat<R,C,U> & rhs)
```

AST · строки 80–82

```
81 Вызывает apply([&rhs](row_type& row, dim_t ri) { row = rhs[ri]; })
```

<a id="sym-91874"></a>

## tdm::mat::mat::__anond17afbd40402

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 81 · function

```
tdm::mat::mat::__anond17afbd40402(row_type& row, dim_t ri)
```

Лямбда AST · строки 81–81

```
81 Захват лямбды — [&rhs]
81 Записывает в row значение rhs[ri]
```

<a id="sym-91875"></a>

## tdm::mat::operator =

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 85 · function

```
mat & tdm::mat::operator =(const mat<R,C,U> & rhs)
```

Границы Ctags · строки 85–87

```
86 Возвращает operator=(mat<R, C, T>{rhs})
```

<a id="sym-91876"></a>

## tdm::mat::mat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 90 · function

```
tdm::mat::mat(const vec<C,Us> &...vs)
```

AST · строки 90–92

```
90 Инициализирует — : values{row_type{vs}...}
91 Пустое тело функции.
```

<a id="sym-91877"></a>

## tdm::mat::from_rows

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 95 · function

```
mat tdm::mat::from_rows(const vec<C,Us> &...vs)
```

AST · строки 95–97

```
96 Возвращает mat{vs...}
```

<a id="sym-91878"></a>

## tdm::mat::from_columns

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 100 · function

```
mat tdm::mat::from_columns(const vec<R,Us> &...vs)
```

AST · строки 100–103

```
101 Объявляет — mat<sizeof...(vs), R, T> tmp{vs...};
102 Возвращает tdm::transpose(tmp)
```

<a id="sym-91879"></a>

## tdm::mat::diagonal

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 106 · function

```
std::enable_if<H==W,mat>::type tdm::mat::diagonal(U scalar)
```

AST · строки 106–110

```
107 Объявляет — mat ret;
108 Вызывает ret.apply([scalar](row_type& row, dim_t ri) { row[ri] = scalar; })
109 Возвращает ret
```

<a id="sym-91880"></a>

## tdm::mat::diagonal::__anond17afbd40502

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 108 · function

```
tdm::mat::diagonal::__anond17afbd40502(row_type& row, dim_t ri)
```

Лямбда AST · строки 108–108

```
108 Захват лямбды — [scalar]
108 Записывает в row[ri] значение scalar
```

<a id="sym-91881"></a>

## tdm::mat::diagonal

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 113 · function

```
std::enable_if<H==W,mat>::type tdm::mat::diagonal(const vec<W,U> & scalars)
```

AST · строки 113–117

```
114 Объявляет — mat ret;
115 Вызывает ret.apply([&scalars](row_type& row, dim_t ri) { row[ri] = scalars[ri]; })
116 Возвращает ret
```

<a id="sym-91882"></a>

## tdm::mat::diagonal::__anond17afbd40602

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 115 · function

```
tdm::mat::diagonal::__anond17afbd40602(row_type& row, dim_t ri)
```

Лямбда AST · строки 115–115

```
115 Захват лямбды — [&scalars]
115 Записывает в row[ri] значение scalars[ri]
```

<a id="sym-91883"></a>

## tdm::mat::diagonal

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 120 · function

```
std::enable_if<(H==W)&& (sizeof...(Us)==H),mat>::type tdm::mat::diagonal(Us...scalars)
```

Возвращает результат diagonal с аргументами vec<R, T>{scalars...}. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 120–122

```
121 Возвращает diagonal(vec<R, T>{scalars...})
```

<a id="sym-91884"></a>

## tdm::mat::identity

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 125 · function

```
std::enable_if<H==W,mat>::type tdm::mat::identity()
```

AST · строки 125–127

```
126 Возвращает diagonal(static_cast<T>(1))
```

<a id="sym-91885"></a>

## tdm::mat::operator []

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 129 · function

```
row_type & tdm::mat::operator [](dim_t index)
```

Границы Ctags · строки 129–134

```
131 Вызывает assert(index < rows())
133 Возвращает values[index]
```

<a id="sym-91886"></a>

## tdm::mat::operator []

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 136 · function

```
const row_type & tdm::mat::operator [](dim_t index) const
```

Границы Ctags · строки 136–141

```
138 Вызывает assert(index < rows())
140 Возвращает values[index]
```

<a id="sym-91887"></a>

## tdm::mat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 143 · function

```
T & tdm::mat::operator ()(dim_t rowIndex,dim_t colIndex)
```

Границы Ctags · строки 143–145

```
144 Возвращает operator[](rowIndex)[colIndex]
```

<a id="sym-91888"></a>

## tdm::mat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 147 · function

```
const T & tdm::mat::operator ()(dim_t rowIndex,dim_t colIndex) const
```

Границы Ctags · строки 147–149

```
148 Возвращает operator[](rowIndex)[colIndex]
```

<a id="sym-91889"></a>

## tdm::mat::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 152 · function

```
mat & tdm::mat::apply(F func)
```

Границы Ctags · строки 152–157

```
153 Цикл — for (dim_t ri{}; ri != rows(); ++ri)
154   Вызывает func(values[ri], ri)
156 Возвращает *this
```

<a id="sym-91890"></a>

## tdm::mat::apply

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 160 · function

```
const mat & tdm::mat::apply(F func) const
```

Границы Ctags · строки 160–165

```
161 Цикл — for (dim_t ri{}; ri != rows(); ++ri)
162   Вызывает func(values[ri], ri)
164 Возвращает *this
```

<a id="sym-91891"></a>

## tdm::mat::operator ++

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 167 · function

```
mat & tdm::mat::operator ++()
```

Границы Ctags · строки 167–169

```
168 Возвращает apply([](row_type& row, dim_t /*unused*/) { ++row; })
```

<a id="sym-91892"></a>

## tdm::mat::operator ++::__anond17afbd40702

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 168 · function

```
tdm::mat::operator ++::__anond17afbd40702(row_type& row, dim_t )
```

Лямбда AST · строки 168–168

```
168 Захват лямбды — []
168 Операция — ++row
```

<a id="sym-91893"></a>

## tdm::mat::operator --

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 171 · function

```
mat & tdm::mat::operator --()
```

Границы Ctags · строки 171–173

```
172 Возвращает apply([](row_type& row, dim_t /*unused*/) { --row; })
```

<a id="sym-91894"></a>

## tdm::mat::operator --::__anond17afbd40802

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 172 · function

```
tdm::mat::operator --::__anond17afbd40802(row_type& row, dim_t )
```

Лямбда AST · строки 172–172

```
172 Захват лямбды — []
172 Операция — --row
```

<a id="sym-91895"></a>

## tdm::mat::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 176 · function

```
mat & tdm::mat::operator +=(U rhs)
```

Границы Ctags · строки 176–178

```
177 Возвращает apply([rhs](row_type& row, dim_t /*unused*/) { row += rhs; })
```

<a id="sym-91896"></a>

## tdm::mat::operator +=::__anond17afbd40902

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 177 · function

```
tdm::mat::operator +=::__anond17afbd40902(row_type& row, dim_t )
```

Лямбда AST · строки 177–177

```
177 Захват лямбды — [rhs]
177 Обновляет row операцией += с rhs
```

<a id="sym-91897"></a>

## tdm::mat::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 181 · function

```
mat & tdm::mat::operator +=(const mat<R,C,U> & rhs)
```

Границы Ctags · строки 181–183

```
182 Возвращает apply([&rhs](row_type& row, dim_t ri) { row += rhs[ri]; })
```

<a id="sym-91898"></a>

## tdm::mat::operator +=::__anond17afbd40a02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 182 · function

```
tdm::mat::operator +=::__anond17afbd40a02(row_type& row, dim_t ri)
```

Лямбда AST · строки 182–182

```
182 Захват лямбды — [&rhs]
182 Обновляет row операцией += с rhs[ri]
```

<a id="sym-91899"></a>

## tdm::mat::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 185 · function

```
mat & tdm::mat::operator +=(const mat & rhs)
```

Границы Ctags с фрагментами · строки 185–187

```
186 Возвращает operator+= <T>(rhs)
```

<a id="sym-91900"></a>

## tdm::mat::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 190 · function

```
mat & tdm::mat::operator -=(U rhs)
```

Границы Ctags · строки 190–192

```
191 Возвращает apply([rhs](row_type& row, dim_t /*unused*/) { row -= rhs; })
```

<a id="sym-91901"></a>

## tdm::mat::operator -=::__anond17afbd40b02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 191 · function

```
tdm::mat::operator -=::__anond17afbd40b02(row_type& row, dim_t )
```

Лямбда AST · строки 191–191

```
191 Захват лямбды — [rhs]
191 Обновляет row операцией -= с rhs
```

<a id="sym-91902"></a>

## tdm::mat::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 195 · function

```
mat & tdm::mat::operator -=(const mat<R,C,U> & rhs)
```

Границы Ctags · строки 195–197

```
196 Возвращает apply([&rhs](row_type& row, dim_t ri) { row -= rhs[ri]; })
```

<a id="sym-91903"></a>

## tdm::mat::operator -=::__anond17afbd40c02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 196 · function

```
tdm::mat::operator -=::__anond17afbd40c02(row_type& row, dim_t ri)
```

Лямбда AST · строки 196–196

```
196 Захват лямбды — [&rhs]
196 Обновляет row операцией -= с rhs[ri]
```

<a id="sym-91904"></a>

## tdm::mat::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 199 · function

```
mat & tdm::mat::operator -=(const mat & rhs)
```

Границы Ctags с фрагментами · строки 199–201

```
200 Возвращает operator-= <T>(rhs)
```

<a id="sym-91905"></a>

## tdm::mat::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 204 · function

```
mat & tdm::mat::operator *=(U rhs)
```

Границы Ctags · строки 204–206

```
205 Возвращает apply([rhs](row_type& row, dim_t /*unused*/) { row *= rhs; })
```

<a id="sym-91906"></a>

## tdm::mat::operator *=::__anond17afbd40d02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 205 · function

```
tdm::mat::operator *=::__anond17afbd40d02(row_type& row, dim_t )
```

Лямбда AST · строки 205–205

```
205 Захват лямбды — [rhs]
205 Обновляет row операцией *= с rhs
```

<a id="sym-91907"></a>

## tdm::mat::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 209 · function

```
mat & tdm::mat::operator *=(const mat<R,C,U> & rhs)
```

Границы Ctags · строки 209–211

```
210 Возвращает (*this = *this * rhs)
```

<a id="sym-91908"></a>

## tdm::mat::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 213 · function

```
mat & tdm::mat::operator *=(const mat & rhs)
```

Границы Ctags с фрагментами · строки 213–215

```
214 Возвращает operator*= <T>(rhs)
```

<a id="sym-91909"></a>

## tdm::mat::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 218 · function

```
mat & tdm::mat::operator /=(U rhs)
```

Границы Ctags · строки 218–220

```
219 Возвращает apply([rhs](row_type& row, dim_t /*unused*/) { row /= rhs; })
```

<a id="sym-91910"></a>

## tdm::mat::operator /=::__anond17afbd40e02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 219 · function

```
tdm::mat::operator /=::__anond17afbd40e02(row_type& row, dim_t )
```

Лямбда AST · строки 219–219

```
219 Захват лямбды — [rhs]
219 Обновляет row операцией /= с rhs
```

<a id="sym-91911"></a>

## tdm::mat::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 223 · function

```
mat & tdm::mat::operator /=(const mat<R,C,U> & rhs)
```

Границы Ctags · строки 223–225

```
224 Возвращает operator*=(inverse(rhs))
```

<a id="sym-91912"></a>

## tdm::mat::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 227 · function

```
mat & tdm::mat::operator /=(const mat & rhs)
```

Границы Ctags с фрагментами · строки 227–229

```
228 Возвращает operator/= <T>(rhs)
```

<a id="sym-91913"></a>

## tdm::mat::transpose

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 232 · function

```
std::enable_if<H==W,mat &>::type tdm::mat::transpose()
```

AST · строки 232–234

```
233 Возвращает (*this = tdm::transpose(*this))
```

<a id="sym-91914"></a>

## tdm::mat::negate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 236 · function

```
mat & tdm::mat::negate()
```

Границы Ctags · строки 236–239

```
237 Вызывает apply([](row_type& row, dim_t /*unused*/) { row.negate(); })
238 Возвращает *this
```

<a id="sym-91915"></a>

## tdm::mat::negate::__anond17afbd40f02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 237 · function

```
tdm::mat::negate::__anond17afbd40f02(row_type& row, dim_t )
```

Лямбда AST · строки 237–237

```
237 Захват лямбды — []
237 Вызывает row.negate()
```

<a id="sym-91916"></a>

## tdm::mat::row

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 241 · function

```
row_type tdm::mat::row(dim_t index) const
```

AST · строки 241–243

```
242 Возвращает operator[](index)
```

<a id="sym-91917"></a>

## tdm::mat::column

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 245 · function

```
column_type tdm::mat::column(dim_t index) const
```

AST · строки 245–249

```
246 Объявляет — column_type col;
247 Вызывает apply([&col, index](const row_type& row, dim_t ri) { col[ri] = row[index]; })
248 Возвращает col
```

<a id="sym-91918"></a>

## tdm::mat::column::__anond17afbd41002

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 247 · function

```
tdm::mat::column::__anond17afbd41002(const row_type& row, dim_t ri)
```

Лямбда AST · строки 247–247

```
247 Захват лямбды — [&col, index]
247 Записывает в col[ri] значение row[index]
```

<a id="sym-91919"></a>

## tdm::mat::submat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 252 · function

```
std::enable_if<(H>1&& W>1&& H<=R && W<=C),mat<H,W,T>>::type tdm::mat::submat(dim_t y,dim_t x) const
```

AST · строки 252–267

```
253 Вызывает assert(H + y <= rows())
254 Вызывает assert(W + x <= columns())
255 Объявляет — mat<H, W, T> ret;
256 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
257   Операция — #pragma GCC diagnostic push
258   Операция — #pragma GCC diagnostic ignored "-Wattributes"
260 Вызывает ret.apply([this, y, x](typename mat<H, W, T>::row_type& row, dim_t ri) { row.apply([this, y, x, ri](value_type& value, dim_t ci) { value = values[y + ri][x + ci]; }); })
263 Ветка препроцессора — #if !defined(__clang__) && defined(__GNUC__)
264   Операция — #pragma GCC diagnostic pop
266 Возвращает ret
```

<a id="sym-91920"></a>

## tdm::mat::submat::__anond17afbd41102

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 260 · function

```
tdm::mat::submat::__anond17afbd41102(typename mat<H, W, T>::row_type& row, dim_t ri)
```

Лямбда AST · строки 260–262

```
260 Захват лямбды — [this, y, x]
261 Вызывает row.apply([this, y, x, ri](value_type& value, dim_t ci) { value = values[y + ri][x + ci]; })
```

<a id="sym-91921"></a>

## tdm::mat::submat::__anond17afbd41102::__anond17afbd41202

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 261 · function

```
tdm::mat::submat::__anond17afbd41102::__anond17afbd41202(value_type& value, dim_t ci)
```

Лямбда AST · строки 261–261

```
261 Захват лямбды — [this, y, x, ri]
261 Записывает в value значение values[y + ri][x + ci]
```

<a id="sym-91922"></a>

## tdm::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 271 · function

```
bool tdm::operator ==(const mat<R,C,T> & lhs,const mat<R,C,T> & rhs)
```

AST · строки 271–276

```
272 Операция — using row_type = typename mat<R, C, T>::row_type;
273 Объявляет — bool retval = true;
274 Вызывает lhs.apply([&rhs, &retval](const row_type& row, dim_t ri) { retval = retval && (row == rhs[ri]); })
275 Возвращает retval
```

<a id="sym-91923"></a>

## tdm::operator ==::__anond17afbd41302

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 274 · function

```
tdm::operator ==::__anond17afbd41302(const row_type& row, dim_t ri)
```

Лямбда AST · строки 274–274

```
274 Захват лямбды — [&rhs, &retval]
274 Записывает в retval значение retval && (row == rhs[ri])
```

<a id="sym-91924"></a>

## tdm::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 279 · function

```
bool tdm::operator !=(const mat<R,C,T> & lhs,const mat<R,C,T> & rhs)
```

AST · строки 279–281

```
280 Возвращает !(lhs == rhs)
```

<a id="sym-91925"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 284 · function

```
mat<R,C,T> tdm::operator +(const mat<R,C,T> & m)
```

AST · строки 284–286

```
285 Возвращает m
```

<a id="sym-91926"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 289 · function

```
mat<R,C,T> tdm::operator -(const mat<R,C,T> & m)
```

AST · строки 289–293

```
290 Объявляет — mat<R, C, T> ret{m};
291 Вызывает ret.negate()
292 Возвращает ret
```

<a id="sym-91927"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 296 · function

```
mat<R,C,T> tdm::operator +(const mat<R,C,T> & lhs,T rhs)
```

AST · строки 296–298

```
297 Возвращает mat<R, C, T>(lhs) += rhs
```

<a id="sym-91928"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 301 · function

```
mat<R,C,T> tdm::operator +(T lhs,const mat<R,C,T> & rhs)
```

AST · строки 301–303

```
302 Возвращает mat<R, C, T>(lhs) += rhs
```

<a id="sym-91929"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 306 · function

```
mat<R,C,T> tdm::operator +(const mat<R,C,T> & lhs,const mat<R,C,T> & rhs)
```

AST · строки 306–308

```
307 Возвращает mat<R, C, T>(lhs) += rhs
```

<a id="sym-91930"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 311 · function

```
mat<R,C,T> tdm::operator -(const mat<R,C,T> & lhs,T rhs)
```

AST · строки 311–313

```
312 Возвращает mat<R, C, T>(lhs) -= rhs
```

<a id="sym-91931"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 316 · function

```
mat<R,C,T> tdm::operator -(T lhs,const mat<R,C,T> & rhs)
```

AST · строки 316–318

```
317 Возвращает mat<R, C, T>(lhs) -= rhs
```

<a id="sym-91932"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 321 · function

```
mat<R,C,T> tdm::operator -(const mat<R,C,T> & lhs,const mat<R,C,T> & rhs)
```

AST · строки 321–323

```
322 Возвращает mat<R, C, T>(lhs) -= rhs
```

<a id="sym-91933"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 326 · function

```
mat<R,C,T> tdm::operator *(const mat<R,C,T> & lhs,T rhs)
```

AST · строки 326–328

```
327 Возвращает mat<R, C, T>(lhs) *= rhs
```

<a id="sym-91934"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 331 · function

```
mat<R,C,T> tdm::operator *(T lhs,const mat<R,C,T> & rhs)
```

AST · строки 331–333

```
332 Возвращает mat<R, C, T>(rhs) *= lhs
```

<a id="sym-91935"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 336 · function

```
mat<R,C,T>::row_type tdm::operator *(const typename mat<R,C,T>::column_type & lhs,const mat<R,C,T> & rhs)
```

AST · строки 336–341

```
337 Операция — using row_type = typename mat<R, C, T>::row_type;
338 Объявляет — row_type ret;
339 Вызывает rhs.apply([&ret, &lhs](const row_type& row, dim_t ri) { ret += (row * row_type{lhs[ri]}); })
340 Возвращает ret
```

<a id="sym-91936"></a>

## tdm::operator *::__anond17afbd41402

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 339 · function

```
tdm::operator *::__anond17afbd41402(const row_type& row, dim_t ri)
```

Лямбда AST · строки 339–339

```
339 Захват лямбды — [&ret, &lhs]
339 Обновляет ret операцией += с (row * row_type{lhs[ri]})
```

<a id="sym-91937"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 344 · function

```
mat<R,C,T>::column_type tdm::operator *(const mat<R,C,T> & lhs,const typename mat<R,C,T>::row_type & rhs)
```

AST · строки 344–350

```
345 Операция — using column_type = typename mat<R, C, T>::column_type;
346 Операция — using value_type = typename column_type::value_type;
347 Объявляет — column_type ret;
348 Вызывает rhs.apply([&ret, &lhs](value_type value, dim_t ci) { ret += (lhs.column(ci) * column_type{value}); })
349 Возвращает ret
```

<a id="sym-91938"></a>

## tdm::operator *::__anond17afbd41502

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 348 · function

```
tdm::operator *::__anond17afbd41502(value_type value, dim_t ci)
```

Лямбда AST · строки 348–348

```
348 Захват лямбды — [&ret, &lhs]
348 Обновляет ret операцией += с (lhs.column(ci) * column_type{value})
```

<a id="sym-91939"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 353 · function

```
mat<R,C,T> tdm::operator *(const mat<R,S,T> & lhs,const mat<S,C,T> & rhs)
```

AST · строки 353–358

```
354 Операция — using row_type = typename mat<R, C, T>::row_type;
355 Объявляет — mat<R, C, T> ret;
356 Вызывает ret.apply([&lhs, &rhs](row_type& row, dim_t ri) { row = (lhs[ri] * rhs); })
357 Возвращает ret
```

<a id="sym-91940"></a>

## tdm::operator *::__anond17afbd41602

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 356 · function

```
tdm::operator *::__anond17afbd41602(row_type& row, dim_t ri)
```

Лямбда AST · строки 356–356

```
356 Захват лямбды — [&lhs, &rhs]
356 Записывает в row значение (lhs[ri] * rhs)
```

<a id="sym-91941"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 361 · function

```
mat<R,C,T> tdm::operator /(const mat<R,C,T> & lhs,T rhs)
```

AST · строки 361–363

```
362 Возвращает mat<R, C, T>(lhs) /= rhs
```

<a id="sym-91942"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 366 · function

```
mat<R,C,T> tdm::operator /(T lhs,const mat<R,C,T> & rhs)
```

AST · строки 366–371

```
367 Операция — using row_type = typename mat<R, C, T>::row_type;
368 Объявляет — mat<R, C, T> tmp{rhs};
369 Вызывает tmp.apply([lhs](row_type& row, dim_t /*unused*/) { row = lhs / row; })
370 Возвращает tmp
```

<a id="sym-91943"></a>

## tdm::operator /::__anond17afbd41702

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 369 · function

```
tdm::operator /::__anond17afbd41702(row_type& row, dim_t )
```

Лямбда AST · строки 369–369

```
369 Захват лямбды — [lhs]
369 Записывает в row значение lhs / row
```

<a id="sym-91944"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 374 · function

```
mat<R,C,T>::row_type tdm::operator /(const typename mat<R,C,T>::column_type & lhs,const mat<R,C,T> & rhs)
```

AST · строки 374–376

```
375 Возвращает (lhs * inverse(rhs))
```

<a id="sym-91945"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 379 · function

```
mat<R,C,T>::column_type tdm::operator /(const mat<R,C,T> & lhs,const typename mat<R,C,T>::row_type & rhs)
```

AST · строки 379–381

```
380 Возвращает (inverse(lhs) * rhs)
```

<a id="sym-91946"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 384 · function

```
mat<R,C,T> tdm::operator /(const mat<R,C,T> & lhs,const mat<R,C,T> & rhs)
```

AST · строки 384–386

```
385 Возвращает mat<R, C, T>(lhs) /= rhs
```

<a id="sym-91947"></a>

## tdm::applied

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Mat.h, строка 389 · function

```
mat<R,C,T> tdm::applied(const mat<R,C,T> & lhs,F func)
```

AST · строки 389–393

```
390 Объявляет — mat<R, C, T> m{lhs};
391 Вызывает m.apply(func)
392 Возвращает m
```

<a id="sym-91948"></a>

## tdm::impl::euler_to_quat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 28 · function

```
quat<T> tdm::impl::euler_to_quat::operator ()(const rad3<T> & rot,rot_sign signs)
```

AST · строки 28–52

```
30 Объявляет — const rad3<T> angles{rad<T>{rot[0].value * static_cast<T>(signs.x)}, rad<T>{rot[1].value * static_cast<T>(signs.y)}, rad<T>{rot[2].value * static_cast<T>(signs.z)}};
33 Объявляет — rad3<T> h{angles * static_cast<T>(0.5)};
34 Объявляет — rad3<T> c = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::cos(angle.value)}; });
35 Объявляет — rad3<T> s = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::sin(angle.value)}; });
37 Объявляет — const auto sx = s[0].value;
38 Объявляет — const auto sy = s[1].value;
39 Объявляет — const auto sz = s[2].value;
41 Объявляет — const auto cx = c[0].value;
42 Объявляет — const auto cy = c[1].value;
43 Объявляет — const auto cz = c[2].value;
46 Объявляет — const auto x = sx * cy * cz - cx * sy * sz;
47 Объявляет — const auto y = cx * sy * cz + sx * cy * sz;
48 Объявляет — const auto z = cx * cy * sz - sx * sy * cz;
49 Объявляет — const auto w = cx * cy * cz + sx * sy * sz;
51 Возвращает quat<T>{x, y, z, w}
```

<a id="sym-91949"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0102

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 34 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0102(rad<T>& angle, dim_t )
```

Лямбда AST · строки 34–34

```
34 Захват лямбды — []
34 Записывает в angle значение rad<T>{std::cos(angle.value)}
```

<a id="sym-91950"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0202

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 35 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0202(rad<T>& angle, dim_t )
```

Лямбда AST · строки 35–35

```
35 Захват лямбды — []
35 Записывает в angle значение rad<T>{std::sin(angle.value)}
```

<a id="sym-91951"></a>

## tdm::impl::euler_to_quat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 58 · function

```
quat<T> tdm::impl::euler_to_quat::operator ()(const rad3<T> & rot,rot_sign signs)
```

AST · строки 58–81

```
59 Объявляет — const rad3<T> angles{rad<T>{rot[0].value * static_cast<T>(signs.x)}, rad<T>{rot[1].value * static_cast<T>(signs.y)}, rad<T>{rot[2].value * static_cast<T>(signs.z)}};
62 Объявляет — rad3<T> h{angles * static_cast<T>(0.5)};
63 Объявляет — rad3<T> c = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::cos(angle.value)}; });
64 Объявляет — rad3<T> s = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::sin(angle.value)}; });
66 Объявляет — const auto sx = s[0].value;
67 Объявляет — const auto sy = s[1].value;
68 Объявляет — const auto sz = s[2].value;
70 Объявляет — const auto cx = c[0].value;
71 Объявляет — const auto cy = c[1].value;
72 Объявляет — const auto cz = c[2].value;
75 Объявляет — const auto x = sx * cy * cz + cx * sy * sz;
76 Объявляет — const auto y = cx * sy * cz + sx * cy * sz;
77 Объявляет — const auto z = cx * cy * sz - sx * sy * cz;
78 Объявляет — const auto w = cx * cy * cz - sx * sy * sz;
80 Возвращает quat<T>{x, y, z, w}
```

<a id="sym-91952"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0302

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 63 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0302(rad<T>& angle, dim_t )
```

Лямбда AST · строки 63–63

```
63 Захват лямбды — []
63 Записывает в angle значение rad<T>{std::cos(angle.value)}
```

<a id="sym-91953"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0402

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 64 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0402(rad<T>& angle, dim_t )
```

Лямбда AST · строки 64–64

```
64 Захват лямбды — []
64 Записывает в angle значение rad<T>{std::sin(angle.value)}
```

<a id="sym-91954"></a>

## tdm::impl::euler_to_quat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 87 · function

```
quat<T> tdm::impl::euler_to_quat::operator ()(const rad3<T> & rot,rot_sign signs)
```

AST · строки 87–110

```
88 Объявляет — const rad3<T> angles{rad<T>{rot[0].value * static_cast<T>(signs.x)}, rad<T>{rot[1].value * static_cast<T>(signs.y)}, rad<T>{rot[2].value * static_cast<T>(signs.z)}};
91 Объявляет — rad3<T> h{angles * static_cast<T>(0.5)};
92 Объявляет — rad3<T> c = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::cos(angle.value)}; });
93 Объявляет — rad3<T> s = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::sin(angle.value)}; });
95 Объявляет — const auto sx = s[0].value;
96 Объявляет — const auto sy = s[1].value;
97 Объявляет — const auto sz = s[2].value;
99 Объявляет — const auto cx = c[0].value;
100 Объявляет — const auto cy = c[1].value;
101 Объявляет — const auto cz = c[2].value;
104 Объявляет — const auto x = sx * cy * cz - cx * sy * sz;
105 Объявляет — const auto y = cx * sy * cz + sx * cy * sz;
106 Объявляет — const auto z = cx * cy * sz + sx * sy * cz;
107 Объявляет — const auto w = cx * cy * cz - sx * sy * sz;
109 Возвращает quat<T>{x, y, z, w}
```

<a id="sym-91955"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0502

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 92 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0502(rad<T>& angle, dim_t )
```

Лямбда AST · строки 92–92

```
92 Захват лямбды — []
92 Записывает в angle значение rad<T>{std::cos(angle.value)}
```

<a id="sym-91956"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0602

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 93 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0602(rad<T>& angle, dim_t )
```

Лямбда AST · строки 93–93

```
93 Захват лямбды — []
93 Записывает в angle значение rad<T>{std::sin(angle.value)}
```

<a id="sym-91957"></a>

## tdm::impl::euler_to_quat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 116 · function

```
quat<T> tdm::impl::euler_to_quat::operator ()(const rad3<T> & rot,rot_sign signs)
```

AST · строки 116–139

```
117 Объявляет — const rad3<T> angles{rad<T>{rot[0].value * static_cast<T>(signs.x)}, rad<T>{rot[1].value * static_cast<T>(signs.y)}, rad<T>{rot[2].value * static_cast<T>(signs.z)}};
120 Объявляет — rad3<T> h{angles * static_cast<T>(0.5)};
121 Объявляет — rad3<T> c = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::cos(angle.value)}; });
122 Объявляет — rad3<T> s = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::sin(angle.value)}; });
124 Объявляет — const auto sx = s[0].value;
125 Объявляет — const auto sy = s[1].value;
126 Объявляет — const auto sz = s[2].value;
128 Объявляет — const auto cx = c[0].value;
129 Объявляет — const auto cy = c[1].value;
130 Объявляет — const auto cz = c[2].value;
133 Объявляет — const auto x = sx * cy * cz - cx * sy * sz;
134 Объявляет — const auto y = cx * sy * cz - sx * cy * sz;
135 Объявляет — const auto z = cx * cy * sz + sx * sy * cz;
136 Объявляет — const auto w = cx * cy * cz + sx * sy * sz;
138 Возвращает quat<T>{x, y, z, w}
```

<a id="sym-91958"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0702

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 121 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0702(rad<T>& angle, dim_t )
```

Лямбда AST · строки 121–121

```
121 Захват лямбды — []
121 Записывает в angle значение rad<T>{std::cos(angle.value)}
```

<a id="sym-91959"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0802

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 122 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0802(rad<T>& angle, dim_t )
```

Лямбда AST · строки 122–122

```
122 Захват лямбды — []
122 Записывает в angle значение rad<T>{std::sin(angle.value)}
```

<a id="sym-91960"></a>

## tdm::impl::euler_to_quat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 145 · function

```
quat<T> tdm::impl::euler_to_quat::operator ()(const rad3<T> & rot,rot_sign signs)
```

AST · строки 145–168

```
146 Объявляет — const rad3<T> angles{rad<T>{rot[0].value * static_cast<T>(signs.x)}, rad<T>{rot[1].value * static_cast<T>(signs.y)}, rad<T>{rot[2].value * static_cast<T>(signs.z)}};
149 Объявляет — rad3<T> h{angles * static_cast<T>(0.5)};
150 Объявляет — rad3<T> c = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::cos(angle.value)}; });
151 Объявляет — rad3<T> s = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::sin(angle.value)}; });
153 Объявляет — const auto sx = s[0].value;
154 Объявляет — const auto sy = s[1].value;
155 Объявляет — const auto sz = s[2].value;
157 Объявляет — const auto cx = c[0].value;
158 Объявляет — const auto cy = c[1].value;
159 Объявляет — const auto cz = c[2].value;
162 Объявляет — const auto x = sx * cy * cz + cx * sy * sz;
163 Объявляет — const auto y = cx * sy * cz - sx * cy * sz;
164 Объявляет — const auto z = cx * cy * sz - sx * sy * cz;
165 Объявляет — const auto w = cx * cy * cz + sx * sy * sz;
167 Возвращает quat<T>{x, y, z, w}
```

<a id="sym-91961"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0902

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 150 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0902(rad<T>& angle, dim_t )
```

Лямбда AST · строки 150–150

```
150 Захват лямбды — []
150 Записывает в angle значение rad<T>{std::cos(angle.value)}
```

<a id="sym-91962"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0a02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 151 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0a02(rad<T>& angle, dim_t )
```

Лямбда AST · строки 151–151

```
151 Захват лямбды — []
151 Записывает в angle значение rad<T>{std::sin(angle.value)}
```

<a id="sym-91963"></a>

## tdm::impl::euler_to_quat::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 174 · function

```
quat<T> tdm::impl::euler_to_quat::operator ()(const rad3<T> & rot,rot_sign signs)
```

AST · строки 174–197

```
175 Объявляет — const rad3<T> angles{rad<T>{rot[0].value * static_cast<T>(signs.x)}, rad<T>{rot[1].value * static_cast<T>(signs.y)}, rad<T>{rot[2].value * static_cast<T>(signs.z)}};
178 Объявляет — rad3<T> h{angles * static_cast<T>(0.5)};
179 Объявляет — rad3<T> c = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::cos(angle.value)}; });
180 Объявляет — rad3<T> s = applied(h, [](rad<T>& angle, dim_t /*unused*/) { angle = rad<T>{std::sin(angle.value)}; });
182 Объявляет — const auto sx = s[0].value;
183 Объявляет — const auto sy = s[1].value;
184 Объявляет — const auto sz = s[2].value;
186 Объявляет — const auto cx = c[0].value;
187 Объявляет — const auto cy = c[1].value;
188 Объявляет — const auto cz = c[2].value;
191 Объявляет — const auto x = sx * cy * cz + cx * sy * sz;
192 Объявляет — const auto y = cx * sy * cz - sx * cy * sz;
193 Объявляет — const auto z = cx * cy * sz + sx * sy * cz;
194 Объявляет — const auto w = cx * cy * cz - sx * sy * sz;
196 Возвращает quat<T>{x, y, z, w}
```

<a id="sym-91964"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0b02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 179 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0b02(rad<T>& angle, dim_t )
```

Лямбда AST · строки 179–179

```
179 Захват лямбды — []
179 Записывает в angle значение rad<T>{std::cos(angle.value)}
```

<a id="sym-91965"></a>

## tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0c02

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 180 · function

```
tdm::impl::euler_to_quat::operator ()::__anon0b8fba6d0c02(rad<T>& angle, dim_t )
```

Лямбда AST · строки 180–180

```
180 Захват лямбды — []
180 Записывает в angle значение rad<T>{std::sin(angle.value)}
```

<a id="sym-91966"></a>

## tdm::impl::quat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 206 · function

```
rad3<T> tdm::impl::quat_to_euler::operator ()(const quat<T> & q,rot_sign signs)
```

AST · строки 206–240

```
207 Объявляет — const T x2 = q.x + q.x;
208 Объявляет — const T y2 = q.y + q.y;
209 Объявляет — const T z2 = q.z + q.z;
211 Объявляет — const T xx2 = q.x * x2;
212 Объявляет — const T xy2 = q.x * y2;
213 Объявляет — const T xz2 = q.x * z2;
215 Объявляет — const T yy2 = q.y * y2;
216 Объявляет — const T yz2 = q.y * z2;
218 Объявляет — const T zz2 = q.z * z2;
220 Объявляет — const T wx2 = q.w * x2;
221 Объявляет — const T wy2 = q.w * y2;
222 Объявляет — const T wz2 = q.w * z2;
225 Объявляет — rad3<T> angles;
226 Объявляет — const T sy = xz2 - wy2;
227 Записывает в angles[1] значение rad<T>(fastasin(-sy))
228 Если (std::abs(sy) < static_cast<T>(0.99999999999))
229   Записывает в angles[0] значение rad<T>(std::atan2(yz2 + wx2, static_cast<T>(1.0) - (xx2 + yy2)))
230   Записывает в angles[2] значение rad<T>(std::atan2(xy2 + wz2, static_cast<T>(1.0) - (yy2 + zz2)))
231 Иначе
232   Записывает в angles[0] значение rad<T>(static_cast<T>(0.0))
233   Записывает в angles[2] значение rad<T>(std::atan2(wz2 - xy2, static_cast<T>(1.0) - (xx2 + zz2)))
236 Обновляет angles[0].value операцией *= с static_cast<T>(signs.x)
237 Обновляет angles[1].value операцией *= с static_cast<T>(signs.y)
238 Обновляет angles[2].value операцией *= с static_cast<T>(signs.z)
239 Возвращает angles
```

<a id="sym-91967"></a>

## tdm::impl::quat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 246 · function

```
rad3<T> tdm::impl::quat_to_euler::operator ()(const quat<T> & q,rot_sign signs)
```

AST · строки 246–280

```
247 Объявляет — const T x2 = q.x + q.x;
248 Объявляет — const T y2 = q.y + q.y;
249 Объявляет — const T z2 = q.z + q.z;
251 Объявляет — const T xx2 = q.x * x2;
252 Объявляет — const T xy2 = q.x * y2;
253 Объявляет — const T xz2 = q.x * z2;
255 Объявляет — const T yy2 = q.y * y2;
256 Объявляет — const T yz2 = q.y * z2;
258 Объявляет — const T zz2 = q.z * z2;
260 Объявляет — const T wx2 = q.w * x2;
261 Объявляет — const T wy2 = q.w * y2;
262 Объявляет — const T wz2 = q.w * z2;
265 Объявляет — rad3<T> angles;
266 Объявляет — const T sz = xy2 + wz2;
267 Записывает в angles[2] значение rad<T>(fastasin(sz))
268 Если (std::abs(sz) < static_cast<T>(0.99999999999))
269   Записывает в angles[0] значение rad<T>(std::atan2(wx2 - yz2, static_cast<T>(1.0) - (xx2 + zz2)))
270   Записывает в angles[1] значение rad<T>(std::atan2(wy2 - xz2, static_cast<T>(1.0) - (yy2 + zz2)))
271 Иначе
272   Записывает в angles[0] значение rad<T>(static_cast<T>(0.0))
273   Записывает в angles[1] значение rad<T>(std::atan2(xz2 + wy2, static_cast<T>(1.0) - (xx2 + yy2)))
276 Обновляет angles[0].value операцией *= с static_cast<T>(signs.x)
277 Обновляет angles[1].value операцией *= с static_cast<T>(signs.y)
278 Обновляет angles[2].value операцией *= с static_cast<T>(signs.z)
279 Возвращает angles
```

<a id="sym-91968"></a>

## tdm::impl::quat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 286 · function

```
rad3<T> tdm::impl::quat_to_euler::operator ()(const quat<T> & q,rot_sign signs)
```

AST · строки 286–320

```
287 Объявляет — const T x2 = q.x + q.x;
288 Объявляет — const T y2 = q.y + q.y;
289 Объявляет — const T z2 = q.z + q.z;
291 Объявляет — const T xx2 = q.x * x2;
292 Объявляет — const T xy2 = q.x * y2;
293 Объявляет — const T xz2 = q.x * z2;
295 Объявляет — const T yy2 = q.y * y2;
296 Объявляет — const T yz2 = q.y * z2;
298 Объявляет — const T zz2 = q.z * z2;
300 Объявляет — const T wx2 = q.w * x2;
301 Объявляет — const T wy2 = q.w * y2;
302 Объявляет — const T wz2 = q.w * z2;
305 Объявляет — rad3<T> angles;
306 Объявляет — const T sx = yz2 + wx2;
307 Записывает в angles[0] значение rad<T>(fastasin(sx))
308 Если (std::abs(sx) < static_cast<T>(0.99999999999))
309   Записывает в angles[1] значение rad<T>(std::atan2(wy2 - xz2, static_cast<T>(1.0) - (xx2 + yy2)))
310   Записывает в angles[2] значение rad<T>(std::atan2(wz2 - xy2, static_cast<T>(1.0) - (xx2 + zz2)))
311 Иначе
312   Записывает в angles[1] значение rad<T>(static_cast<T>(0.0))
313   Записывает в angles[2] значение rad<T>(std::atan2(xy2 + wz2, static_cast<T>(1.0) - (yy2 + zz2)))
316 Обновляет angles[0].value операцией *= с static_cast<T>(signs.x)
317 Обновляет angles[1].value операцией *= с static_cast<T>(signs.y)
318 Обновляет angles[2].value операцией *= с static_cast<T>(signs.z)
319 Возвращает angles
```

<a id="sym-91969"></a>

## tdm::impl::quat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 326 · function

```
rad3<T> tdm::impl::quat_to_euler::operator ()(const quat<T> & q,rot_sign signs)
```

AST · строки 326–360

```
327 Объявляет — const T x2 = q.x + q.x;
328 Объявляет — const T y2 = q.y + q.y;
329 Объявляет — const T z2 = q.z + q.z;
331 Объявляет — const T xx2 = q.x * x2;
332 Объявляет — const T xy2 = q.x * y2;
333 Объявляет — const T xz2 = q.x * z2;
335 Объявляет — const T yy2 = q.y * y2;
336 Объявляет — const T yz2 = q.y * z2;
338 Объявляет — const T zz2 = q.z * z2;
340 Объявляет — const T wx2 = q.w * x2;
341 Объявляет — const T wy2 = q.w * y2;
342 Объявляет — const T wz2 = q.w * z2;
345 Объявляет — rad3<T> angles;
346 Объявляет — const T sz = xy2 - wz2;
347 Записывает в angles[2] значение rad<T>(fastasin(-sz))
348 Если (std::abs(sz) < static_cast<T>(0.99999999999))
349   Записывает в angles[0] значение rad<T>(std::atan2(yz2 + wx2, static_cast<T>(1.0) - (xx2 + zz2)))
350   Записывает в angles[1] значение rad<T>(std::atan2(xz2 + wy2, static_cast<T>(1.0) - (yy2 + zz2)))
351 Иначе
352   Записывает в angles[0] значение rad<T>(std::atan2(wx2 - yz2, static_cast<T>(1.0) - (xx2 + yy2)))
353   Записывает в angles[1] значение rad<T>(static_cast<T>(0.0))
356 Обновляет angles[0].value операцией *= с static_cast<T>(signs.x)
357 Обновляет angles[1].value операцией *= с static_cast<T>(signs.y)
358 Обновляет angles[2].value операцией *= с static_cast<T>(signs.z)
359 Возвращает angles
```

<a id="sym-91970"></a>

## tdm::impl::quat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 366 · function

```
rad3<T> tdm::impl::quat_to_euler::operator ()(const quat<T> & q,rot_sign signs)
```

AST · строки 366–400

```
367 Объявляет — const T x2 = q.x + q.x;
368 Объявляет — const T y2 = q.y + q.y;
369 Объявляет — const T z2 = q.z + q.z;
371 Объявляет — const T xx2 = q.x * x2;
372 Объявляет — const T xy2 = q.x * y2;
373 Объявляет — const T xz2 = q.x * z2;
375 Объявляет — const T yy2 = q.y * y2;
376 Объявляет — const T yz2 = q.y * z2;
378 Объявляет — const T zz2 = q.z * z2;
380 Объявляет — const T wx2 = q.w * x2;
381 Объявляет — const T wy2 = q.w * y2;
382 Объявляет — const T wz2 = q.w * z2;
385 Объявляет — rad3<T> angles;
386 Объявляет — const T sx = yz2 - wx2;
387 Записывает в angles[0] значение rad<T>(fastasin(-sx))
388 Если (std::abs(sx) < static_cast<T>(0.99999999999))
389   Записывает в angles[1] значение rad<T>(std::atan2(xz2 + wy2, static_cast<T>(1.0) - (xx2 + yy2)))
390   Записывает в angles[2] значение rad<T>(std::atan2(xy2 + wz2, static_cast<T>(1.0) - (xx2 + zz2)))
391 Иначе
392   Записывает в angles[1] значение rad<T>(std::atan2(wy2 - xz2, static_cast<T>(1.0) - (yy2 + zz2)))
393   Записывает в angles[2] значение rad<T>(static_cast<T>(0.0))
396 Обновляет angles[0].value операцией *= с static_cast<T>(signs.x)
397 Обновляет angles[1].value операцией *= с static_cast<T>(signs.y)
398 Обновляет angles[2].value операцией *= с static_cast<T>(signs.z)
399 Возвращает angles
```

<a id="sym-91971"></a>

## tdm::impl::quat_to_euler::operator ()

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 406 · function

```
rad3<T> tdm::impl::quat_to_euler::operator ()(const quat<T> & q,rot_sign signs)
```

AST · строки 406–440

```
407 Объявляет — const T x2 = q.x + q.x;
408 Объявляет — const T y2 = q.y + q.y;
409 Объявляет — const T z2 = q.z + q.z;
411 Объявляет — const T xx2 = q.x * x2;
412 Объявляет — const T xy2 = q.x * y2;
413 Объявляет — const T xz2 = q.x * z2;
415 Объявляет — const T yy2 = q.y * y2;
416 Объявляет — const T yz2 = q.y * z2;
418 Объявляет — const T zz2 = q.z * z2;
420 Объявляет — const T wx2 = q.w * x2;
421 Объявляет — const T wy2 = q.w * y2;
422 Объявляет — const T wz2 = q.w * z2;
425 Объявляет — rad3<T> angles;
426 Объявляет — const T sy = xz2 + wy2;
427 Записывает в angles[1] значение rad<T>(fastasin(sy))
428 Если (std::abs(sy) < static_cast<T>(0.99999999999))
429   Записывает в angles[0] значение rad<T>(std::atan2(wx2 - yz2, static_cast<T>(1.0) - (xx2 + yy2)))
430   Записывает в angles[2] значение rad<T>(std::atan2(wz2 - xy2, static_cast<T>(1.0) - (yy2 + zz2)))
431 Иначе
432   Записывает в angles[0] значение rad<T>(std::atan2(yz2 + wx2, static_cast<T>(1.0) - (xx2 + zz2)))
433   Записывает в angles[2] значение rad<T>(static_cast<T>(0.0))
436 Обновляет angles[0].value операцией *= с static_cast<T>(signs.x)
437 Обновляет angles[1].value операцией *= с static_cast<T>(signs.y)
438 Обновляет angles[2].value операцией *= с static_cast<T>(signs.z)
439 Возвращает angles
```

<a id="sym-91972"></a>

## tdm::impl::euler2quat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 444 · function

```
quat<T> tdm::impl::euler2quat(const rad3<T> & rot,rot_seq order,rot_sign signs)
```

AST · строки 444–460

```
445 Выбор ветви — switch (order)
446   Ветка rot_seq::xyz
447     Возвращает euler_to_quat<T, rot_seq::xyz>()(rot, signs)
448   Ветка rot_seq::xzy
449     Возвращает euler_to_quat<T, rot_seq::xzy>()(rot, signs)
450   Ветка rot_seq::yxz
451     Возвращает euler_to_quat<T, rot_seq::yxz>()(rot, signs)
452   Ветка rot_seq::yzx
453     Возвращает euler_to_quat<T, rot_seq::yzx>()(rot, signs)
454   Ветка rot_seq::zxy
455     Возвращает euler_to_quat<T, rot_seq::zxy>()(rot, signs)
456   Ветка rot_seq::zyx
457     Возвращает euler_to_quat<T, rot_seq::zyx>()(rot, signs)
459 Возвращает {}
```

<a id="sym-91973"></a>

## tdm::impl::quat2euler

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 463 · function

```
rad3<T> tdm::impl::quat2euler(const quat<T> & q,rot_seq order,rot_sign signs)
```

AST · строки 463–479

```
464 Выбор ветви — switch (order)
465   Ветка rot_seq::xyz
466     Возвращает quat_to_euler<T, rot_seq::xyz>()(q, signs)
467   Ветка rot_seq::xzy
468     Возвращает quat_to_euler<T, rot_seq::xzy>()(q, signs)
469   Ветка rot_seq::yxz
470     Возвращает quat_to_euler<T, rot_seq::yxz>()(q, signs)
471   Ветка rot_seq::yzx
472     Возвращает quat_to_euler<T, rot_seq::yzx>()(q, signs)
473   Ветка rot_seq::zxy
474     Возвращает quat_to_euler<T, rot_seq::zxy>()(q, signs)
475   Ветка rot_seq::zyx
476     Возвращает quat_to_euler<T, rot_seq::zyx>()(q, signs)
478 Возвращает {}
```

<a id="sym-91974"></a>

## tdm::quat::quat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 492 · function

```
tdm::quat::quat()
```

AST · строки 492–497

```
492 Инициализирует — : x{}, y{}, z{}, w{static_cast<value_type>(1.0)}
496 Пустое тело функции.
```

<a id="sym-91975"></a>

## tdm::quat::quat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 499 · function

```
tdm::quat::quat(value_type x_,value_type y_,value_type z_,value_type w_)
```

AST · строки 499–504

```
499 Инициализирует — : x{x_}, y{y_}, z{z_}, w{w_}
503 Пустое тело функции.
```

<a id="sym-91976"></a>

## tdm::quat::from_euler

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 507 · function

```
quat<T> tdm::quat::from_euler(const rad3<T> & rot,rot_sign signs)
```

AST · строки 507–509

```
508 Возвращает impl::euler_to_quat<value_type, order>()(rot, signs)
```

<a id="sym-91977"></a>

## tdm::quat::quat

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 511 · function

```
tdm::quat::quat(const rad3<value_type> & rot,rot_seq order,rot_sign signs)
```

AST · строки 511–513

```
511 Инициализирует — : quat{impl::euler2quat(rot, order, signs)}
512 Пустое тело функции.
```

<a id="sym-91978"></a>

## tdm::quat::operator +=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 515 · function

```
quat & tdm::quat::operator +=(const quat & rhs)
```

Границы Ctags · строки 515–521

```
516 Обновляет x операцией += с rhs.x
517 Обновляет y операцией += с rhs.y
518 Обновляет z операцией += с rhs.z
519 Обновляет w операцией += с rhs.w
520 Возвращает *this
```

<a id="sym-91979"></a>

## tdm::quat::operator -=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 523 · function

```
quat & tdm::quat::operator -=(const quat & rhs)
```

Границы Ctags · строки 523–529

```
524 Обновляет x операцией -= с rhs.x
525 Обновляет y операцией -= с rhs.y
526 Обновляет z операцией -= с rhs.z
527 Обновляет w операцией -= с rhs.w
528 Возвращает *this
```

<a id="sym-91980"></a>

## tdm::quat::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 531 · function

```
quat & tdm::quat::operator *=(const quat & rhs)
```

Границы Ctags · строки 531–538

```
532 Объявляет — const quat lhs{*this};
533 Записывает в x значение lhs.w * rhs.x + lhs.x * rhs.w + lhs.y * rhs.z - lhs.z * rhs.y
534 Записывает в y значение lhs.w * rhs.y + lhs.y * rhs.w + lhs.z * rhs.x - lhs.x * rhs.z
535 Записывает в z значение lhs.w * rhs.z + lhs.z * rhs.w + lhs.x * rhs.y - lhs.y * rhs.x
536 Записывает в w значение lhs.w * rhs.w - lhs.x * rhs.x - lhs.y * rhs.y - lhs.z * rhs.z
537 Возвращает *this
```

<a id="sym-91981"></a>

## tdm::quat::operator *=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 540 · function

```
quat & tdm::quat::operator *=(value_type val)
```

Границы Ctags · строки 540–546

```
541 Обновляет x операцией *= с val
542 Обновляет y операцией *= с val
543 Обновляет z операцией *= с val
544 Обновляет w операцией *= с val
545 Возвращает *this
```

<a id="sym-91982"></a>

## tdm::quat::operator /=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 548 · function

```
quat & tdm::quat::operator /=(value_type val)
```

Границы Ctags · строки 548–554

```
549 Обновляет x операцией /= с val
550 Обновляет y операцией /= с val
551 Обновляет z операцией /= с val
552 Обновляет w операцией /= с val
553 Возвращает *this
```

<a id="sym-91983"></a>

## tdm::quat::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 556 · function

```
quat tdm::quat::operator -() const
```

AST · строки 556–558

```
557 Возвращает quat{-x, -y, -z, -w}
```

<a id="sym-91984"></a>

## tdm::quat::euler

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 561 · function

```
rad3<value_type> tdm::quat::euler(rot_sign signs) const
```

AST · строки 561–563

```
562 Возвращает impl::quat_to_euler<value_type, order>()(*this, signs)
```

<a id="sym-91985"></a>

## tdm::quat::euler

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 565 · function

```
rad3<value_type> tdm::quat::euler(rot_seq order,rot_sign signs) const
```

Возвращает результат impl::quat2euler с аргументами *this, order, signs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 565–567

```
566 Возвращает impl::quat2euler(*this, order, signs)
```

<a id="sym-91986"></a>

## tdm::quat::negate

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 569 · function

```
quat & tdm::quat::negate()
```

Границы Ctags · строки 569–575

```
570 Записывает в x значение -x
571 Записывает в y значение -y
572 Записывает в z значение -z
573 Записывает в w значение -w
574 Возвращает *this
```

<a id="sym-91987"></a>

## tdm::quat::length2

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 577 · function

```
value_type tdm::quat::length2() const
```

AST · строки 577–579

```
578 Возвращает x * x + y * y + z * z + w * w
```

<a id="sym-91988"></a>

## tdm::quat::length

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 581 · function

```
value_type tdm::quat::length() const
```

AST · строки 581–583

```
582 Возвращает std::sqrt(length2())
```

<a id="sym-91989"></a>

## tdm::quat::normalize

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 585 · function

```
quat & tdm::quat::normalize()
```

Границы Ctags · строки 585–592

```
586 Объявляет — const value_type il = static_cast<T>(1.0) / length();
587 Обновляет x операцией *= с il
588 Обновляет y операцией *= с il
589 Обновляет z операцией *= с il
590 Обновляет w операцией *= с il
591 Возвращает *this
```

<a id="sym-91990"></a>

## tdm::operator ==

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 596 · function

```
bool tdm::operator ==(const quat<T> & lhs,const quat<T> & rhs)
```

AST · строки 596–598

```
597 Возвращает (lhs.x == rhs.x) && (lhs.y == rhs.y) && (lhs.z == rhs.z) && (lhs.w == rhs.w)
```

<a id="sym-91991"></a>

## tdm::operator !=

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 601 · function

```
bool tdm::operator !=(const quat<T> & lhs,const quat<T> & rhs)
```

AST · строки 601–603

```
602 Возвращает !(lhs == rhs)
```

<a id="sym-91992"></a>

## tdm::operator +

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 606 · function

```
quat<T> tdm::operator +(const quat<T> & lhs,const quat<T> & rhs)
```

AST · строки 606–608

```
607 Возвращает quat<T>(lhs) += rhs
```

<a id="sym-91993"></a>

## tdm::operator -

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 611 · function

```
quat<T> tdm::operator -(const quat<T> & lhs,const quat<T> & rhs)
```

AST · строки 611–613

```
612 Возвращает quat<T>(lhs) -= rhs
```

<a id="sym-91994"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 616 · function

```
quat<T> tdm::operator *(const quat<T> & lhs,const quat<T> & rhs)
```

AST · строки 616–618

```
617 Возвращает quat<T>(lhs) *= rhs
```

<a id="sym-91995"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 621 · function

```
quat<T> tdm::operator *(const quat<T> & lhs,T rhs)
```

AST · строки 621–623

```
622 Возвращает quat<T>(lhs) *= rhs
```

<a id="sym-91996"></a>

## tdm::operator *

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 626 · function

```
quat<T> tdm::operator *(T lhs,const quat<T> & rhs)
```

AST · строки 626–628

```
627 Возвращает rhs * lhs
```

<a id="sym-91997"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 631 · function

```
quat<T> tdm::operator /(const quat<T> & lhs,T rhs)
```

AST · строки 631–633

```
632 Возвращает quat<T>(lhs) /= rhs
```

<a id="sym-91998"></a>

## tdm::operator /

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Quat.h, строка 636 · function

```
quat<T> tdm::operator /(T lhs,const quat<T> & rhs)
```

AST · строки 636–638

```
637 Возвращает rhs / lhs
```

<a id="sym-91999"></a>

## tdm::fastasin

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 12 · function

```
std::enable_if<std::is_floating_point<T>::value,T>::type tdm::fastasin(T value)
```

AST · строки 12–38

```
13 Объявляет — constexpr T FASTASIN_HALF_PI = static_cast<T>(1.5707963050);
15 Объявляет — const bool nonnegative = (value >= static_cast<T>(0.0));
16 Записывает в value значение std::abs(value)
17 Объявляет — T omx = static_cast<T>(1.0) - value;
18 Если (omx < static_cast<T>(0.0))
19   Записывает в omx значение static_cast<T>(0.0)
21 Объявляет — const T root = std::sqrt(omx);
24 Объявляет — T result = ((((((-static_cast<T>(0.0012624911) * value + static_cast<T>(0.0066700901)) * value - static_cast<T>(0.0170881256)) * value + static_cast<T>(0.0308918810)) * value - static_cast<T>(0.0501743046)) * value + static_cast<T>(0.0889789874)) * value - static_cast<T>(0.2145988016)) * value + FASTASIN_HALF_PI;
35 Обновляет result операцией *= с root
37 Возвращает (nonnegative ? FASTASIN_HALF_PI - result : result - FASTASIN_HALF_PI)
```

<a id="sym-92000"></a>

## tdm::affine::scale

Plugins/Animation/RigLogic/Source/RigLogicLib/Public/tdm/Transforms.h, строка 43 · function

```
mat<L,L,T> tdm::affine::scale(const vec<L,T> & factors)
```

AST · строки 43–45

```
44 Возвращает mat<L, L, T>::diagonal(factors)
```

