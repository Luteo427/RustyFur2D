# Записи 11001–12000

[По модулям](README.md) · [Предыдущий том](symbols-0011.md) · [Следующий том](symbols-0013.md)

<a id="sym-11001"></a>

## JsonWriter

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 43 · method

```
JsonWriter(string fileName, JsonWriterStyle style = JsonWriterStyle.Readable)
```

Границы Ctags · строки 43–47

```
46 Записывает в _style значение style
```

<a id="sym-11002"></a>

## JsonWriter

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 54 · method

```
JsonWriter(FileReference fileName, JsonWriterStyle style = JsonWriterStyle.Readable)
```

Границы Ctags · строки 54–58

```
57 Записывает в _style значение style
```

<a id="sym-11003"></a>

## JsonWriter

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 66 · method

```
JsonWriter(TextWriter writer, bool leaveOpen = false, JsonWriterStyle style = JsonWriterStyle.Readable)
```

Границы Ctags · строки 66–72

```
68 Записывает в _writer значение writer
69 Записывает в _leaveOpen значение leaveOpen
70 Записывает в _style значение style
71 Записывает в _indent значение ""
```

<a id="sym-11004"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 77 · method

```
Dispose()
```

AST · строки 77–84

```
79 Если !_leaveOpen && _writer != null
81   Вызывает _writer.Dispose()
82   Записывает в _writer значение null!
```

<a id="sym-11005"></a>

## IncreaseIndent

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 86 · method

```
IncreaseIndent()
```

AST · строки 86–92

```
88 Если _style == JsonWriterStyle.Readable
90   Обновляет _indent операцией += с "\t"
```

<a id="sym-11006"></a>

## DecreaseIndent

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 94 · method

```
DecreaseIndent()
```

AST · строки 94–100

```
96 Если _style == JsonWriterStyle.Readable
98   Записывает в _indent значение _indent.Substring(0, _indent.Length - 1)
```

<a id="sym-11007"></a>

## WriteObjectStart

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 105 · method

```
WriteObjectStart()
```

AST · строки 105–114

```
107 Вызывает WriteCommaNewline()
109 Вызывает _writer.Write(_indent)
110 Вызывает _writer.Write("{")
112 Вызывает IncreaseIndent()
113 Записывает в _bRequiresComma значение false
```

<a id="sym-11008"></a>

## WriteObjectStart

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 120 · method

```
WriteObjectStart(string objectName)
```

AST · строки 120–129

```
122 Вызывает WriteCommaNewline()
124 Вызывает WriteName(objectName)
126 Записывает в _bRequiresComma значение false
128 Вызывает WriteObjectStart()
```

<a id="sym-11009"></a>

## WriteObjectEnd

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 134 · method

```
WriteObjectEnd()
```

AST · строки 134–143

```
136 Вызывает DecreaseIndent()
138 Вызывает WriteLine()
139 Вызывает _writer.Write(_indent)
140 Вызывает _writer.Write("}")
142 Записывает в _bRequiresComma значение true
```

<a id="sym-11010"></a>

## WriteArrayStart

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 148 · method

```
WriteArrayStart()
```

AST · строки 148–156

```
150 Вызывает WriteCommaNewline()
152 Вызывает _writer.Write("{0}[", _indent)
154 Вызывает IncreaseIndent()
155 Записывает в _bRequiresComma значение false
```

<a id="sym-11011"></a>

## WriteArrayStart

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 162 · method

```
WriteArrayStart(string arrayName)
```

AST · строки 162–171

```
164 Вызывает WriteCommaNewline()
166 Вызывает WriteName(arrayName)
167 Вызывает _writer.Write('[')
169 Вызывает IncreaseIndent()
170 Записывает в _bRequiresComma значение false
```

<a id="sym-11012"></a>

## WriteArrayEnd

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 176 · method

```
WriteArrayEnd()
```

AST · строки 176–184

```
178 Вызывает DecreaseIndent()
180 Вызывает WriteLine()
181 Вызывает _writer.Write("{0}]", _indent)
183 Записывает в _bRequiresComma значение true
```

<a id="sym-11013"></a>

## WriteLine

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 186 · method

```
WriteLine()
```

AST · строки 186–192

```
188 Если _style == JsonWriterStyle.Readable
190   Вызывает _writer.WriteLine()
```

<a id="sym-11014"></a>

## WriteLine

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 194 · method

```
WriteLine(string line)
```

AST · строки 194–204

```
196 Если _style == JsonWriterStyle.Readable
198   Вызывает _writer.WriteLine(line)
201 Иначе
202   Вызывает _writer.Write(line)
```

<a id="sym-11015"></a>

## WriteStringArrayField

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 211 · method

```
WriteStringArrayField(string name, IEnumerable<string> values)
```

AST · строки 211–219

```
213 Вызывает WriteArrayStart(name)
214 Перебор — foreach (string value in values)
216   Вызывает WriteValue(value)
218 Вызывает WriteArrayEnd()
```

<a id="sym-11016"></a>

## WriteStringArrayField

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 228 · method

```
WriteStringArrayField(name, values.Select(x => x.ToString()!))
```

Вхождение вызова · строки 228–228

```
228 В содержащем коде вызывается WriteStringArrayField(name, values.Select(x => x.ToString()!)). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-11017"></a>

## WriteValue

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 235 · method

```
WriteValue(int value)
```

AST · строки 235–243

```
237 Вызывает WriteCommaNewline()
239 Вызывает _writer.Write(_indent)
240 Вызывает _writer.Write(value)
242 Записывает в _bRequiresComma значение true
```

<a id="sym-11018"></a>

## WriteValue

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 249 · method

```
WriteValue(string value)
```

AST · строки 249–257

```
251 Вызывает WriteCommaNewline()
253 Вызывает _writer.Write(_indent)
254 Вызывает WriteEscapedString(value)
256 Записывает в _bRequiresComma значение true
```

<a id="sym-11019"></a>

## WriteValue

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 264 · method

```
WriteValue(string name, string? value)
```

AST · строки 264–272

```
266 Вызывает WriteCommaNewline()
268 Вызывает WriteName(name)
269 Вызывает WriteEscapedString(value)
271 Записывает в _bRequiresComma значение true
```

<a id="sym-11020"></a>

## WriteValue

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 279 · method

```
WriteValue(string name, int value)
```

AST · строки 279–282

```
281 Вызывает WriteValueInternal(name, value.ToString())
```

<a id="sym-11021"></a>

## WriteValue

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 289 · method

```
WriteValue(string name, uint value)
```

AST · строки 289–292

```
291 Вызывает WriteValueInternal(name, value.ToString())
```

<a id="sym-11022"></a>

## WriteValue

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 299 · method

```
WriteValue(string name, double value)
```

AST · строки 299–302

```
301 Вызывает WriteValueInternal(name, value.ToString())
```

<a id="sym-11023"></a>

## WriteValue

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 309 · method

```
WriteValue(string name, bool value)
```

AST · строки 309–312

```
311 Вызывает WriteValueInternal(name, value ? "true" : "false")
```

<a id="sym-11024"></a>

## WriteValue

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 322 · method

```
WriteValue(name, value.ToString()!)
```

Вхождение вызова · строки 322–322

```
322 В содержащем коде вызывается WriteValue(name, value.ToString()!). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-11025"></a>

## WriteCommaNewline

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 325 · method

```
WriteCommaNewline()
```

AST · строки 325–335

```
327 Если _bRequiresComma
329   Вызывает WriteLine(",")
331 Иначе
331   Если _indent.Length > 0
333     Вызывает WriteLine()
```

<a id="sym-11026"></a>

## WriteName

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 337 · method

```
WriteName(string name)
```

AST · строки 337–343

```
339 Объявляет — string space = (_style == JsonWriterStyle.Readable) ? " " : "";
340 Вызывает _writer.Write(_indent)
341 Вызывает WriteEscapedString(name)
342 Вызывает _writer.Write(":{0}", space)
```

<a id="sym-11027"></a>

## WriteValueInternal

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 345 · method

```
WriteValueInternal(string name, string value)
```

AST · строки 345–353

```
347 Вызывает WriteCommaNewline()
349 Вызывает WriteName(name)
350 Вызывает _writer.Write(value)
352 Записывает в _bRequiresComma значение true
```

<a id="sym-11028"></a>

## WriteEscapedString

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 355 · method

```
WriteEscapedString(string? value)
```

AST · строки 355–364

```
358 Вызывает _writer.Write("\"")
359 Если value != null
361   Вызывает _writer.Write(EscapeString(value))
363 Вызывает _writer.Write("\"")
```

<a id="sym-11029"></a>

## EscapeString

Source/Programs/Shared/EpicGames.Core/JsonWriter.cs, строка 371 · method

```
EscapeString(string value)
```

AST · строки 371–432

```
376 Объявляет — int idx = 0;
377 Цикл — for (; idx < value.Length; idx++)
379   Объявляет — char c = value[idx];
380   Если c == '\"' || c == '\\' || Char.IsControl(c)
382     Выходит из ближайшего цикла или switch — break;
385 Если idx == value.Length
387   Возвращает value
392 Объявляет — StringBuilder result = new();
393 Вызывает result.Append(value.AsSpan(0, idx))
394 Цикл — for (; idx < value.Length; idx++)
396   Выбор ветви — switch (value[idx])
397     Операция — { case '\"': result.Append("\\\""); break; case '\\': result.Append("\\\\"); break; case '\b': result.Append("\\b"); break; case '\f': result.Append("\\f"); break; case '\n': result.Append("\\n"); break; case '\r': result.Append("\\r"); break; case '\t': result.Append("\\t"); break; default: if (Char.IsControl(value[idx])) { result.AppendFormat("\\u{0:X4}", (int)value[idx]); } else { result.Append(value[idx]); } break; }
431 Возвращает result.ToString()
```

<a id="sym-11030"></a>

## SortBy

Source/Programs/Shared/EpicGames.Core/ListExtensions.cs, строка 22 · method

```
SortBy(this List<TElement> list, Func<TElement, TField> selector)
```

AST · строки 22–26

```
24 Объявляет — IComparer<TField> defaultComparer = Comparer<TField>.Default;
25 Вызывает SortBy(list, selector, defaultComparer)
```

<a id="sym-11031"></a>

## SortBy

Source/Programs/Shared/EpicGames.Core/ListExtensions.cs, строка 36 · method

```
SortBy(this List<TElement> list, Func<TElement, TField> selector, IComparer<TField> comparer)
```

AST · строки 36–39

```
38 Вызывает list.Sort((x, y) => comparer.Compare(selector(x), selector(y)))
```

<a id="sym-11032"></a>

## AddAll

Source/Programs/Shared/EpicGames.Core/ListExtensions.cs, строка 47 · method

```
AddAll(this List<TElement> list, params TElement[] arguments)
```

AST · строки 47–50

```
49 Вызывает list.AddRange(arguments.AsEnumerable())
```

<a id="sym-11033"></a>

## AddDefinition

Source/Programs/Shared/EpicGames.Core/ListExtensions.cs, строка 58 · method

```
AddDefinition(this List<string> list, string definitionName, string value)
```

AST · строки 58–61

```
60 Вызывает list.Add($"{definitionName}={value}")
```

<a id="sym-11034"></a>

## AddDefinition

Source/Programs/Shared/EpicGames.Core/ListExtensions.cs, строка 69 · method

```
AddDefinition(this List<string> list, string definitionName, bool bValue)
```

AST · строки 69–72

```
71 Вызывает list.Add($"{definitionName}={(bValue ? "1" : "0")}")
```

<a id="sym-11035"></a>

## AddDefinition

Source/Programs/Shared/EpicGames.Core/ListExtensions.cs, строка 80 · method

```
AddDefinition(this List<string> list, string definitionName, int value)
```

AST · строки 80–83

```
82 Вызывает list.Add($"{definitionName}={value}")
```

<a id="sym-11036"></a>

## ConvertAllAsync

Source/Programs/Shared/EpicGames.Core/ListExtensions.cs, строка 118 · method

```
ConvertAllAsync(this Task<List<TInput>> input, Converter<TInput, TOutput> converter)
```

AST · строки 118–121

```
120 Возвращает (await input).ConvertAll(converter)
```

<a id="sym-11037"></a>

## Empty

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 19 · method

```
Empty()
```

AST · строки 19–19

```
19 Результат выражения — new(Array.Empty<T>(), 0, 0)
```

<a id="sym-11038"></a>

## ListSegment

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 52 · method

```
ListSegment(IList<T> list)
```

Границы Ctags · строки 52–57

```
54 Записывает в List значение list
55 Записывает в Offset значение 0
56 Записывает в Count значение list.Count
```

<a id="sym-11039"></a>

## ListSegment

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 65 · method

```
ListSegment(IList<T> list, int offset, int length)
```

Границы Ctags · строки 65–79

```
67 Если offset < 0 || offset > list.Count
69   Выбрасывает исключение — throw new ArgumentOutOfRangeException(nameof(offset));
71 Если length < 0 || offset + length > list.Count
73   Выбрасывает исключение — throw new ArgumentOutOfRangeException(nameof(length));
76 Записывает в List значение list
77 Записывает в Offset значение offset
78 Записывает в Count значение length
```

<a id="sym-11040"></a>

## Slice

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 85 · method

```
Slice(int offset)
```

AST · строки 85–96

```
87 Если offset < 0
89   Выбрасывает исключение — throw new ArgumentException("Offset may not be negative", nameof(offset));
91 Если offset > Count
93   Выбрасывает исключение — throw new ArgumentException("Offset may not exceed the length of the existing segment", nameof(offset));
95 Возвращает new ListSegment<T>(List, Offset + offset, Count - offset)
```

<a id="sym-11041"></a>

## Slice

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 103 · method

```
Slice(int offset, int count)
```

AST · строки 103–122

```
105 Если offset < 0
107   Выбрасывает исключение — throw new ArgumentException("Offset may not be negative", nameof(offset));
109 Если offset > Count
111   Выбрасывает исключение — throw new ArgumentException("Offset may not exceed the length of the existing segment", nameof(offset));
113 Если count < 0
115   Выбрасывает исключение — throw new ArgumentException("Count may not be negative", nameof(count));
117 Если offset + count > Count
119   Выбрасывает исключение — throw new ArgumentException("Offset plus count may not exceed the length of the segment", nameof(count));
121 Возвращает new ListSegment<T>(List, Offset + offset, count)
```

<a id="sym-11042"></a>

## operator ListSegment<T>

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 154 · method

```
operator ListSegment<T>(List<T> list)
```

Границы Ctags · строки 154–157

```
156 Возвращает new ListSegment<T>(list)
```

<a id="sym-11043"></a>

## Enumerator

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 185 · method

```
Enumerator(ListSegment<T> segment)
```

Границы Ctags · строки 185–190

```
187 Записывает в _list значение segment.List
188 Записывает в _index значение segment.Offset - 1
189 Записывает в _maxIndex значение segment.Offset + segment.Count
```

<a id="sym-11044"></a>

## IDisposable.Dispose

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 193 · method

```
IDisposable.Dispose()
```

Границы Ctags · строки 193–195

```
194 Пустое тело функции.
```

<a id="sym-11045"></a>

## MoveNext

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 198 · method

```
MoveNext()
```

AST · строки 198–201

```
200 Возвращает ++_index < _maxIndex
```

<a id="sym-11046"></a>

## IEnumerator.Reset

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 207 · method

```
IEnumerator.Reset()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-11047"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 211 · method

```
GetEnumerator()
```

AST · строки 211–211

```
211 Результат выражения — new Enumerator(this)
```

<a id="sym-11048"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 214 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-11049"></a>

## AsSegment

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 228 · method

```
AsSegment(this IList<T> list)
```

AST · строки 228–231

```
230 Возвращает new ListSegment<T>(list)
```

<a id="sym-11050"></a>

## AsSegment

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 240 · method

```
AsSegment(this IList<T> list, int offset)
```

AST · строки 240–243

```
242 Возвращает new ListSegment<T>(list, offset, list.Count - offset)
```

<a id="sym-11051"></a>

## AsSegment

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 253 · method

```
AsSegment(this IList<T> list, int offset, int length)
```

AST · строки 253–256

```
255 Возвращает new ListSegment<T>(list, offset, length)
```

<a id="sym-11052"></a>

## AsSegment

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 265 · method

```
AsSegment(this IList<T> list, Range range)
```

AST · строки 265–269

```
267 Записывает в (int offset, int length) значение range.GetOffsetAndLength(list.Count)
268 Возвращает new ListSegment<T>(list, offset, length)
```

<a id="sym-11053"></a>

## Slice

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 278 · method

```
Slice(this List<T> list, int offset)
```

AST · строки 278–281

```
280 Возвращает new ListSegment<T>(list, offset, list.Count - offset)
```

<a id="sym-11054"></a>

## Slice

Source/Programs/Shared/EpicGames.Core/ListSegment.cs, строка 291 · method

```
Slice(this List<T> list, int offset, int length)
```

AST · строки 291–294

```
293 Возвращает new ListSegment<T>(list, offset, length)
```

<a id="sym-11055"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/DefaultConsoleLogger.cs, строка 18 · method

```
Dispose()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-11056"></a>

## DefaultConsoleLogger

Source/Programs/Shared/EpicGames.Core/Logging/DefaultConsoleLogger.cs, строка 42 · method

```
DefaultConsoleLogger(LogLevel minLevel = LogLevel.Debug)
```

Границы Ctags · строки 42–45

```
44 Записывает в _minLevel значение minLevel
```

<a id="sym-11057"></a>

## Log

Source/Programs/Shared/EpicGames.Core/Logging/DefaultConsoleLogger.cs, строка 54 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 54–59

```
56 Объявляет — using StringWriter writer = new();
57 Вызывает Write<TState>(logLevel, state, exception, formatter, writer)
58 Вызывает Console.WriteLine(writer.ToString())
```

<a id="sym-11058"></a>

## Write

Source/Programs/Shared/EpicGames.Core/Logging/DefaultConsoleLogger.cs, строка 61 · method

```
Write(LogLevel logLevel, TState state, Exception? exception, Func<TState, Exception?, string> formatter, TextWriter textWriter)
```

AST · строки 61–115

```
63 Объявляет — DateTime time = DateTime.Now;
65 Вызывает textWriter.Write(AnsiTime)
66 Вызывает textWriter.Write($"[{time:HH:mm:ss} ")
67 Выбор ветви — switch (logLevel)
68   Операция — { case LogLevel.Trace: textWriter.Write(AnsiTrace); textWriter.Write("trc"); break; case LogLevel.Debug: textWriter.Write(AnsiDebug); textWriter.Write("dbg"); break; case LogLevel.Information: textWriter.Write(AnsiInformation); textWriter.Write("inf" + AnsiTime); break; case LogLevel.Warning: textWriter.Write(AnsiWarning); textWriter.Write("wrn" + AnsiTime); break; case LogLevel.Error: textWriter.Write(AnsiError); textWriter.Write("err"); break; case LogLevel.Critical: textWriter.Write(AnsiError); textWriter.Write("ctl"); break; }
94 Вызывает textWriter.Write(AnsiReset)
95 Вызывает textWriter.Write(AnsiTime)
96 Вызывает textWriter.Write("] ")
97 Вызывает textWriter.Write(AnsiReset)
99 Объявляет — const string OriginalFormatKeyName = "{OriginalFormat}";
100 Если state is IEnumerable<KeyValuePair<string, object>> enumerable
102   Объявляет — string? originalFormat = enumerable.FirstOrDefault(x => x.Key.Equals(OriginalFormatKeyName, StringComparison.OrdinalIgnoreCase)).Value as string;
103   Если originalFormat != null
105     Объявляет — ReadOnlySpan<char> fmt = originalFormat.AsSpan();
106     Цикл с условием — while (fmt.Length > 0)
108       Записывает в fmt значение WriteToken(fmt, enumerable, textWriter)
110     Завершает вызов без значения
114 Вызывает textWriter.Write(formatter(state, exception))
```

<a id="sym-11059"></a>

## WriteToken

Source/Programs/Shared/EpicGames.Core/Logging/DefaultConsoleLogger.cs, строка 117 · method

```
WriteToken(ReadOnlySpan<char> fmt, IEnumerable<KeyValuePair<string, object>> properties, TextWriter writer)
```

AST · строки 117–192

```
119 Объявляет — int idx = fmt.IndexOf('{');
120 Если idx == -1 || idx + 1 == fmt.Length
122   Вызывает writer.Write(fmt)
123   Возвращает []
125 Если fmt[idx + 1] == '{'
127   Вызывает writer.Write(fmt.Slice(0, idx + 1))
128   Возвращает fmt.Slice(idx + 2)
131 Вызывает writer.Write(fmt.Slice(0, idx))
132 Записывает в fmt значение fmt.Slice(idx)
134 Объявляет — int endIdx = fmt.IndexOf('}');
135 Если endIdx == -1
137   Вызывает writer.Write(fmt)
138   Возвращает []
141 Объявляет — ReadOnlySpan<char> name = fmt.Slice(1, endIdx - 1);
142 Объявляет — ReadOnlySpan<char> spec = [];
144 Объявляет — int specIdx = name.IndexOfAny(':', ',');
145 Если specIdx != -1
147   Записывает в spec значение name.Slice(specIdx)
148   Записывает в name значение name.Slice(0, specIdx)
151 Объявляет — object? obj = GetPropertyValue(properties, name);
152 Объявляет — string? color = obj switch { null => AnsiNull, bool _ => AnsiBool, byte _ => AnsiNumber, sbyte _ => AnsiNumber, short _ => AnsiNumber, ushort _ => AnsiNumber, int _ => AnsiNumber, ulong _ => AnsiNumber, float _ => AnsiNumber, double _ => AnsiNumber, string _ => AnsiString, _ => null };
172 Если color != null
174   Вызывает writer.Write(color)
177 Если spec.Length > 0
179   Вызывает writer.Write($"{{0{spec}}}", obj)
182 Иначе
183   Вызывает writer.Write(obj)
186 Если color != null
188   Вызывает writer.Write(AnsiReset)
191 Возвращает fmt.Slice(endIdx + 1)
```

<a id="sym-11060"></a>

## GetPropertyValue

Source/Programs/Shared/EpicGames.Core/Logging/DefaultConsoleLogger.cs, строка 194 · method

```
GetPropertyValue(IEnumerable<KeyValuePair<string, object>> enumerable, ReadOnlySpan<char> name)
```

AST · строки 194–204

```
196 Перебор — foreach (KeyValuePair<string, object> item in enumerable)
198   Если name.Equals(item.Key, StringComparison.Ordinal)
200     Возвращает item.Value
203 Возвращает null
```

<a id="sym-11061"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/ForwardingLogger.cs, строка 20 · method

```
Dispose()
```

AST · строки 20–26

```
22 Перебор — foreach (IDisposable child in this)
24   Вызывает child.Dispose()
```

<a id="sym-11062"></a>

## ForwardingLogger

Source/Programs/Shared/EpicGames.Core/Logging/ForwardingLogger.cs, строка 41 · method

```
ForwardingLogger(params ILogger[] loggers)
```

Границы Ctags · строки 41–44

```
43 Записывает в Loggers значение loggers
```

<a id="sym-11063"></a>

## IsEnabled

Source/Programs/Shared/EpicGames.Core/Logging/ForwardingLogger.cs, строка 62 · method

```
IsEnabled(LogLevel logLevel)
```

AST · строки 62–72

```
64 Перебор — foreach (ILogger logger in Loggers)
66   Если logger.IsEnabled(logLevel)
68     Возвращает true
71 Возвращает false
```

<a id="sym-11064"></a>

## Log

Source/Programs/Shared/EpicGames.Core/Logging/ForwardingLogger.cs, строка 75 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 75–81

```
77 Перебор — foreach (ILogger logger in Loggers)
79   Вызывает logger.Log(logLevel, eventId, state, exception, formatter)
```

<a id="sym-11065"></a>

## RebasedLogCursor

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 62 · method

```
RebasedLogCursor(ILogCursor inner, int baseLineNumber)
```

Границы Ctags · строки 62–66

```
64 Записывает в _inner значение inner
65 Записывает в _baseLineNumber значение baseLineNumber
```

<a id="sym-11066"></a>

## Rebase

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 80 · method

```
Rebase(this ILogCursor cursor, int offset)
```

AST · строки 80–83

```
82 Возвращает new RebasedLogCursor(cursor, cursor.CurrentLineNumber + offset)
```

<a id="sym-11067"></a>

## TryGetLine

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 92 · method

```
TryGetLine(this ILogCursor cursor, int offset, [NotNullWhen(true)] out string? nextLine)
```

AST · строки 92–96

```
94 Записывает в nextLine значение cursor[offset]
95 Возвращает nextLine != null
```

<a id="sym-11068"></a>

## Contains

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 104 · method

```
Contains(this ILogCursor cursor, string text)
```

AST · строки 104–104

```
104 Результат выражения — Contains(cursor, 0, text)
```

<a id="sym-11069"></a>

## Contains

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 113 · method

```
Contains(this ILogCursor cursor, int offset, string text)
```

AST · строки 113–117

```
115 Объявляет — string? line;
116 Возвращает cursor.TryGetLine(offset, out line) && line.Contains(text, StringComparison.Ordinal)
```

<a id="sym-11070"></a>

## StartsWith

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 125 · method

```
StartsWith(this ILogCursor cursor, string text)
```

AST · строки 125–125

```
125 Результат выражения — StartsWith(cursor, 0, text)
```

<a id="sym-11071"></a>

## StartsWith

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 134 · method

```
StartsWith(this ILogCursor cursor, int offset, string text)
```

AST · строки 134–138

```
136 Объявляет — string? line;
137 Возвращает cursor.TryGetLine(offset, out line) && line.StartsWith(text, StringComparison.Ordinal)
```

<a id="sym-11072"></a>

## IsMatch

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 146 · method

```
IsMatch(this ILogCursor cursor, Regex pattern)
```

AST · строки 146–149

```
148 Возвращает IsMatch(cursor, 0, pattern)
```

<a id="sym-11073"></a>

## IsMatch

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 158 · method

```
IsMatch(this ILogCursor cursor, int offset, Regex pattern)
```

AST · строки 158–162

```
160 Объявляет — string? line;
161 Возвращает cursor.TryGetLine(offset, out line) && pattern.IsMatch(line!)
```

<a id="sym-11074"></a>

## TryMatch

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 171 · method

```
TryMatch(this ILogCursor cursor, Regex pattern, [NotNullWhen(true)] out Match? outMatch)
```

AST · строки 171–174

```
173 Возвращает TryMatch(cursor, 0, pattern, out outMatch)
```

<a id="sym-11075"></a>

## TryMatch

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 184 · method

```
TryMatch(this ILogCursor cursor, int offset, Regex pattern, [NotNullWhen(true)] out Match? outMatch)
```

AST · строки 184–202

```
186 Объявляет — string? line;
187 Если !cursor.TryGetLine(offset, out line)
189   Записывает в outMatch значение null
190   Возвращает false
193 Объявляет — Match match = pattern.Match(line);
194 Если !match.Success
196   Записывает в outMatch значение null
197   Возвращает false
200 Записывает в outMatch значение match
201 Возвращает true
```

<a id="sym-11076"></a>

## MatchForwards

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 211 · method

```
MatchForwards(this ILogCursor cursor, int offset, Regex pattern)
```

AST · строки 211–218

```
213 Цикл с условием — while (IsMatch(cursor, offset + 1, pattern))
215   Операция — offset++
217 Возвращает offset
```

<a id="sym-11077"></a>

## MatchForwardsUntil

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 227 · method

```
MatchForwardsUntil(this ILogCursor cursor, int offset, Regex pattern)
```

AST · строки 227–238

```
229 Объявляет — string? nextLine;
230 Цикл — for (int nextOffset = offset + 1; cursor.TryGetLine(nextOffset, out nextLine); nextOffset++)
232   Если pattern.IsMatch(nextLine)
234     Возвращает nextOffset
237 Возвращает offset
```

<a id="sym-11078"></a>

## MatchForwardsLimited

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 248 · method

```
MatchForwardsLimited(this ILogCursor cursor, int offset, Regex pattern, int maxLines)
```

AST · строки 248–267

```
250 Объявляет — string? nextLine;
251 Объявляет — int numLines = 0;
252 Объявляет — int nextOffset = offset + 1;
253 Вызывает cursor.TryGetLine(nextOffset, out nextLine)
255 Цикл с условием — while (numLines < maxLines && nextLine != null)
258   Если pattern.IsMatch(nextLine)
260     Возвращает nextOffset
262   Вызывает cursor.TryGetLine(nextOffset, out nextLine)
263   Операция — nextOffset++
264   Операция — numLines++
266 Возвращает offset
```

<a id="sym-11079"></a>

## IsBlank

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 275 · method

```
IsBlank(this ILogCursor cursor, int offset)
```

AST · строки 275–291

```
277 Если !cursor.TryGetLine(offset, out string? line)
279   Возвращает false
282 Цикл — for (int idx = 0; idx < line.Length; idx++)
284   Если !Char.IsWhiteSpace(line[idx])
286     Возвращает false
290 Возвращает true
```

<a id="sym-11080"></a>

## IsAligned

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 300 · method

```
IsAligned(this ILogCursor cursor, int offset, string? firstLine)
```

AST · строки 300–320

```
302 Если firstLine == null || !cursor.TryGetLine(offset, out string? line)
304   Возвращает false
307 Цикл — for (int idx = 0; idx < line.Length; idx++)
309   Если idx == firstLine.Length || !Char.IsWhiteSpace(firstLine[idx])
311     Возвращает true
313   Если line[idx] != firstLine[idx]
315     Возвращает false
319 Возвращает true
```

<a id="sym-11081"></a>

## IsHanging

Source/Programs/Shared/EpicGames.Core/Logging/ILogCursor.cs, строка 329 · method

```
IsHanging(this ILogCursor cursor, int offset, string? firstLine)
```

AST · строки 329–349

```
331 Если firstLine == null || !cursor.TryGetLine(offset, out string? line)
333   Возвращает false
336 Цикл — for (int idx = 0; idx < line.Length; idx++)
338   Если idx == firstLine.Length || !Char.IsWhiteSpace(firstLine[idx])
340     Возвращает Char.IsWhiteSpace(line[idx])
342   Если line[idx] != firstLine[idx]
344     Возвращает false
348 Возвращает true
```

<a id="sym-11082"></a>

## Scope

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 45 · method

```
Scope(DefaultLoggerIndentHandler owner, ILoggerIndent indent)
```

Границы Ctags · строки 45–54

```
47 Записывает в _owner значение owner
48 Записывает в Indent значение indent
50 Под блокировкой — lock (owner._scopes)
52   Вызывает owner._scopes.Add(this)
```

<a id="sym-11083"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 59 · method

```
Dispose()
```

AST · строки 59–65

```
61 Под блокировкой — lock (_owner._scopes)
63   Вызывает _owner._scopes.Remove(this)
```

<a id="sym-11084"></a>

## FormattedLogValues

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 95 · method

```
FormattedLogValues(string indent, TState state, Func<TState, Exception?, string> formatter)
```

Границы Ctags · строки 95–100

```
97 Записывает в _indent значение indent
98 Записывает в _state значение state
99 Записывает в _formatter значение formatter
```

<a id="sym-11085"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 103 · method

```
GetEnumerator()
```

AST · строки 103–120

```
105 Объявляет — IEnumerable<KeyValuePair<string, object>>? innerEnumerable = _state as IEnumerable<KeyValuePair<string, object>>;
106 Если innerEnumerable != null
108   Перебор — foreach (KeyValuePair<string, object> pair in innerEnumerable)
110     Если pair.Key.Equals("{OriginalFormat}", StringComparison.Ordinal)
112       Передаёт управление итератору — yield return new KeyValuePair<string, object>(pair.Key, _indent + pair.Value.ToString());
115     Иначе
116       Передаёт управление итератору — yield return pair;
```

<a id="sym-11086"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 123 · method

```
IEnumerable.GetEnumerator()
```

Границы Ctags · строки 123–126

```
125 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-11087"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 134 · method

```
Format(FormattedLogValues<TState> values, Exception? exception)
```

AST · строки 134–137

```
136 Возвращает values._indent + values._formatter(values._state, exception)
```

<a id="sym-11088"></a>

## DefaultLoggerIndentHandler

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 168 · method

```
DefaultLoggerIndentHandler(ILogger inner)
```

Границы Ctags · строки 168–172

```
170 Записывает в _inner значение inner
171 Записывает в Indent значение ""
```

<a id="sym-11089"></a>

## IsEnabled

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 187 · method

```
IsEnabled(LogLevel logLevel)
```

AST · строки 187–190

```
189 Возвращает _inner.IsEnabled(logLevel)
```

<a id="sym-11090"></a>

## Log

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 193 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 193–203

```
195 Если _scopes.Count > 0
197   Объявляет — string indent = String.Join("", _scopes.Select(x => x.Indent.Indent));
198   Вызывает _inner.Log(logLevel, eventId, new FormattedLogValues<TState>(indent, state, formatter), exception, FormattedLogValues<TState>.Format)
199   Завершает вызов без значения
202 Вызывает _inner.Log(logLevel, eventId, state, exception, formatter)
```

<a id="sym-11091"></a>

## LoggerIndent

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 225 · method

```
LoggerIndent(string indent)
```

Границы Ctags · строки 225–228

```
227 Записывает в Indent значение indent
```

<a id="sym-11092"></a>

## BeginIndentScope

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerIndent.cs, строка 237 · method

```
BeginIndentScope(this ILogger logger, string indent)
```

AST · строки 237–240

```
239 Возвращает logger.BeginScope(new LoggerIndent(indent))
```

<a id="sym-11093"></a>

## LoggerProgress

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerProgress.cs, строка 93 · method

```
LoggerProgress(ILogger logger, string message)
```

Границы Ctags · строки 93–100

```
95 Записывает в _logger значение logger
96 Записывает в Message значение message
97 Записывает в _progressInternal значение String.Empty
99 Вызывает logger.LogInformation("{Progress}", message)
```

<a id="sym-11094"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerProgress.cs, строка 105 · method

```
Dispose()
```

AST · строки 105–108

```
107 Вызывает Flush()
```

<a id="sym-11095"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerProgress.cs, строка 113 · method

```
Flush()
```

AST · строки 113–125

```
115 Объявляет — string output = Message;
116 Если !String.IsNullOrEmpty(Progress)
118   Обновляет output операцией += с $" {Progress}"
120 Если !String.Equals(output, _lastOutput, StringComparison.Ordinal)
122   Вызывает _logger.LogInformation("{Progress}", output)
123   Записывает в _lastOutput значение output
```

<a id="sym-11096"></a>

## BeginProgressScope

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerProgress.cs, строка 134 · method

```
BeginProgressScope(this ILogger logger, string message)
```

AST · строки 134–137

```
136 Возвращает new LoggerProgress(logger, message)
```

<a id="sym-11097"></a>

## LogScopedPropertyBuilder

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerProperty.cs, строка 27 · method

```
LogScopedPropertyBuilder(ILogger logger)
```

Границы Ctags · строки 27–31

```
29 Записывает в _properties значение []
30 Записывает в _logger значение logger
```

<a id="sym-11098"></a>

## WithProperty

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerProperty.cs, строка 39 · method

```
WithProperty(string key, object value)
```

AST · строки 39–43

```
41 Записывает в _properties[key] значение value
42 Возвращает this
```

<a id="sym-11099"></a>

## BeginScope

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerProperty.cs, строка 49 · method

```
BeginScope()
```

AST · строки 49–52

```
51 Возвращает _logger.BeginScope(_properties)
```

<a id="sym-11100"></a>

## WithProperty

Source/Programs/Shared/EpicGames.Core/Logging/ILoggerProperty.cs, строка 72 · method

```
WithProperty(this ILogger logger, string key, object value)
```

AST · строки 72–77

```
74 Объявляет — LogScopedPropertyBuilder builder = new(logger);
75 Вызывает builder.WithProperty(key, value)
76 Возвращает builder
```

<a id="sym-11101"></a>

## JsonLogEvent

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 45 · method

```
JsonLogEvent(LogEvent logEvent)
```

Границы Ctags · строки 45–48

```
47 Пустое тело функции.
```

<a id="sym-11102"></a>

## JsonLogEvent

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 53 · method

```
JsonLogEvent(LogLevel level, EventId eventId, int lineIndex, int lineCount, ReadOnlyMemory<byte> data)
```

Границы Ctags · строки 53–60

```
55 Записывает в Level значение level
56 Записывает в EventId значение eventId
57 Записывает в LineIndex значение lineIndex
58 Записывает в LineCount значение lineCount
59 Записывает в Data значение data
```

<a id="sym-11103"></a>

## FromLoggerState

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 66 · method

```
FromLoggerState(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 66–75

```
68 Если state is JsonLogEvent jsonLogEvent
70   Возвращает jsonLogEvent
73 Объявляет — LogEvent? logEvent = state as LogEvent ?? LogEvent.FromState(logLevel, eventId, state, exception, formatter);
74 Возвращает new JsonLogEvent(logLevel, eventId, 0, 1, logEvent.ToJsonBytes())
```

<a id="sym-11104"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 82 · method

```
Parse(ReadOnlyMemory<byte> data)
```

AST · строки 82–90

```
84 Объявляет — JsonLogEvent logEvent;
85 Если !TryParseInternal(data, out logEvent)
87   Выбрасывает исключение — throw new InvalidOperationException("Cannot parse string");
89 Возвращает logEvent
```

<a id="sym-11105"></a>

## TryParse

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 98 · method

```
TryParse(ReadOnlyMemory<byte> data, out JsonLogEvent logEvent)
```

AST · строки 98–109

```
100 Защищённый блок — try
102   Возвращает TryParseInternal(data, out logEvent)
104   Обработчик исключения — catch
106     Записывает в logEvent значение default
107     Возвращает false
```

<a id="sym-11106"></a>

## TryParse

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 117 · method

```
TryParse(string text, out JsonLogEvent logEvent)
```

AST · строки 117–121

```
119 Объявляет — byte[] data = Encoding.UTF8.GetBytes(text);
120 Возвращает TryParse(data, out logEvent)
```

<a id="sym-11107"></a>

## TryParseInternal

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 123 · method

```
TryParseInternal(ReadOnlyMemory<byte> data, out JsonLogEvent logEvent)
```

AST · строки 123–190

```
125 Объявляет — LogLevel level = LogLevel.None;
126 Объявляет — int eventId = 0;
127 Объявляет — int lineIndex = 0;
128 Объявляет — int lineCount = 1;
130 Объявляет — Utf8JsonReader reader = new(data.Span);
131 Если reader.Read() && reader.TokenType == JsonTokenType.StartObject
133   Цикл с условием — while (reader.Read() && reader.TokenType == JsonTokenType.PropertyName)
135     Объявляет — ReadOnlySpan<byte> propertyName = reader.ValueSpan;
137     Если !reader.Read()
139       Выходит из ближайшего цикла или switch — break;
141     Иначе
141       Если propertyName.SequenceEqual(LogEventPropertyName.Level) && reader.TokenType == JsonTokenType.String
143         Записывает в level значение ParseLevel(reader.ValueSpan)
145       Иначе
145         Если propertyName.SequenceEqual(LogEventPropertyName.Id) && reader.TokenType == JsonTokenType.Number
147           Записывает в eventId значение reader.GetInt32()
149         Иначе
149           Если propertyName.SequenceEqual(LogEventPropertyName.Line) && reader.TokenType == JsonTokenType.Number
151             Вызывает reader.TryGetInt32(out lineIndex)
153           Иначе
153             Если propertyName.SequenceEqual(LogEventPropertyName.LineCount) && reader.TokenType == JsonTokenType.Number
155               Вызывает reader.TryGetInt32(out lineCount)
157             Иначе
157               Если propertyName.SequenceEqual(LogEventPropertyName.Properties) && reader.TokenType == JsonTokenType.StartObject
159                 Цикл с условием — while (reader.Read() && reader.TokenType == JsonTokenType.PropertyName)
161                   Объявляет — ReadOnlySpan<byte> innerPropertyName = reader.ValueSpan;
163                   Если !reader.Read()
165                     Выходит из ближайшего цикла или switch — break;
169                   Если innerPropertyName.SequenceEqual(LogEventPropertyName.Id) && reader.TokenType == JsonTokenType.Number
171                     Записывает в eventId значение reader.GetInt32()
173                   Вызывает reader.Skip()
176     Вызывает reader.Skip()
180 Если reader.TokenType == JsonTokenType.EndObject && level != LogLevel.None && reader.BytesConsumed == data.Length
182   Записывает в logEvent значение new JsonLogEvent(level, new EventId(eventId), lineIndex, lineCount, data.ToArray())
183   Возвращает true
186 Иначе
187   Записывает в logEvent значение default
188   Возвращает false
```

<a id="sym-11108"></a>

## JsonLogEvent

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 196 · method

```
JsonLogEvent()
```

Границы Ctags · строки 196–211

```
199 Объявляет — const int LogLevelCount = (int)LogLevel.None;
201 Записывает в s_firstCharToLogLevel значение new sbyte[256]
202 Вызывает Array.Fill(s_firstCharToLogLevel, (sbyte)-1)
204 Записывает в s_logLevelNames значение new byte[LogLevelCount][]
205 Цикл — for (int idx = 0; idx < (int)LogLevel.None; idx++)
207   Объявляет — byte[] name = Encoding.UTF8.GetBytes(Enum.GetName(typeof(LogLevel), (LogLevel)idx)!);
208   Записывает в s_logLevelNames[idx] значение name
209   Записывает в s_firstCharToLogLevel[name[0]] значение (sbyte)idx
```

<a id="sym-11109"></a>

## ParseLevel

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 213 · method

```
ParseLevel(ReadOnlySpan<byte> level)
```

AST · строки 213–221

```
215 Объявляет — int result = s_firstCharToLogLevel[level[0]];
216 Если !level.SequenceEqual(s_logLevelNames[result])
218   Выбрасывает исключение — throw new InvalidOperationException();
220 Возвращает (LogLevel)result
```

<a id="sym-11110"></a>

## GetRenderedMessage

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 228 · method

```
GetRenderedMessage()
```

AST · строки 228–247

```
230 Объявляет — Utf8JsonReader reader = new(Data.Span);
231 Если reader.Read() && reader.TokenType == JsonTokenType.StartObject
233   Цикл с условием — while (reader.Read() && reader.TokenType == JsonTokenType.PropertyName)
235     Объявляет — ReadOnlySpan<byte> propertyName = reader.ValueSpan;
236     Если !reader.Read()
238       Выходит из ближайшего цикла или switch — break;
240     Иначе
240       Если propertyName.SequenceEqual(LogEventPropertyName.Message) && reader.TokenType == JsonTokenType.String
242         Возвращает new Utf8String(reader.GetUtf8String().ToArray())
246 Возвращает Utf8String.Empty
```

<a id="sym-11111"></a>

## GetLegacyLogLine

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 253 · method

```
GetLegacyLogLine()
```

AST · строки 253–295

```
255 Объявляет — Utf8JsonReader reader = new(Data.Span);
256 Если reader.Read() && reader.TokenType == JsonTokenType.StartObject
258   Объявляет — Utf8String? message = null;
259   Объявляет — ulong frame = 0;
260   Объявляет — DateTime? time = null;
261   Цикл с условием — while (reader.Read() && reader.TokenType == JsonTokenType.PropertyName)
263     Объявляет — ReadOnlySpan<byte> propertyName = reader.ValueSpan;
264     Если !reader.Read()
266       Выходит из ближайшего цикла или switch — break;
268     Иначе
268       Если propertyName.SequenceEqual(LogEventPropertyName.Time) && reader.TokenType == JsonTokenType.String
270         Записывает в time значение reader.GetDateTime()
272       Иначе
272         Если propertyName.SequenceEqual(LogEventPropertyName.Frame) && reader.TokenType == JsonTokenType.Number
274           Записывает в frame значение reader.GetUInt64()
276         Иначе
276           Если propertyName.SequenceEqual(LogEventPropertyName.Message) && reader.TokenType == JsonTokenType.String
278             Записывает в message значение new Utf8String(reader.GetUtf8String().ToArray())
282   Если message is not null
284     Если time is not null
286       Возвращает $"[{time:yyyy.MM.dd-HH.mm.ss:fff}][{frame % 1000,3}]{message}"
289     Иначе
290       Возвращает $"{message}"
294 Возвращает String.Empty
```

<a id="sym-11112"></a>

## GetMessageLineCount

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 301 · method

```
GetMessageLineCount()
```

AST · строки 301–323

```
303 Если Data.Span.IndexOf(s_newlineEscaped.Span) != -1
305   Объявляет — Utf8JsonReader reader = new(Data.Span);
306   Если reader.Read() && reader.TokenType == JsonTokenType.StartObject
308     Цикл с условием — while (reader.Read() && reader.TokenType == JsonTokenType.PropertyName)
310       Объявляет — ReadOnlySpan<byte> propertyName = reader.ValueSpan;
311       Если !reader.Read()
313         Выходит из ближайшего цикла или switch — break;
315       Иначе
315         Если propertyName.SequenceEqual(LogEventPropertyName.Message) && reader.TokenType == JsonTokenType.String
317           Возвращает CountLines(reader.ValueSpan)
322 Возвращает 1
```

<a id="sym-11113"></a>

## CountLines

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 330 · method

```
CountLines(ReadOnlySpan<byte> str)
```

AST · строки 330–345

```
332 Объявляет — int lines = 1;
333 Цикл — for (int idx = 0; idx < str.Length - 1; idx++)
335   Если str[idx] == '\\'
337     Если str[idx + 1] == 'n'
339       Операция — lines++
341     Операция — idx++
344 Возвращает lines
```

<a id="sym-11114"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 353 · method

```
Format(JsonLogEvent state, Exception? ex)
```

AST · строки 353–357

```
355 Записывает в _ значение ex
356 Возвращает LogEvent.Read(state.Data.Span).ToString()
```

<a id="sym-11115"></a>

## FindPropertiesOfType

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 364 · method

```
FindPropertiesOfType(Utf8String type)
```

AST · строки 364–368

```
366 Объявляет — JsonDocument document = JsonDocument.Parse(Data);
367 Возвращает FindPropertiesOfType(document.RootElement, type)
```

<a id="sym-11116"></a>

## FindPropertiesOfType

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 376 · method

```
FindPropertiesOfType(JsonElement line, Utf8String type)
```

AST · строки 376–402

```
378 Объявляет — JsonElement properties;
379 Если line.TryGetProperty("properties", out properties) && properties.ValueKind == JsonValueKind.Object
381   Перебор — foreach (JsonProperty property in properties.EnumerateObject())
383     Если property.Value.ValueKind == JsonValueKind.Object
385       Перебор — foreach (JsonProperty subProperty in property.Value.EnumerateObject())
387         Если subProperty.NameEquals(LogEventPropertyName.Type.Span)
389           Если subProperty.Value.ValueKind == JsonValueKind.String && subProperty.Value.ValueEquals(type.Span)
391             Передаёт управление итератору — yield return property;
394           Иначе
395             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-11117"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 405 · method

```
ToString()
```

AST · строки 405–405

```
405 Результат выражения — Encoding.UTF8.GetString(Data.ToArray())
```

<a id="sym-11118"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 408 · method

```
GetEnumerator()
```

AST · строки 408–408

```
408 Результат выражения — LogEvent.Read(Data.Span).GetEnumerator()
```

<a id="sym-11119"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 411 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-11120"></a>

## LogJsonLogEvent

Source/Programs/Shared/EpicGames.Core/Logging/JsonLogEvent.cs, строка 424 · method

```
LogJsonLogEvent(this ILogger logger, JsonLogEvent jsonLogEvent)
```

AST · строки 424–427

```
426 Вызывает logger.Log(jsonLogEvent.Level, jsonLogEvent.EventId, jsonLogEvent, null, JsonLogEvent.Format)
```

<a id="sym-11121"></a>

## LegacyEventLogger

Source/Programs/Shared/EpicGames.Core/Logging/LegacyEventLogger.cs, строка 22 · method

```
LegacyEventLogger(ILogger inner)
```

Границы Ctags · строки 22–26

```
24 Записывает в _inner значение inner
25 Записывает в _parser значение new LogEventParser(inner)
```

<a id="sym-11122"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/LegacyEventLogger.cs, строка 28 · method

```
Dispose()
```

AST · строки 28–33

```
31 Вызывает DisableThreaded()
32 Вызывает _parser.Dispose()
```

<a id="sym-11123"></a>

## SetInnerLogger

Source/Programs/Shared/EpicGames.Core/Logging/LegacyEventLogger.cs, строка 39 · method

```
SetInnerLogger(ILogger inner)
```

AST · строки 39–47

```
41 Под блокировкой — lock (_parser)
43   Вызывает _parser.Flush()
44   Записывает в _inner значение inner
45   Записывает в _parser.Logger значение inner
```

<a id="sym-11124"></a>

## EnableThreaded

Source/Programs/Shared/EpicGames.Core/Logging/LegacyEventLogger.cs, строка 52 · method

```
EnableThreaded()
```

AST · строки 52–56

```
54 Объявляет — ThreadingState created = new();
55 Вызывает Interlocked.CompareExchange(ref _state, created, null)
```

<a id="sym-11125"></a>

## DisableThreaded

Source/Programs/Shared/EpicGames.Core/Logging/LegacyEventLogger.cs, строка 61 · method

```
DisableThreaded()
```

AST · строки 61–65

```
63 Объявляет — ThreadingState? state = Interlocked.Exchange(ref _state, null);
64 Вызывает state?.Stop()
```

<a id="sym-11126"></a>

## Log

Source/Programs/Shared/EpicGames.Core/Logging/LegacyEventLogger.cs, строка 72 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 72–112

```
74 Вложенное определение — void DoLog()
84 Объявляет — ThreadingState? s = Volatile.Read(ref _state);
85 Если s == null
87   Вызывает DoLog()
88   Завершает вызов без значения
91 Если logLevel < LogLevel.Error
94   Вызывает s.Writer.TryWrite(DoLog)
95   Завершает вызов без значения
99 Объявляет — using ManualResetEventSlim done = new(false, spinCount: 1);
100 Вызывает s.Writer.TryWrite(() => { try { DoLog(); } finally { done.Set(); } })
111 Вызывает done.Wait()
```

<a id="sym-11127"></a>

## ThreadingState

Source/Programs/Shared/EpicGames.Core/Logging/LegacyEventLogger.cs, строка 120 · method

```
ThreadingState()
```

Границы Ctags · строки 120–158

```
123 Объявляет — Channel<Action> ch = Channel.CreateUnbounded<Action>(new UnboundedChannelOptions { SingleReader = true, SingleWriter = false, AllowSynchronousContinuations = false });
129 Записывает в Writer значение ch.Writer
130 Записывает в _reader значение ch.Reader
132 Записывает в _thread значение new Thread(static o => { ThreadingState self = (ThreadingState)o!; ChannelReader<Action> reader = self._reader; while (reader.WaitToReadAsync().AsTask().GetAwaiter().GetResult()) { while (reader.TryRead(out Action? work)) { try { work(); } catch { // Swallow exceptions to keep the logging loop healthy. // Consider publishing to a fallback sink if needed. } } } }) { IsBackground = true, Name = "LegacyEventLogger", }
157 Вызывает _thread.Start(this)
```

<a id="sym-11128"></a>

## Stop

Source/Programs/Shared/EpicGames.Core/Logging/LegacyEventLogger.cs, строка 160 · method

```
Stop()
```

AST · строки 160–165

```
163 Вызывает Writer.TryComplete()
164 Вызывает _thread.Join()
```

<a id="sym-11129"></a>

## SetInnerLogger

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 196 · method

```
SetInnerLogger(ILogger logger)
```

AST · строки 196–199

```
198 Вызывает s_legacyLogger.SetInnerLogger(logger)
```

<a id="sym-11130"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 205 · method

```
FlushAsync()
```

AST · строки 205–208

```
207 Операция — await s_defaultLogger.FlushAsync()
```

<a id="sym-11131"></a>

## EnableThreaded

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 213 · method

```
EnableThreaded()
```

AST · строки 213–216

```
215 Вызывает s_legacyLogger.EnableThreaded()
```

<a id="sym-11132"></a>

## DisableThreaded

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 221 · method

```
DisableThreaded()
```

AST · строки 221–224

```
223 Вызывает s_legacyLogger.DisableThreaded()
```

<a id="sym-11133"></a>

## BackupLogFile

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 230 · method

```
BackupLogFile(FileReference outputFile)
```

AST · строки 230–276

```
232 Если !BackupLogFiles || !FileReference.Exists(outputFile)
234   Завершает вызов без значения
238 Объявляет — string filenameWithoutExtension = outputFile.GetFileNameWithoutExtension();
239 Объявляет — string extension = outputFile.GetExtension();
241 Объявляет — Regex backupForm = new(filenameWithoutExtension + @"-backup-\d\d\d\d\.\d\d\.\d\d-\d\d\.\d\d\.\d\d" + extension);
244 Перебор — foreach (FileReference oldBackup in DirectoryReference .EnumerateFiles(outputFile.Directory) // find files that match the way that we name backup files .Where(x => backupForm.IsMatch(x.GetFileName())) // sort them from newest to oldest .OrderByDescending(x => x.GetFileName()) // skip the newest ones that are to be kept; -1 because we're about to create another backup. .Skip(LogFileBackupCount - 1))
253   Вызывает Logger.LogDebug("Deleting old log file: {File}", oldBackup)
254   Вызывает FileReference.Delete(oldBackup)
259 Объявляет — DateTime fileTime = File.GetCreationTimeUtc(outputFile.FullName);
261 Объявляет — FileReference backupFile;
262 Цикл — for (; ; )
264   Объявляет — string timestamp = $"{fileTime:yyyy.MM.dd-HH.mm.ss}";
265   Записывает в backupFile значение FileReference.Combine(outputFile.Directory, $"{filenameWithoutExtension}-backup-{timestamp}{extension}")
267   Если !FileReference.Exists(backupFile)
269     Выходит из ближайшего цикла или switch — break;
272   Записывает в fileTime значение fileTime.AddSeconds(1)
275 Вызывает FileReference.Move(outputFile, backupFile)
```

<a id="sym-11134"></a>

## AddFileWriter

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 285 · method

```
AddFileWriter(string name, FileReference outputFile)
```

AST · строки 285–288

```
287 Вызывает s_defaultLogger.AddFileWriter(name, outputFile)
```

<a id="sym-11135"></a>

## AddFileWriterWithoutBackup

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 297 · method

```
AddFileWriterWithoutBackup(string name, FileReference outputFile)
```

AST · строки 297–300

```
299 Вызывает s_defaultLogger.AddFileWriterWithoutBackup(name, outputFile)
```

<a id="sym-11136"></a>

## AddStartupTraceListener

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 305 · method

```
AddStartupTraceListener()
```

AST · строки 305–308

```
307 Вызывает s_defaultLogger.AddStartupTraceListener()
```

<a id="sym-11137"></a>

## RemoveStartupTraceListener

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 313 · method

```
RemoveStartupTraceListener()
```

AST · строки 313–316

```
315 Вызывает s_defaultLogger.RemoveStartupTraceListener()
```

<a id="sym-11138"></a>

## HasFileWriter

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 322 · method

```
HasFileWriter()
```

AST · строки 322–325

```
324 Возвращает s_defaultLogger.HasFileWriter()
```

<a id="sym-11139"></a>

## GetSeverityPrefix

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 332 · method

```
GetSeverityPrefix(LogEventType severity)
```

AST · строки 332–349

```
334 Выбор ветви — switch (severity)
335   Операция — { case LogEventType.Fatal: return "FATAL ERROR: "; case LogEventType.Error: return "ERROR: "; case LogEventType.Warning: return "WARNING: "; case LogEventType.Console: return ""; case LogEventType.Verbose: return "VERBOSE: "; default: return ""; }
```

<a id="sym-11140"></a>

## WriteLinePrivate

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 360 · method

```
WriteLinePrivate(bool bWriteOnce, LogEventType verbosity, LogFormatOptions formatOptions, string format, params object?[] args)
```

AST · строки 360–443

```
362 Если Logger.IsEnabled((LogLevel)verbosity)
364   Объявляет — StringBuilder message = new();
367   Если IncludeSeverityPrefix && ((formatOptions & LogFormatOptions.NoSeverityPrefix) == 0)
369     Вызывает message.Append(GetSeverityPrefix(verbosity))
370     Если message.Length > 0 && IncludeProgramNameWithSeverityPrefix
373       Вызывает message.Insert(0, $"{Path.GetFileNameWithoutExtension(Assembly.GetEntryAssembly()!.Location)}: ")
378   Объявляет — int indentLen = message.Length;
379   Если args.Length == 0
381     Вызывает message.Append(format)
384   Иначе
385     Вызывает message.AppendFormat(format, args)
389   Вызывает message.Replace("\r\n", "\n")
392   Объявляет — int trimLen = message.Length;
393   Цикл с условием — while (trimLen > 0 && " \t\r\n".Contains(message[trimLen - 1], StringComparison.Ordinal))
395     Операция — trimLen--
397   Вызывает message.Remove(trimLen, message.Length - trimLen)
400   Цикл с условием — while (indentLen < message.Length && message[indentLen] == ' ')
402     Операция — indentLen++
406   Цикл — for (int idx = 0; idx < message.Length; idx++)
408     Если message[idx] == '\n'
410       Вызывает message.Insert(idx + 1, " ", indentLen)
411       Обновляет idx операцией += с indentLen
416   Если bWriteOnce && !s_writeOnceSet.TryAdd(message.ToString(), true)
418     Завершает вызов без значения
422   Если verbosity < LogEventType.Console
424     Вызывает Logger.Log((LogLevel)verbosity, "{Message}", message.ToString())
427   Иначе
428     Под блокировкой — lock (EventParser)
430       Объявляет — int baseIdx = 0;
431       Цикл — for (int idx = 0; idx < message.Length; idx++)
433         Если message[idx] == '\n'
435           Вызывает EventParser.WriteLine(message.ToString(baseIdx, idx - baseIdx))
436           Записывает в baseIdx значение idx + 1
439       Вызывает EventParser.WriteLine(message.ToString(baseIdx, message.Length - baseIdx))
```

<a id="sym-11141"></a>

## WriteLineIf

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 453 · method

```
WriteLineIf(bool condition, LogEventType verbosity, string format, params object?[] args)
```

AST · строки 453–459

```
455 Если condition
457   Вызывает WriteLinePrivate(false, verbosity, LogFormatOptions.None, format, args)
```

<a id="sym-11142"></a>

## WriteLine

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 468 · method

```
WriteLine(LogEventType verbosity, string format, params object?[] args)
```

AST · строки 468–471

```
470 Вызывает WriteLinePrivate(false, verbosity, LogFormatOptions.None, format, args)
```

<a id="sym-11143"></a>

## WriteLine

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 481 · method

```
WriteLine(LogEventType verbosity, LogFormatOptions formatOptions, string format, params object?[] args)
```

AST · строки 481–484

```
483 Вызывает WriteLinePrivate(false, verbosity, formatOptions, format, args)
```

<a id="sym-11144"></a>

## WriteException

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 491 · method

```
WriteException(Exception ex, FileReference? logFileName)
```

AST · строки 491–499

```
493 Объявляет — string logSuffix = (logFileName == null) ? "" : String.Format("\n(see {0} for full exception trace)", logFileName);
494 Вызывает Logger.LogDebug("==============================================================================")
495 Вызывает Logger.LogError(ex, "{Message}{Suffix}", ExceptionUtils.FormatException(ex), logSuffix)
496 Вызывает Logger.LogDebug("")
497 Вызывает Logger.LogDebug("{Details}", ExceptionUtils.FormatExceptionDetails(ex))
498 Вызывает Logger.LogDebug("==============================================================================")
```

<a id="sym-11145"></a>

## TraceError

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 508 · method

```
TraceError(string format, params object?[] args)
```

AST · строки 508–511

```
510 Вызывает WriteLinePrivate(false, LogEventType.Error, LogFormatOptions.None, format, args)
```

<a id="sym-11146"></a>

## TraceErrorTask

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 520 · method

```
TraceErrorTask(FileReference file, string format, params object?[] args)
```

AST · строки 520–523

```
522 Вызывает WriteLinePrivate(false, LogEventType.Error, LogFormatOptions.NoSeverityPrefix, "{0}: error: {1}", file, String.Format(format, args))
```

<a id="sym-11147"></a>

## TraceErrorTask

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 533 · method

```
TraceErrorTask(FileReference file, int line, string format, params object?[] args)
```

AST · строки 533–536

```
535 Вызывает WriteLinePrivate(false, LogEventType.Error, LogFormatOptions.NoSeverityPrefix, "{0}({1}): error: {2}", file, line, String.Format(format, args))
```

<a id="sym-11148"></a>

## TraceVerbose

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 546 · method

```
TraceVerbose(string format, params object?[] args)
```

AST · строки 546–549

```
548 Вызывает WriteLinePrivate(false, LogEventType.Verbose, LogFormatOptions.None, format, args)
```

<a id="sym-11149"></a>

## TraceInformation

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 558 · method

```
TraceInformation(string format, params object?[] args)
```

AST · строки 558–561

```
560 Вызывает WriteLinePrivate(false, LogEventType.Console, LogFormatOptions.None, format, args)
```

<a id="sym-11150"></a>

## TraceWarning

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 570 · method

```
TraceWarning(string format, params object?[] args)
```

AST · строки 570–573

```
572 Вызывает WriteLinePrivate(false, LogEventType.Warning, LogFormatOptions.None, format, args)
```

<a id="sym-11151"></a>

## TraceWarningTask

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 582 · method

```
TraceWarningTask(FileReference file, string format, params object?[] args)
```

AST · строки 582–585

```
584 Вызывает WriteLinePrivate(false, LogEventType.Warning, LogFormatOptions.NoSeverityPrefix, "{0}: warning: {1}", file, String.Format(format, args))
```

<a id="sym-11152"></a>

## TraceWarningTask

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 595 · method

```
TraceWarningTask(FileReference file, int line, string format, params object?[] args)
```

AST · строки 595–598

```
597 Вызывает WriteLinePrivate(false, LogEventType.Warning, LogFormatOptions.NoSeverityPrefix, "{0}({1}): warning: {2}", file, line, String.Format(format, args))
```

<a id="sym-11153"></a>

## TraceConsoleTask

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 607 · method

```
TraceConsoleTask(FileReference file, int line, string format, params object?[] args)
```

AST · строки 607–610

```
609 Вызывает WriteLinePrivate(false, LogEventType.Console, LogFormatOptions.NoSeverityPrefix, "{0}({1}): {2}", file, line, String.Format(format, args))
```

<a id="sym-11154"></a>

## TraceVeryVerbose

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 620 · method

```
TraceVeryVerbose(string format, params object?[] args)
```

AST · строки 620–623

```
622 Вызывает WriteLinePrivate(false, LogEventType.VeryVerbose, LogFormatOptions.None, format, args)
```

<a id="sym-11155"></a>

## TraceLog

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 633 · method

```
TraceLog(string format, params object?[] args)
```

AST · строки 633–636

```
635 Вызывает WriteLinePrivate(false, LogEventType.Log, LogFormatOptions.None, format, args)
```

<a id="sym-11156"></a>

## WriteLineOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 645 · method

```
WriteLineOnce(LogEventType verbosity, string format, params object?[] args)
```

AST · строки 645–648

```
647 Вызывает WriteLinePrivate(true, verbosity, LogFormatOptions.None, format, args)
```

<a id="sym-11157"></a>

## WriteLineOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 658 · method

```
WriteLineOnce(LogEventType verbosity, LogFormatOptions options, string format, params object?[] args)
```

AST · строки 658–661

```
660 Вызывает WriteLinePrivate(true, verbosity, options, format, args)
```

<a id="sym-11158"></a>

## TraceErrorOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 669 · method

```
TraceErrorOnce(string format, params object?[] args)
```

AST · строки 669–672

```
671 Вызывает WriteLinePrivate(true, LogEventType.Error, LogFormatOptions.None, format, args)
```

<a id="sym-11159"></a>

## TraceVerboseOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 681 · method

```
TraceVerboseOnce(string format, params object?[] args)
```

AST · строки 681–684

```
683 Вызывает WriteLinePrivate(true, LogEventType.Verbose, LogFormatOptions.None, format, args)
```

<a id="sym-11160"></a>

## TraceInformationOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 692 · method

```
TraceInformationOnce(string format, params object?[] args)
```

AST · строки 692–695

```
694 Вызывает WriteLinePrivate(true, LogEventType.Console, LogFormatOptions.None, format, args)
```

<a id="sym-11161"></a>

## TraceWarningOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 703 · method

```
TraceWarningOnce(string format, params object?[] args)
```

AST · строки 703–706

```
705 Вызывает WriteLinePrivate(true, LogEventType.Warning, LogFormatOptions.None, format, args)
```

<a id="sym-11162"></a>

## TraceWarningOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 715 · method

```
TraceWarningOnce(FileReference file, string format, params object?[] args)
```

AST · строки 715–718

```
717 Вызывает WriteLinePrivate(true, LogEventType.Warning, LogFormatOptions.NoSeverityPrefix, "{0}: warning: {1}", file, String.Format(format, args))
```

<a id="sym-11163"></a>

## TraceWarningOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 728 · method

```
TraceWarningOnce(FileReference file, int line, string format, params object?[] args)
```

AST · строки 728–731

```
730 Вызывает WriteLinePrivate(true, LogEventType.Warning, LogFormatOptions.NoSeverityPrefix, "{0}({1}): warning: {2}", file, line, String.Format(format, args))
```

<a id="sym-11164"></a>

## TraceVeryVerboseOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 740 · method

```
TraceVeryVerboseOnce(string format, params object?[] args)
```

AST · строки 740–743

```
742 Вызывает WriteLinePrivate(true, LogEventType.VeryVerbose, LogFormatOptions.None, format, args)
```

<a id="sym-11165"></a>

## TraceLogOnce

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 752 · method

```
TraceLogOnce(string format, params object?[] args)
```

AST · строки 752–755

```
754 Вызывает WriteLinePrivate(true, LogEventType.Log, LogFormatOptions.None, format, args)
```

<a id="sym-11166"></a>

## PushStatus

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 763 · method

```
PushStatus(string message)
```

AST · строки 763–766

```
765 Вызывает s_defaultLogger.PushStatus(message)
```

<a id="sym-11167"></a>

## UpdateStatus

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 773 · method

```
UpdateStatus(string message)
```

AST · строки 773–776

```
775 Вызывает s_defaultLogger.UpdateStatus(message)
```

<a id="sym-11168"></a>

## PopStatus

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 782 · method

```
PopStatus()
```

AST · строки 782–785

```
784 Вызывает s_defaultLogger.PopStatus()
```

<a id="sym-11169"></a>

## Scope

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 800 · method

```
Scope(LoggerScopeCollection outer, object? value)
```

Границы Ctags · строки 800–810

```
802 Записывает в _outer значение outer
803 Записывает в _properties значение value switch { IEnumerable<KeyValuePair<string, object?>> props => props, _ => null }
809 Вызывает _outer._scopes.Add(this)
```

<a id="sym-11170"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 812 · method

```
Dispose()
```

AST · строки 812–813

```
813 Результат выражения — _outer._scopes.Remove(this)
```

<a id="sym-11171"></a>

## IsEmpty

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 821 · method

```
IsEmpty()
```

AST · строки 821–822

```
822 Результат выражения — _scopes.Count == 0
```

<a id="sym-11172"></a>

## GetProperties

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 833 · method

```
GetProperties()
```

AST · строки 833–845

```
835 Перебор — foreach (Scope scope in _scopes)
837   Если scope.Properties != null
839     Перебор — foreach (KeyValuePair<string, object?> property in scope.Properties)
841       Передаёт управление итератору — yield return property;
```

<a id="sym-11173"></a>

## Render

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 864 · method

```
Render()
```

AST · строки 864–864

```
864 Результат выражения — Render("\n")
```

<a id="sym-11174"></a>

## Render

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 870 · method

```
Render(string newLine)
```

AST · строки 870–870

```
870 Результат выражения — String.Join(newLine, RenderLines())
```

<a id="sym-11175"></a>

## RenderLines

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 876 · method

```
RenderLines()
```

AST · строки 876–876

```
876 Результат выражения — Events.ConvertAll(x => x.ToString())
```

<a id="sym-11176"></a>

## Log

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 891 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 891–896

```
893 Объявляет — LogEvent logEvent = LogEvent.FromState(logLevel, eventId, state, exception, formatter);
894 Вызывает logEvent.AddProperties(_scopeCollection.GetProperties())
895 Вызывает Events.Add(logEvent)
```

<a id="sym-11177"></a>

## StatusMessage

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 928 · method

```
StatusMessage(string headingText, string currentText)
```

Границы Ctags · строки 928–932

```
930 Записывает в _headingText значение headingText
931 Записывает в _currentText значение currentText
```

<a id="sym-11178"></a>

## DefaultLogger

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1035 · method

```
DefaultLogger()
```

Границы Ctags · строки 1035–1050

```
1037 Записывает в OutputLevel значение LogLevel.Debug
1038 Записывает в ColorConsoleOutput значение true
1039 Записывает в IncludeStartingTimestamp значение true
1040 Записывает в EventParser значение new LogEventParser(this)
1042 Объявляет — bool bJsonStdOut = Environment.CommandLine.Contains("JsonStdOut", StringComparison.Ordinal);
1043 Объявляет — string? envVar = Environment.GetEnvironmentVariable("UE_LOG_JSON_TO_STDOUT");
1044 Если bJsonStdOut || envVar != null && Int32.TryParse(envVar, out int value) && value != 0
1046   Записывает в WriteJsonToStdOut значение true
1049 Записывает в _writeTask значение Task.Run(() => WriteFilesAsync())
```

<a id="sym-11179"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1053 · method

```
Dispose()
```

AST · строки 1053–1057

```
1055 Вызывает _eventChannel.Writer.TryComplete()
1056 Вызывает _writeTask.Wait()
```

<a id="sym-11180"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1063 · method

```
FlushAsync()
```

AST · строки 1063–1074

```
1065 Под блокировкой — lock (_syncObject)
1067   Объявляет — Channel<JsonLogEvent> prevEventChannel = _eventChannel;
1068   Записывает в _eventChannel значение Channel.CreateUnbounded<JsonLogEvent>()
1069   Вызывает prevEventChannel.Writer.TryComplete()
1072 Операция — await _writeTask
1073 Записывает в _writeTask значение Task.Run(() => WriteFilesAsync())
```

<a id="sym-11181"></a>

## WriteFilesAsync

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1079 · method

```
WriteFilesAsync()
```

AST · строки 1079–1101

```
1081 Объявляет — byte[] newline = [(byte)'\n'];
1082 Цикл с условием — while (await _eventChannel.Reader.WaitToReadAsync())
1084   Объявляет — IReadOnlyList<FileStream> streams = _jsonStreams;
1086   Объявляет — JsonLogEvent logEvent;
1087   Цикл с условием — while (_eventChannel.Reader.TryRead(out logEvent))
1089     Перебор — foreach (FileStream stream in streams)
1091       Операция — await stream.WriteAsync(logEvent.Data)
1092       Операция — await stream.WriteAsync(newline)
1096   Перебор — foreach (FileStream stream in streams)
1098     Операция — await stream.FlushAsync()
```

<a id="sym-11182"></a>

## AddTextWriter

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1109 · method

```
AddTextWriter(string name, FileReference outputFile)
```

AST · строки 1109–1128

```
1111 Защищённый блок — try
1113   Записывает в OutputFile значение outputFile
1114   Вызывает DirectoryReference.CreateDirectory(outputFile.Directory)
1115   Объявляет — TextWriterTraceListener logTraceListener = new(new StreamWriter(outputFile.FullName), name);
1116   Под блокировкой — lock (_syncObject)
1118     Вызывает Trace.Listeners.Add(logTraceListener)
1119     Вызывает WriteInitialTimestamp()
1121   Возвращает logTraceListener
1123   Обработчик исключения — catch (Exception ex)
1125     Записывает в ex.Data["LogFile"] значение outputFile
1126     Выбрасывает исключение — throw;
```

<a id="sym-11183"></a>

## AddJsonWriter

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1134 · method

```
AddJsonWriter(FileReference outputFile)
```

AST · строки 1134–1150

```
1136 Защищённый блок — try
1138   Вызывает DirectoryReference.CreateDirectory(outputFile.Directory)
1139   Под блокировкой — lock (_syncObject)
1141     Объявляет — FileStream jsonStream = FileReference.Open(outputFile, FileMode.Create, FileAccess.Write, FileShare.Read | FileShare.Delete);
1142     Записывает в _jsonStreams значение _jsonStreams.Add(jsonStream)
1145   Обработчик исключения — catch (Exception ex)
1147     Записывает в ex.Data["LogFile"] значение outputFile
1148     Выбрасывает исключение — throw;
```

<a id="sym-11184"></a>

## AddStartupTraceListener

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1155 · method

```
AddStartupTraceListener()
```

AST · строки 1155–1165

```
1157 Под блокировкой — lock (_syncObject)
1159   Если !Trace.Listeners.OfType<StartupTraceListener>().Any()
1161     Вызывает Trace.Listeners.Add(new StartupTraceListener())
1162     Вызывает WriteInitialTimestamp()
```

<a id="sym-11185"></a>

## WriteInitialTimestamp

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1170 · method

```
WriteInitialTimestamp()
```

AST · строки 1170–1178

```
1172 Если IncludeStartingTimestamp && !_includeStartingTimestampWritten
1174   Объявляет — DateTime now = DateTime.Now;
1175   Вызывает this.LogDebug("{Message}", $"Log started at {now} ({now.ToUniversalTime():yyyy-MM-ddTHH\\:mm\\:ssZ})")
1176   Записывает в _includeStartingTimestampWritten значение true
```

<a id="sym-11186"></a>

## RemoveStartupTraceListener

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1183 · method

```
RemoveStartupTraceListener()
```

AST · строки 1183–1195

```
1185 Под блокировкой — lock (_syncObject)
1187   Объявляет — StartupTraceListener? startupListener = Trace.Listeners.OfType<StartupTraceListener>().SingleOrDefault();
1188   Если startupListener is not null
1190     Вызывает Trace.Listeners.Remove(startupListener)
1193   Возвращает startupListener
```

<a id="sym-11187"></a>

## AddFileWriter

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1197 · method

```
AddFileWriter(string name, FileReference outputFile)
```

AST · строки 1197–1203

```
1199 Вызывает this.LogInformation("Log file: {OutputFile}", outputFile)
1200 Вызывает Core.Log.BackupLogFile(outputFile)
1201 Вызывает Core.Log.BackupLogFile(outputFile.ChangeExtension(".json"))
1202 Вызывает AddFileWriterWithoutBackup(name, outputFile)
```

<a id="sym-11188"></a>

## AddFileWriterWithoutBackup

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1212 · method

```
AddFileWriterWithoutBackup(string name, FileReference outputFile)
```

AST · строки 1212–1223

```
1214 Объявляет — TextWriterTraceListener textWriter = AddTextWriter(name, outputFile);
1216 Вызывает AddJsonWriter(outputFile.ChangeExtension(".json"))
1218 Под блокировкой — lock (_syncObject)
1220   Объявляет — StartupTraceListener? startupListener = RemoveStartupTraceListener();
1221   Вызывает startupListener?.CopyTo(textWriter)
```

<a id="sym-11189"></a>

## HasFileWriter

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1229 · method

```
HasFileWriter()
```

AST · строки 1229–1235

```
1231 Под блокировкой — lock (_syncObject)
1233   Возвращает Trace.Listeners.OfType<TextWriterTraceListener>().Any()
```

<a id="sym-11190"></a>

## IsEnabled

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1242 · method

```
IsEnabled(LogLevel logLevel)
```

AST · строки 1242–1245

```
1244 Возвращает logLevel >= OutputLevel
```

<a id="sym-11191"></a>

## Log

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1248 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 1248–1355

```
1250 Если !IsEnabled(logLevel)
1252   Завершает вызов без значения
1255 Объявляет — string[] lines = formatter(state, exception).Split('\n');
1256 Под блокировкой — lock (_syncObject)
1259   Объявляет — string timePrefix = String.Format("[{0:hh\\:mm\\:ss\\.fff}] ", _timer.Elapsed);
1260   Перебор — foreach (TraceListener? listener in Trace.Listeners)
1262     Если listener != null
1264       Если listener is DefaultTraceListener && logLevel < LogLevel.Information
1266         Переходит к следующей итерации — continue;
1269       Объявляет — string timePrefixActual = IncludeTimestamps && listener is not DefaultTraceListener // no timestamps when writing to the Visual Studio debug window ? timePrefix : String.Empty;
1275       Перебор — foreach (string line in lines)
1277         Объявляет — string lineWithTime = timePrefixActual + line;
1278         Вызывает listener.WriteLine(lineWithTime)
1279         Вызывает listener.Flush()
1284   Объявляет — Activity? activity = Activity.Current;
1286   Объявляет — JsonLogEvent jsonLogEvent;
1287   Если activity == null && _scopeCollection.IsEmpty()
1289     Записывает в jsonLogEvent значение JsonLogEvent.FromLoggerState(logLevel, eventId, state, exception, formatter)
1292   Иначе
1293     Объявляет — LogEvent logEvent = LogEvent.FromState(logLevel, eventId, state, exception, formatter);
1294     Вызывает logEvent.AddProperties(_scopeCollection.GetProperties())
1295     Если activity != null
1297       Вызывает logEvent.AddProperty("Activity", activity)
1299     Записывает в jsonLogEvent значение new JsonLogEvent(logEvent)
1301   Вызывает _eventChannel.Writer.TryWrite(jsonLogEvent)
1304   Если logLevel >= LogLevel.Information
1306     Вызывает FlushStatusHeading()
1308     Объявляет — bool bResetConsoleColor = false;
1309     Если ColorConsoleOutput
1311       Если logLevel == LogLevel.Warning
1313         Записывает в Console.ForegroundColor значение ConsoleColor.Yellow
1314         Записывает в bResetConsoleColor значение true
1316       Если logLevel >= LogLevel.Error
1318         Записывает в Console.ForegroundColor значение ConsoleColor.Red
1319         Записывает в bResetConsoleColor значение true
1322     Защищённый блок — try
1324       Если WriteJsonToStdOut
1326         Вызывает Console.WriteLine(Encoding.UTF8.GetString(jsonLogEvent.Data.Span))
1329       Иначе
1330         Перебор — foreach (string line in lines)
1332           Вызывает Console.WriteLine(line)
1336       Обработчик исключения — catch (IOException)
1340     finally
1343       Если bResetConsoleColor
1345         Вызывает Console.ResetColor()
1349     Если _statusMessageStack.Count > 0 && AllowStatusUpdates
1351       Вызывает SetStatusText(_statusMessageStack.Peek()._currentText)
```

<a id="sym-11192"></a>

## FlushStatusHeading

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1360 · method

```
FlushStatusHeading()
```

AST · строки 1360–1377

```
1362 Если _statusMessageStack.Count > 0
1364   Объявляет — StatusMessage currentStatus = _statusMessageStack.Peek();
1365   Если currentStatus._headingText.Length > 0 && !currentStatus._hasFlushedHeadingText && AllowStatusUpdates
1367     Вызывает SetStatusText(currentStatus._headingText)
1368     Вызывает Console.WriteLine()
1369     Записывает в _statusText значение ""
1370     Записывает в currentStatus._hasFlushedHeadingText значение true
1373   Иначе
1374     Вызывает SetStatusText("")
```

<a id="sym-11193"></a>

## PushStatus

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1385 · method

```
PushStatus(string message)
```

AST · строки 1385–1402

```
1387 Под блокировкой — lock (_syncObject)
1389   Вызывает FlushStatusHeading()
1391   Объявляет — StatusMessage newStatusMessage = new(message, message);
1392   Вызывает _statusMessageStack.Push(newStatusMessage)
1394   Вызывает _statusTimer.Restart()
1396   Если message.Length > 0
1398     Вызывает this.LogDebug("{Message}", message)
1399     Вызывает SetStatusText(message)
```

<a id="sym-11194"></a>

## UpdateStatus

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1409 · method

```
UpdateStatus(string message)
```

AST · строки 1409–1422

```
1411 Под блокировкой — lock (_syncObject)
1413   Объявляет — StatusMessage currentStatusMessage = _statusMessageStack.Peek();
1414   Записывает в currentStatusMessage._currentText значение message
1416   Если AllowStatusUpdates || _statusTimer.Elapsed.TotalSeconds > 10.0
1418     Вызывает SetStatusText(message)
1419     Вызывает _statusTimer.Restart()
```

<a id="sym-11195"></a>

## PopStatus

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1428 · method

```
PopStatus()
```

AST · строки 1428–1443

```
1430 Под блокировкой — lock (_syncObject)
1432   Объявляет — StatusMessage currentStatusMessage = _statusMessageStack.Peek();
1433   Вызывает SetStatusText(currentStatusMessage._currentText)
1435   Если _statusText.Length > 0
1437     Вызывает Console.WriteLine()
1438     Записывает в _statusText значение ""
1441   Вызывает _statusMessageStack.Pop()
```

<a id="sym-11196"></a>

## SetStatusText

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1449 · method

```
SetStatusText(string newStatusText)
```

AST · строки 1449–1486

```
1451 Если newStatusText.Length > 0
1453   Записывает в newStatusText значение LogIndent.Current + newStatusText
1456 Если _statusText != newStatusText
1458   Объявляет — int numCommonChars = 0;
1459   Цикл с условием — while (numCommonChars < _statusText.Length && numCommonChars < newStatusText.Length && _statusText[numCommonChars] == newStatusText[numCommonChars])
1461     Операция — numCommonChars++
1464   Если !AllowStatusUpdates && numCommonChars < _statusText.Length && _statusText.Length > 0
1467     Вызывает Console.WriteLine()
1468     Записывает в _statusText значение ""
1469     Записывает в numCommonChars значение 0
1472   Объявляет — StringBuilder text = new();
1473   Вызывает text.Append('\b', _statusText.Length - numCommonChars)
1474   Вызывает text.Append(newStatusText, numCommonChars, newStatusText.Length - numCommonChars)
1475   Если newStatusText.Length < _statusText.Length
1477     Объявляет — int numChars = _statusText.Length - newStatusText.Length;
1478     Вызывает text.Append(' ', numChars)
1479     Вызывает text.Append('\b', numChars)
1481   Вызывает Console.Write(text.ToString())
1483   Записывает в _statusText значение newStatusText
1484   Вызывает _statusTimer.Restart()
```

<a id="sym-11197"></a>

## CreateLogger

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1495 · method

```
CreateLogger(string categoryName)
```

AST · строки 1495–1498

```
1497 Возвращает new DefaultLogger()
```

<a id="sym-11198"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1501 · method

```
Dispose()
```

AST · строки 1501–1503

```
1502 Пустое тело функции.
```

<a id="sym-11199"></a>

## AddEpicDefault

Source/Programs/Shared/EpicGames.Core/Logging/Log.cs, строка 1515 · method

```
AddEpicDefault(this ILoggingBuilder builder)
```

AST · строки 1515–1518

```
1517 Вызывает builder.Services.AddSingleton<ILoggerProvider, DefaultLoggerProvider>()
```

<a id="sym-11200"></a>

## LogBuffer

Source/Programs/Shared/EpicGames.Core/Logging/LogBuffer.cs, строка 23 · method

```
LogBuffer(int historySize)
```

Границы Ctags · строки 23–28

```
25 Записывает в _lineNumber значение 1
26 Записывает в _history значение new string?[historySize]
27 Записывает в _nextLines значение []
```

<a id="sym-11201"></a>

## AddLine

Source/Programs/Shared/EpicGames.Core/Logging/LogBuffer.cs, строка 54 · method

```
AddLine(string? line)
```

AST · строки 54–58

```
56 Вызывает _nextLines.Add(line)
57 Записывает в NeedMoreData значение false
```

<a id="sym-11202"></a>

## AddLines

Source/Programs/Shared/EpicGames.Core/Logging/LogBuffer.cs, строка 64 · method

```
AddLines(IEnumerable<string?> lines)
```

AST · строки 64–68

```
66 Вызывает _nextLines.AddRange(lines)
67 Записывает в NeedMoreData значение false
```

<a id="sym-11203"></a>

## Advance

Source/Programs/Shared/EpicGames.Core/Logging/LogBuffer.cs, строка 74 · method

```
Advance(int count)
```

AST · строки 74–80

```
76 Цикл — for (int idx = 0; idx < count; idx++)
78   Вызывает MoveNext()
```

<a id="sym-11204"></a>

## MoveNext

Source/Programs/Shared/EpicGames.Core/Logging/LogBuffer.cs, строка 85 · method

```
MoveNext()
```

AST · строки 85–106

```
87 Если _nextLines.Count == 0
89   Выбрасывает исключение — throw new InvalidOperationException("Attempt to move past end of line buffer");
92 Операция — _historyIdx++
93 Если _historyIdx >= _history.Length
95   Записывает в _historyIdx значение 0
97 Если _historyCount < _history.Length
99   Операция — _historyCount++
102 Записывает в _history[_historyIdx] значение _nextLines[0]
103 Вызывает _nextLines.RemoveAt(0)
105 Операция — _lineNumber++
```

<a id="sym-11205"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Logging/LogBuffer.cs, строка 142 · method

```
ToString()
```

AST · строки 142–145

```
144 Возвращает CurrentLine
```

<a id="sym-11206"></a>

## AddRange

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 110 · method

```
AddRange(IEnumerable<KeyValuePair<string, object?>> properties)
```

AST · строки 110–119

```
112 Перебор — foreach (KeyValuePair<string, object?> property in properties)
114   Если _names.Add(property.Key)
116     Вызывает _properties.Add(property)
```

<a id="sym-11207"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 122 · method

```
GetEnumerator()
```

AST · строки 122–123

```
123 Результат выражения — _properties.GetEnumerator()
```

<a id="sym-11208"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 126 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-11209"></a>

## LogEvent

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 135 · method

```
LogEvent(DateTime time, LogLevel level, EventId eventId, string message, string? format, IEnumerable<KeyValuePair<string, object?>>? properties, LogException? exception)
```

Границы Ctags · строки 135–138

```
137 Пустое тело функции.
```

<a id="sym-11210"></a>

## LogEvent

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 143 · method

```
LogEvent(DateTime time, LogLevel level, EventId eventId, int lineIndex, int lineCount, string message, string? format, IEnumerable<KeyValuePair<string, object?>>? properties, LogException? exception)
```

Границы Ctags · строки 143–146

```
145 Пустое тело функции.
```

<a id="sym-11211"></a>

## LogEvent

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 151 · method

```
LogEvent(DateTime time, ulong frame, LogLevel level, EventId eventId, int lineIndex, int lineCount, string message, string? format, IEnumerable<KeyValuePair<string, object?>>? properties, LogException? exception)
```

Границы Ctags · строки 151–163

```
153 Записывает в Time значение time
154 Записывает в Frame значение frame
155 Записывает в Level значение level
156 Записывает в Id значение eventId
157 Записывает в LineIndex значение lineIndex
158 Записывает в LineCount значение lineCount
159 Записывает в Message значение message
160 Записывает в Format значение format
161 Записывает в Properties значение properties
162 Записывает в Exception значение exception
```

<a id="sym-11212"></a>

## AddProperty

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 170 · method

```
AddProperty(string name, object? value)
```

AST · строки 170–171

```
171 Результат выражения — AddProperties([KeyValuePair.Create(name, value)])
```

<a id="sym-11213"></a>

## AddProperties

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 177 · method

```
AddProperties(IEnumerable<KeyValuePair<string, object?>> properties)
```

AST · строки 177–194

```
179 Если Properties == null
181   Записывает в Properties значение properties
184 Иначе
185   Объявляет — MergedPropertyList? list = Properties as MergedPropertyList;
186   Если list == null
188     Записывает в list значение new MergedPropertyList()
189     Вызывает list.AddRange(Properties)
190     Записывает в Properties значение list
192   Вызывает list.AddRange(properties)
```

<a id="sym-11214"></a>

## GetProperty

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 201 · method

```
GetProperty(string name)
```

AST · строки 201–209

```
203 Объявляет — object? value;
204 Если TryGetProperty(name, out value)
206   Возвращает value
208 Выбрасывает исключение — throw new KeyNotFoundException($"Property {name} not found");
```

<a id="sym-11215"></a>

## GetProperty

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 217 · method

```
GetProperty(string name)
```

AST · строки 217–217

```
217 Результат выражения — (T)GetProperty(name)
```

<a id="sym-11216"></a>

## TryGetProperty

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 225 · method

```
TryGetProperty(string name, [NotNullWhen(true)] out object? value)
```

AST · строки 225–241

```
227 Если Properties != null
229   Перебор — foreach (KeyValuePair<string, object?> pair in Properties)
231     Если pair.Key.Equals(name, StringComparison.Ordinal) && pair.Value != null
233       Записывает в value значение pair.Value
234       Возвращает true
239 Записывает в value значение null
240 Возвращает false
```

<a id="sym-11217"></a>

## TryGetProperty

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 250 · method

```
TryGetProperty(string name, [NotNullWhen(true)] out T value)
```

AST · строки 250–263

```
252 Объявляет — object? untypedValue;
253 Если TryGetProperty(name, out untypedValue) && untypedValue is T typedValue
255   Записывает в value значение typedValue
256   Возвращает true
259 Иначе
260   Записывает в value значение default!
261   Возвращает false
```

<a id="sym-11218"></a>

## Read

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 270 · method

```
Read(ReadOnlySpan<byte> data)
```

AST · строки 270–275

```
272 Объявляет — Utf8JsonReader reader = new(data);
273 Вызывает reader.Read()
274 Возвращает Read(ref reader)
```

<a id="sym-11219"></a>

## Read

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 283 · method

```
Read(ref Utf8JsonReader reader)
```

AST · строки 283–339

```
286 Объявляет — DateTime time = new(0);
287 Объявляет — ulong frame = 0;
288 Объявляет — LogLevel level = LogLevel.None;
289 Объявляет — EventId eventId = new(0);
290 Объявляет — int line = 0;
291 Объявляет — int lineCount = 1;
292 Объявляет — string message = String.Empty;
293 Объявляет — string? format = null;
294 Объявляет — Dictionary<string, object?>? properties = null;
295 Объявляет — LogException? exception = null;
297 Объявляет — ReadOnlySpan<byte> propertyName;
298 Цикл — for (; JsonExtensions.TryReadNextPropertyName(ref reader, out propertyName); reader.Skip())
300   Если Utf8StringComparer.OrdinalIgnoreCase.Equals(propertyName, LogEventPropertyName.Time.Span)
302     Записывает в time значение reader.GetDateTime()
304   Иначе
304     Если Utf8StringComparer.OrdinalIgnoreCase.Equals(propertyName, LogEventPropertyName.Frame.Span)
306       Записывает в frame значение reader.GetUInt64()
308     Иначе
308       Если Utf8StringComparer.OrdinalIgnoreCase.Equals(propertyName, LogEventPropertyName.Level.Span)
310         Записывает в level значение Enum.Parse<LogLevel>(reader.GetString()!)
312       Иначе
312         Если Utf8StringComparer.OrdinalIgnoreCase.Equals(propertyName, LogEventPropertyName.Id.Span)
314           Записывает в eventId значение reader.GetInt32()
316         Иначе
316           Если Utf8StringComparer.OrdinalIgnoreCase.Equals(propertyName, LogEventPropertyName.Line.Span)
318             Записывает в line значение reader.GetInt32()
320           Иначе
320             Если Utf8StringComparer.OrdinalIgnoreCase.Equals(propertyName, LogEventPropertyName.LineCount.Span)
322               Записывает в lineCount значение reader.GetInt32()
324             Иначе
324               Если Utf8StringComparer.OrdinalIgnoreCase.Equals(propertyName, LogEventPropertyName.Message.Span)
326                 Записывает в message значение reader.GetString()!
328               Иначе
328                 Если Utf8StringComparer.OrdinalIgnoreCase.Equals(propertyName, LogEventPropertyName.Format.Span)
330                   Записывает в format значение reader.GetString()!
332                 Иначе
332                   Если Utf8StringComparer.OrdinalIgnoreCase.Equals(propertyName, LogEventPropertyName.Properties.Span)
334                     Записывает в properties значение ReadProperties(ref reader)
338 Возвращает new LogEvent(time, frame, level, eventId, line, lineCount, message, format, properties, exception)
```

<a id="sym-11220"></a>

## ReadProperties

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 341 · method

```
ReadProperties(ref Utf8JsonReader reader)
```

AST · строки 341–355

```
343 Объявляет — Dictionary<string, object?> properties = [];
345 Объявляет — ReadOnlySpan<byte> propertyName;
346 Цикл — for (; JsonExtensions.TryReadNextPropertyName(ref reader, out propertyName); reader.Skip())
348   Объявляет — string name = Encoding.UTF8.GetString(propertyName);
350   Объявляет — object? value = ReadPropertyValue(ref reader);
351   Вызывает properties.Add(name, value)
354 Возвращает properties
```

<a id="sym-11221"></a>

## ReadPropertyValue

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 357 · method

```
ReadPropertyValue(ref Utf8JsonReader reader)
```

AST · строки 357–389

```
359 Выбор ветви — switch (reader.TokenType)
360   Операция — { case JsonTokenType.Null: return null; case JsonTokenType.True: return true; case JsonTokenType.False: return false; case JsonTokenType.StartArray: return ReadArrayPropertyValue(ref reader); case JsonTokenType.StartObject: return ReadObjectPropertyValue(ref reader); case JsonTokenType.String: return reader.GetString()!; case JsonTokenType.Number: if (reader.TryGetInt32(out int intValue)) { return intValue; } else if (reader.TryGetDouble(out double doubleValue)) { return doubleValue; } else { return reader.GetString()!; } default: throw new InvalidOperationException("Unhandled property type"); }
```

<a id="sym-11222"></a>

## ReadArrayPropertyValue

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 391 · method

```
ReadArrayPropertyValue(ref Utf8JsonReader reader)
```

AST · строки 391–399

```
393 Объявляет — List<object?> result = [];
394 Цикл с условием — while (reader.Read() && reader.TokenType != JsonTokenType.EndArray)
396   Вызывает result.Add(ReadPropertyValue(ref reader))
398 Возвращает result
```

<a id="sym-11223"></a>

## ReadObjectPropertyValue

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 401 · method

```
ReadObjectPropertyValue(ref Utf8JsonReader reader)
```

AST · строки 401–427

```
404 Объявляет — Dictionary<Utf8String, object?>? properties = [];
405 Цикл — for (; JsonExtensions.TryReadNextPropertyName(ref reader, out ReadOnlySpan<byte> propertyName); reader.Skip())
407   Вызывает properties.Add(new Utf8String(propertyName.ToArray()), ReadPropertyValue(ref reader))
411 Если properties.TryGetValue(LogEventPropertyName.Type, out object? type) && type is string typeStr && properties.TryGetValue(LogEventPropertyName.Text, out object? text) && text is string textStr
413   Вызывает properties.Remove(LogEventPropertyName.Type)
414   Вызывает properties.Remove(LogEventPropertyName.Text)
416   Если properties.Count == 0
418     Возвращает new LogValue(new Utf8String(typeStr), textStr)
421   Иначе
422     Возвращает new LogValue(new Utf8String(typeStr), textStr, properties)
426 Возвращает properties
```

<a id="sym-11224"></a>

## Write

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 433 · method

```
Write(Utf8JsonWriter writer)
```

AST · строки 433–495

```
435 Вызывает writer.WriteStartObject()
436 Вызывает writer.WriteString(LogEventPropertyName.Time.Span, Time.ToString("s", CultureInfo.InvariantCulture))
438 Если Frame != 0
440   Вызывает writer.WriteNumber(LogEventPropertyName.Frame.Span, Frame)
443 Вызывает writer.WriteString(LogEventPropertyName.Level.Span, Level.ToString())
444 Вызывает writer.WriteString(LogEventPropertyName.Message.Span, Message)
446 Если Id.Id != 0
448   Вызывает writer.WriteNumber(LogEventPropertyName.Id.Span, Id.Id)
451 Если LineIndex > 0
453   Вызывает writer.WriteNumber(LogEventPropertyName.Line.Span, LineIndex)
456 Если LineCount > 1
458   Вызывает writer.WriteNumber(LogEventPropertyName.LineCount.Span, LineCount)
461 Если Format != null
463   Вызывает writer.WriteString(LogEventPropertyName.Format.Span, Format)
466 Если Properties != null && Properties.Any()
468   Вызывает writer.WriteStartObject(LogEventPropertyName.Properties.Span)
469   Перебор — foreach ((string name, object? value) in Properties!)
471     Если !name.Equals(MessageTemplate.FormatPropertyName, StringComparison.Ordinal)
473       Если name.StartsWith('@')
475         Вызывает writer.WritePropertyName(name[1..])
476         Вызывает JsonSerializer.Serialize(writer, value, value?.GetType() ?? typeof(object), s_jsonSerializerOptions)
479       Иначе
480         Вызывает writer.WritePropertyName(name)
481         Вызывает LogValueFormatter.Format(value, writer)
485   Вызывает writer.WriteEndObject()
488 Если Exception != null
490   Вызывает writer.WriteStartObject(LogEventPropertyName.Exception.Span)
491   Вызывает WriteException(ref writer, Exception)
492   Вызывает writer.WriteEndObject()
494 Вызывает writer.WriteEndObject()
```

<a id="sym-11225"></a>

## WriteException

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 502 · method

```
WriteException(ref Utf8JsonWriter writer, LogException exception)
```

AST · строки 502–526

```
504 Вызывает writer.WriteString("message", exception.Message)
505 Вызывает writer.WriteString("trace", exception.Trace)
507 Если exception.InnerException != null
509   Вызывает writer.WriteStartObject("innerException")
510   Вызывает WriteException(ref writer, exception.InnerException)
511   Вызывает writer.WriteEndObject()
514 Если exception.InnerExceptions != null
516   Вызывает writer.WriteStartArray("innerExceptions")
517   Цикл — for (int idx = 0; idx < 16 && idx < exception.InnerExceptions.Count; idx++) // Cap number of exceptions returned to avoid huge messages
519     Объявляет — LogException innerException = exception.InnerExceptions[idx];
520     Вызывает writer.WriteStartObject()
521     Вызывает WriteException(ref writer, innerException)
522     Вызывает writer.WriteEndObject()
524   Вызывает writer.WriteEndArray()
```

<a id="sym-11226"></a>

## Create

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 531 · method

```
Create(LogLevel level, string format, params object[] args)
```

AST · строки 531–532

```
532 Результат выражения — Create(level, KnownLogEvents.None, null, format, args)
```

<a id="sym-11227"></a>

## Create

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 537 · method

```
Create(LogLevel level, EventId eventId, string format, params object[] args)
```

AST · строки 537–538

```
538 Результат выражения — Create(level, eventId, null, format, args)
```

<a id="sym-11228"></a>

## Create

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 543 · method

```
Create(LogLevel level, EventId eventId, Exception? exception, string format, params object[] args)
```

AST · строки 543–550

```
545 Объявляет — Dictionary<string, object?> properties = [];
546 Вызывает MessageTemplate.ParsePropertyValues(format, args, properties)
548 Объявляет — string message = MessageTemplate.Render(format, properties!);
549 Возвращает new LogEvent(DateTime.UtcNow, level, eventId, message, format, properties, LogException.FromException(exception))
```

<a id="sym-11229"></a>

## FromState

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 555 · method

```
FromState(LogLevel level, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 555–575

```
557 Записывает в _ значение formatter
559 Если state is LogEvent logEvent
561   Возвращает logEvent
563 Если state is JsonLogEvent jsonLogEvent
565   Возвращает Read(jsonLogEvent.Data.Span)
568 Объявляет — DateTime time = DateTime.UtcNow;
571 Объявляет — IEnumerable<KeyValuePair<string, object?>>? values = state as IEnumerable<KeyValuePair<string, object?>>;
572 Объявляет — string? format = values?.FirstOrDefault(x => x.Key.Equals(MessageTemplate.FormatPropertyName, StringComparison.Ordinal)).Value?.ToString();
573 Объявляет — string message = (format == null) ? formatter(state, exception) : MessageTemplate.Render(format, values);
574 Возвращает new LogEvent(time, level, eventId, message, format, values, LogException.FromException(exception))
```

<a id="sym-11230"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 581 · method

```
GetEnumerator()
```

AST · строки 581–598

```
583 Если Format != null
585   Передаёт управление итератору — yield return new KeyValuePair<string, object?>(MessageTemplate.FormatPropertyName, Format.ToString());
588 Если Properties != null
590   Перебор — foreach ((string name, object? value) in Properties)
592     Если !name.Equals(MessageTemplate.FormatPropertyName, StringComparison.OrdinalIgnoreCase)
594       Передаёт управление итератору — yield return new KeyValuePair<string, object?>(name, value?.ToString());
```

<a id="sym-11231"></a>

## System.Collections.IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 604 · method

```
System.Collections.IEnumerable.GetEnumerator()
```

Границы Ctags · строки 604–610

```
606 Перебор — foreach (KeyValuePair<string, object?> pair in this)
608   Передаёт управление итератору — yield return pair;
```

<a id="sym-11232"></a>

## ToJsonBytes

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 615 · method

```
ToJsonBytes()
```

AST · строки 615–623

```
617 Объявляет — ArrayBufferWriter<byte> buffer = new();
618 Область использования — using (Utf8JsonWriter writer = new(buffer))
620   Вызывает Write(writer)
622 Возвращает buffer.WrittenSpan.ToArray()
```

<a id="sym-11233"></a>

## ToJson

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 628 · method

```
ToJson()
```

AST · строки 628–636

```
630 Объявляет — ArrayBufferWriter<byte> buffer = new();
631 Область использования — using (Utf8JsonWriter writer = new(buffer))
633   Вызывает Write(writer)
635 Возвращает Encoding.UTF8.GetString(buffer.WrittenSpan)
```

<a id="sym-11234"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 639 · method

```
ToString()
```

AST · строки 639–639

```
639 Результат выражения — Message
```

<a id="sym-11235"></a>

## LogException

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 672 · method

```
LogException(string message, string trace)
```

Границы Ctags · строки 672–676

```
674 Записывает в Message значение message
675 Записывает в Trace значение trace
```

<a id="sym-11236"></a>

## ProcessEvent

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 718 · method

```
ProcessEvent(LogEvent logEvent)
```

Комментарий исходника

```
<summary>
Process log event
</summary>
<param name="logEvent">Log event</param>
```

<a id="sym-11237"></a>

## FilteringEventSink

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 740 · method

```
FilteringEventSink(int[] includeEventIds, Action<LogEvent>? eventCallback = null)
```

Границы Ctags · строки 740–744

```
742 Записывает в _includeEventIds значение includeEventIds
743 Записывает в _eventCallback значение eventCallback
```

<a id="sym-11238"></a>

## ProcessEvent

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 747 · method

```
ProcessEvent(LogEvent logEvent)
```

AST · строки 747–754

```
749 Если _includeEventIds.Any(x => x == logEvent.Id.Id)
751   Вызывает _logEvents.Add(logEvent)
752   Вызывает _eventCallback?.Invoke(logEvent)
```

<a id="sym-11239"></a>

## Read

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 763 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 763–766

```
765 Возвращает LogEvent.Read(ref reader)
```

<a id="sym-11240"></a>

## Write

Source/Programs/Shared/EpicGames.Core/Logging/LogEvent.cs, строка 769 · method

```
Write(Utf8JsonWriter writer, LogEvent value, JsonSerializerOptions options)
```

AST · строки 769–772

```
771 Вызывает value.Write(writer)
```

<a id="sym-11241"></a>

## LogEventSpan

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 45 · method

```
LogEventSpan(int offset, string text)
```

Границы Ctags · строки 45–50

```
47 Записывает в Offset значение offset
48 Записывает в Text значение text
49 Записывает в Properties значение new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase)
```

<a id="sym-11242"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 56 · method

```
ToString()
```

AST · строки 56–59

```
58 Возвращает Text
```

<a id="sym-11243"></a>

## LogEventLine

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 87 · method

```
LogEventLine(string text)
```

Границы Ctags · строки 87–91

```
89 Записывает в Text значение text
90 Записывает в Spans значение []
```

<a id="sym-11244"></a>

## AddSpan

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 100 · method

```
AddSpan(int offset, int length, string name)
```

AST · строки 100–105

```
102 Объявляет — LogEventSpan span = new(offset, Text.Substring(offset, length));
103 Вызывает Spans.Add(name, span)
104 Возвращает span
```

<a id="sym-11245"></a>

## AddSpan

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 112 · method

```
AddSpan(Group group, string name)
```

AST · строки 112–115

```
114 Возвращает AddSpan(group.Index, group.Length, name)
```

<a id="sym-11246"></a>

## AddSpan

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 121 · method

```
AddSpan(Group group)
```

AST · строки 121–124

```
123 Возвращает AddSpan(group.Index, group.Length, group.Name)
```

<a id="sym-11247"></a>

## TryAddSpan

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 131 · method

```
TryAddSpan(Group group, string name)
```

AST · строки 131–141

```
133 Если group.Success
135   Возвращает AddSpan(group, name)
138 Иначе
139   Возвращает null
```

<a id="sym-11248"></a>

## TryAddSpan

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 147 · method

```
TryAddSpan(Group group)
```

AST · строки 147–157

```
149 Если group.Success
151   Возвращает AddSpan(group)
154 Иначе
155   Возвращает null
```

<a id="sym-11249"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 160 · method

```
ToString()
```

AST · строки 160–163

```
162 Возвращает Text
```

<a id="sym-11250"></a>

## LogSpan

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 178 · method

```
LogSpan(string name, int offset, int length, object? value)
```

Границы Ctags · строки 178–184

```
180 Записывает в _name значение name
181 Записывает в _offset значение offset
182 Записывает в _length значение length
183 Записывает в _value значение value
```

<a id="sym-11251"></a>

## LogLine

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 193 · method

```
LogLine(string message, string? format, Dictionary<string, object>? properties)
```

Границы Ctags · строки 193–198

```
195 Записывает в _message значение message
196 Записывает в _format значение format
197 Записывает в _properties значение properties
```

<a id="sym-11252"></a>

## LogEventBuilder

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 231 · method

```
LogEventBuilder(ILogCursor cursor, int lineCount = 1)
```

Границы Ctags · строки 231–240

```
233 Записывает в Current значение cursor
234 Записывает в Next значение cursor.Rebase(1)
236 Если lineCount > 1
238   Вызывает MoveNext(lineCount - 1)
```

<a id="sym-11253"></a>

## CreateLine

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 246 · method

```
CreateLine()
```

AST · строки 246–269

```
248 Объявляет — int offset = 0;
249 Объявляет — string currentLine = Current.CurrentLine!;
251 Объявляет — string? format = null;
252 Если _spans != null
254   Объявляет — StringBuilder builder = new();
255   Перебор — foreach (LogSpan span in _spans)
257     Если span._offset >= offset
259       Вызывает builder.Append(currentLine, offset, span._offset - offset)
260       Вызывает builder.Append($"{{{span._name}}}")
261       Записывает в offset значение span._offset + span._length
264   Вызывает builder.Append(currentLine, offset, currentLine.Length - offset)
265   Записывает в format значение builder.ToString()
268 Возвращает new LogLine(currentLine, format, _properties)
```

<a id="sym-11254"></a>

## Annotate

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 279 · method

```
Annotate(string name, int offset, int length, object? value = null)
```

AST · строки 279–295

```
281 Объявляет — LogSpan span = new(name, offset, length, value);
283 Обновляет _properties операцией ??= с new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase)
284 Вызывает _properties.Add(name, span)
286 Обновляет _spans операцией ??= с []
287 Цикл — for (int insertIdx = _spans.Count; ; insertIdx--)
289   Если insertIdx == 0 || _spans[insertIdx - 1]._offset < offset
291     Вызывает _spans.Insert(insertIdx, span)
292     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-11255"></a>

## Annotate

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 303 · method

```
Annotate(string name, Group group, object? value = null)
```

AST · строки 303–306

```
305 Вызывает Annotate(name, group.Index, group.Length, value)
```

<a id="sym-11256"></a>

## Annotate

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 313 · method

```
Annotate(Group group, object? value = null)
```

AST · строки 313–316

```
315 Вызывает Annotate(group.Name, group.Index, group.Length, value)
```

<a id="sym-11257"></a>

## TryAnnotate

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 324 · method

```
TryAnnotate(string name, Group group, object? value = null)
```

AST · строки 324–332

```
326 Если group.Success
328   Вызывает Annotate(name, group, value)
329   Возвращает true
331 Возвращает false
```

<a id="sym-11258"></a>

## TryAnnotate

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 339 · method

```
TryAnnotate(Group group, object? value = null)
```

AST · строки 339–347

```
341 Если group.Success
343   Вызывает Annotate(group, value)
344   Возвращает true
346 Возвращает false
```

<a id="sym-11259"></a>

## AddProperty

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 354 · method

```
AddProperty(string name, object value)
```

AST · строки 354–358

```
356 Обновляет _properties операцией ??= с new Dictionary<string, object>(StringComparer.OrdinalIgnoreCase)
357 Вызывает _properties.Add(name, value)
```

<a id="sym-11260"></a>

## GetFirstLine

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 360 · method

```
GetFirstLine()
```

AST · строки 360–370

```
362 Если _lines == null || _lines.Count == 0
364   Возвращает Current.CurrentLine
367 Иначе
368   Возвращает _lines[0]._message
```

<a id="sym-11261"></a>

## IsNextLineAligned

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 376 · method

```
IsNextLineAligned()
```

AST · строки 376–376

```
376 Результат выражения — Next.IsAligned(0, GetFirstLine())
```

<a id="sym-11262"></a>

## IsNextLineHanging

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 382 · method

```
IsNextLineHanging()
```

AST · строки 382–382

```
382 Результат выражения — Next.IsHanging(0, GetFirstLine())
```

<a id="sym-11263"></a>

## MoveNext

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 387 · method

```
MoveNext()
```

AST · строки 387–397

```
389 Обновляет _lines операцией ??= с []
390 Вызывает _lines.Add(CreateLine())
392 Записывает в _spans значение null
393 Записывает в _properties значение null
395 Записывает в Current значение Next
396 Записывает в Next значение Next.Rebase(1)
```

<a id="sym-11264"></a>

## MoveNext

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 403 · method

```
MoveNext(int count)
```

AST · строки 403–409

```
405 Цикл — for (int idx = 0; idx < count; idx++)
407   Вызывает MoveNext()
```

<a id="sym-11265"></a>

## ToArray

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 415 · method

```
ToArray(LogLevel level, EventId eventId)
```

AST · строки 415–437

```
417 Объявляет — DateTime time = DateTime.UtcNow;
419 Объявляет — int numLines = _lines?.Count ?? 0;
420 Объявляет — int numEvents = numLines;
421 Если Current.CurrentLine != null
423   Операция — numEvents++
426 Объявляет — LogEvent[] events = new LogEvent[numEvents];
427 Цикл — for (int idx = 0; idx < numLines; idx++)
429   Записывает в events[idx] значение CreateEvent(time, level, eventId, idx, numEvents, _lines![idx])
431 Если Current.CurrentLine != null
433   Записывает в events[numEvents - 1] значение CreateEvent(time, level, eventId, numEvents - 1, numEvents, CreateLine())
436 Возвращает events
```

<a id="sym-11266"></a>

## CreateEvent

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 439 · method

```
CreateEvent(DateTime time, LogLevel level, EventId eventId, int lineIndex, int lineCount, LogLine line)
```

AST · строки 439–473

```
441 Объявляет — Dictionary<string, object?>? properties = null;
442 Если line._properties != null
444   Записывает в properties значение []
445   Перебор — foreach ((string name, object value) in line._properties)
447     Объявляет — object newValue;
448     Если value is LogSpan span
450       Объявляет — string text = line._message.Substring(span._offset, span._length);
451       Если span._value == null
453         Записывает в newValue значение text
455       Иначе
455         Если span._value is LogValue newLogValue
457           Записывает в newLogValue.Text значение text
458           Записывает в newValue значение newLogValue
461         Иначе
462           Записывает в newValue значение text
466     Иначе
467       Записывает в newValue значение value
469     Записывает в properties[name] значение newValue
472 Возвращает new LogEvent(time, level, eventId, lineIndex, lineCount, line._message, line._format, properties, null)
```

<a id="sym-11267"></a>

## ToMatch

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 483 · method

```
ToMatch(LogEventPriority priority, LogLevel level, EventId eventId, bool isComplete = true)
```

AST · строки 483–486

```
485 Возвращает new LogEventMatch(priority, ToArray(level, eventId), isComplete)
```

<a id="sym-11268"></a>

## ToMatchWithHangingLines

Source/Programs/Shared/EpicGames.Core/Logging/LogEventBuilder.cs, строка 495 · method

```
ToMatchWithHangingLines(LogEventPriority priority, LogLevel level, EventId eventId)
```

AST · строки 495–505

```
498 Объявляет — bool isComplete = Next.Length > 0;
499 Цикл — for (; isComplete && IsNextLineHanging(); isComplete = Next.Length > 0)
501   Вызывает MoveNext()
504 Возвращает new LogEventMatch(priority, ToArray(level, eventId), isComplete)
```

<a id="sym-11269"></a>

## RemoveRelativeDirs

Source/Programs/Shared/EpicGames.Core/Logging/LogEventMarkup.cs, строка 29 · method

```
RemoveRelativeDirs(string path)
```

AST · строки 29–56

```
31 Объявляет — int idx0 = path.IndexOfAny(s_pathChars);
32 Если idx0 != -1
34   Объявляет — int idx1 = path.IndexOfAny(s_pathChars, idx0 + 1);
35   Цикл с условием — while (idx1 != -1)
37     Объявляет — int idx2 = path.IndexOfAny(s_pathChars, idx1 + 1);
38     Если idx2 == -1
40       Выходит из ближайшего цикла или switch — break;
43     Если idx2 == idx1 + 3 && path[idx1 + 1] == '.' && path[idx1 + 2] == '.'
45       Записывает в path значение path.Remove(idx0, idx2 - idx0)
46       Записывает в idx1 значение path.IndexOfAny(s_pathChars, idx0 + 1)
49     Иначе
50       Записывает в idx0 значение idx1
51       Записывает в idx1 значение idx2
55 Возвращает path
```

<a id="sym-11270"></a>

## AnnotateSourceFile

Source/Programs/Shared/EpicGames.Core/Logging/LogEventMarkup.cs, строка 61 · method

```
AnnotateSourceFile(this LogEventBuilder builder, Group group, string? baseDir)
```

AST · строки 61–81

```
63 Объявляет — Dictionary<Utf8String, object?>? properties = null;
64 Если !String.IsNullOrEmpty(baseDir)
66   Объявляет — string file = group.Value;
67   Если !Path.IsPathRooted(file)
69     Защищённый блок — try
71       Объявляет — string combinedPath = RemoveRelativeDirs(Path.Combine(baseDir, file));
72       Записывает в properties значение []
73       Записывает в properties[LogEventPropertyName.File] значение combinedPath
75       Обработчик исключения — catch
80 Вызывает builder.Annotate(group, new LogValue(LogValueType.SourceFile, group.Value, properties))
```

<a id="sym-11271"></a>

## AnnotateAsset

Source/Programs/Shared/EpicGames.Core/Logging/LogEventMarkup.cs, строка 86 · method

```
AnnotateAsset(this LogEventBuilder builder, Group group)
```

AST · строки 86–89

```
88 Вызывает builder.Annotate(group, new LogValue(LogValueType.Asset, group.Value))
```

<a id="sym-11272"></a>

## AnnotateSymbol

Source/Programs/Shared/EpicGames.Core/Logging/LogEventMarkup.cs, строка 94 · method

```
AnnotateSymbol(this LogEventBuilder builder, Group group)
```

AST · строки 94–111

```
96 Объявляет — string identifier = group.Value;
99 Записывает в identifier значение Regex.Replace(identifier, "(?<![^a-zA-Z_])__declspec\\([^\\)]+\\)", "")
102 Записывает в identifier значение Regex.Replace(identifier, "\\(.*$", "")
105 Записывает в identifier значение Regex.Replace(identifier, "^.* ", "")
108 Объявляет — Dictionary<Utf8String, object?> properties = [];
109 Записывает в properties[LogEventPropertyName.Identifier] значение identifier
110 Вызывает builder.Annotate(group, new LogValue(LogValueType.Symbol, "", properties))
```

<a id="sym-11273"></a>

## LogEventMatch

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 84 · method

```
LogEventMatch(LogEventPriority priority, LogEvent logEvent, bool isComplete)
```

Границы Ctags · строки 84–89

```
86 Записывает в Priority значение priority
87 Записывает в Events значение [logEvent]
88 Записывает в IsComplete значение isComplete
```

<a id="sym-11274"></a>

## LogEventMatch

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 94 · method

```
LogEventMatch(LogEventPriority priority, IEnumerable<LogEvent> events, bool isComplete)
```

Границы Ctags · строки 94–99

```
96 Записывает в Priority значение priority
97 Записывает в Events значение [.. events]
98 Записывает в IsComplete значение isComplete
```

<a id="sym-11275"></a>

## Match

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 112 · method

```
Match(ILogCursor cursor)
```

Комментарий исходника

```
<summary>
Attempt to match events from the given input buffer
</summary>
<param name="cursor">The input buffer</param>
<returns>Information about the error that was matched, or null if an error was not matched</returns>
```

<a id="sym-11276"></a>

## GetMatcherName

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 121 · method

```
GetMatcherName()
```

AST · строки 121–121

```
121 Результат выражения — GetType().Name
```

<a id="sym-11277"></a>

## IgnorePatternEntry

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 129 · method

```
IgnorePatternEntry(Regex Pattern, string SourceFile)
```

Границы Ctags с фрагментами · строки 129–140

```
134 Вложенное определение — public static implicit operator Regex(IgnorePatternEntry entry) => entry.Pattern;
139 Вложенное определение — public static implicit operator IgnorePatternEntry(Regex pattern) => new(pattern, "unknown");
```

<a id="sym-11278"></a>

## AddRange

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 150 · method

```
AddRange(this List<IgnorePatternEntry> list, IEnumerable<Regex> patterns)
```

AST · строки 150–156

```
152 Перебор — foreach (Regex regex in patterns)
154   Вызывает list.Add(new IgnorePatternEntry(regex, "unknown"))
```

<a id="sym-11279"></a>

## MatcherToggleRegex

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 279 · method

```
MatcherToggleRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-11279)

<a id="sym-11280"></a>

## LogEventParser

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 286 · method

```
LogEventParser(ILogger logger, List<ILogEventSink>? logEventSinks = null)
```

Границы Ctags · строки 286–295

```
288 Записывает в _logger значение logger
289 Записывает в _buffer значение new LogBuffer(50)
291 Если logEventSinks != null
293   Вызывает _logEventSinks.AddRange(logEventSinks)
```

<a id="sym-11281"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 298 · method

```
Dispose()
```

AST · строки 298–302

```
300 Вызывает Dispose(true)
301 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-11282"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 308 · method

```
Dispose(bool disposing)
```

AST · строки 308–314

```
310 Если disposing
312   Вызывает Flush()
```

<a id="sym-11283"></a>

## AddMatchers

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 320 · method

```
AddMatchers(IEnumerable<ILogEventMatcher> matchers)
```

AST · строки 320–326

```
322 Перебор — foreach (ILogEventMatcher matcher in matchers)
324   Вызывает AddMatcher(matcher)
```

<a id="sym-11284"></a>

## AddMatchersFromAssembly

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 332 · method

```
AddMatchersFromAssembly(Assembly assembly)
```

AST · строки 332–342

```
334 Перебор — foreach (Type type in assembly.GetTypes())
336   Если type.IsClass && typeof(ILogEventMatcher).IsAssignableFrom(type)
338     Объявляет — ILogEventMatcher matcher = (ILogEventMatcher)Activator.CreateInstance(type)!;
339     Вызывает AddMatcher(matcher)
```

<a id="sym-11285"></a>

## ReadIgnorePatternsAsync

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 350 · method

```
ReadIgnorePatternsAsync(DirectoryReference rootDir)
```

AST · строки 350–382

```
352 Объявляет — Stopwatch timer = Stopwatch.StartNew();
354 Объявляет — List<DirectoryReference> baseDirs = [rootDir];
355 Вызывает AddRestrictedDirs(baseDirs, "Restricted")
356 Вызывает AddRestrictedDirs(baseDirs, "Platforms")
358 Объявляет — List<(FileReference, Task)> tasks = [];
359 Перебор — foreach (DirectoryReference baseDir in baseDirs)
361   Объявляет — FileReference ignorePatternFile = FileReference.Combine(baseDir, "Build", "Horde", "IgnorePatterns.txt");
362   Если FileReference.Exists(ignorePatternFile)
364     Вызывает _logger.LogDebug("Reading ignore patterns from {File}...", ignorePatternFile)
365     Вызывает tasks.Add((ignorePatternFile, ReadIgnorePatternsAsync(ignorePatternFile)))
369 Перебор — foreach ((FileReference file, Task task) in tasks)
371   Защищённый блок — try
373     Операция — await task
375     Обработчик исключения — catch (Exception ex)
377       Вызывает _logger.LogError(ex, "Exception reading patterns from {File}: {Message}", file, ex.Message)
381 Вызывает _logger.LogDebug("Took {TimeMs}ms to read ignore patterns", timer.ElapsedMilliseconds)
```

<a id="sym-11286"></a>

## ReadIgnorePatternsAsync

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 389 · method

```
ReadIgnorePatternsAsync(FileReference ignorePatternFile)
```

AST · строки 389–416

```
391 Объявляет — string[] lines = await FileReference.ReadAllLinesAsync(ignorePatternFile);
393 Объявляет — List<IgnorePatternEntry> entries = [];
394 Цикл — for (int idx = 0; idx < lines.Length; idx++)
396   Объявляет — string trimLine = lines[idx].Trim();
397   Если trimLine.Length > 0 && trimLine[0] != '#'
399     Защищённый блок — try
401       Объявляет — Regex regex = new(trimLine, RegexOptions.Compiled, s_ignorePatternTimeout);
402       Вызывает entries.Add(new IgnorePatternEntry(regex, ignorePatternFile.FullName))
404       Обработчик исключения — catch (ArgumentException ex)
406         Вызывает _logger.LogWarning("Invalid regex in {File} line {LineNumber}: {Pattern} ({Message})", ignorePatternFile, idx + 1, trimLine, ex.Message)
412 Под блокировкой — lock (IgnorePatterns)
414   Вызывает IgnorePatterns.AddRange(entries)
```

<a id="sym-11287"></a>

## AddRestrictedDirs

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 418 · method

```
AddRestrictedDirs(List<DirectoryReference> directories, string subFolder)
```

AST · строки 418–429

```
420 Объявляет — int numDirs = directories.Count;
421 Цикл — for (int idx = 0; idx < numDirs; idx++)
423   Объявляет — DirectoryReference subDir = DirectoryReference.Combine(directories[idx], subFolder);
424   Если DirectoryReference.Exists(subDir)
426     Вызывает directories.AddRange(DirectoryReference.EnumerateDirectories(subDir))
```

<a id="sym-11288"></a>

## FindMatchingIgnorePattern

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 431 · method

```
FindMatchingIgnorePattern(List<IgnorePatternEntry> ignorePatterns, string line, ILogger logger)
```

AST · строки 431–449

```
433 Перебор — foreach (IgnorePatternEntry entry in ignorePatterns)
435   Защищённый блок — try
437     Если entry.Pattern.IsMatch(line)
439       Возвращает entry
442     Обработчик исключения — catch (RegexMatchTimeoutException)
444       Вызывает logger.LogWarning("Ignore pattern timed out on line (pattern: {Pattern}): {Line}", entry.Pattern.ToString(), line.Length > 200 ? line[..200] + "..." : line)
448 Возвращает null
```

<a id="sym-11289"></a>

## WriteIgnoredLine

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 458 · method

```
WriteIgnoredLine(string line, IgnorePatternEntry ignoredBy, LogLevel originalLevel)
```

AST · строки 458–474

```
460 Объявляет — LogValue ignoredLineValue = new(LogValueType.IgnoredLine, line, new Dictionary<Utf8String, object?> { [new Utf8String("ignorePatternFile")] = ignoredBy.SourceFile, [new Utf8String("ignorePattern")] = ignoredBy.Pattern.ToString(), [new Utf8String("originalLevel")] = originalLevel.ToString(), });
467 Объявляет — KeyValuePair<string, object?>[] state = [ new(MessageTemplate.FormatPropertyName, "{IgnoredLine}"), new("IgnoredLine", ignoredLineValue), ];
473 Вызывает _logger.Log(LogLevel.Information, KnownLogEvents.None, state, null, (s, _) => line)
```

<a id="sym-11290"></a>

## TryIgnoreStructuredEvent

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 482 · method

```
TryIgnoreStructuredEvent(JsonLogEvent jsonEvent)
```

AST · строки 482–495

```
484 Если jsonEvent.Level >= LogLevel.Warning && IgnorePatterns.Count > 0
486   Объявляет — string message = jsonEvent.GetRenderedMessage().ToString();
487   Объявляет — IgnorePatternEntry? ignoredBy = FindMatchingIgnorePattern(IgnorePatterns, message, _logger);
488   Если ignoredBy != null
490     Вызывает WriteIgnoredLine(message, ignoredBy.Value, jsonEvent.Level)
491     Возвращает true
494 Возвращает false
```

<a id="sym-11291"></a>

## DiscoverIgnorePatternFiles

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 501 · method

```
DiscoverIgnorePatternFiles(DirectoryReference workspaceDir, string enginePath = "Engine")
```

AST · строки 501–554

```
503 Объявляет — HashSet<DirectoryReference> scannedDirs = [];
504 Объявляет — List<DirectoryReference> baseDirs = [];
507 Объявляет — DirectoryReference engineDir = DirectoryReference.Combine(workspaceDir, enginePath);
508 Вызывает scannedDirs.Add(engineDir)
509 Вызывает baseDirs.Add(engineDir)
512 Если DirectoryReference.Exists(workspaceDir)
514   Перебор — foreach (DirectoryReference subDir in DirectoryReference.EnumerateDirectories(workspaceDir))
516     Если scannedDirs.Add(subDir)
518       Вызывает baseDirs.Add(subDir)
524 Объявляет — int count = baseDirs.Count;
525 Цикл — for (int idx = 0; idx < count; idx++)
527   Перебор — foreach (string subFolder in new[] { "Restricted", "Platforms" })
529     Объявляет — DirectoryReference subDir = DirectoryReference.Combine(baseDirs[idx], subFolder);
530     Если DirectoryReference.Exists(subDir)
532       Перебор — foreach (DirectoryReference child in DirectoryReference.EnumerateDirectories(subDir))
534         Если scannedDirs.Add(child)
536           Вызывает baseDirs.Add(child)
544 Объявляет — List<FileReference> files = [];
545 Перебор — foreach (DirectoryReference baseDir in baseDirs)
547   Объявляет — FileReference file = FileReference.Combine(baseDir, "Build", "Horde", "IgnorePatterns.txt");
548   Если FileReference.Exists(file)
550     Вызывает files.Add(file)
553 Возвращает files
```

<a id="sym-11292"></a>

## DiscoverLegacyIgnorePatternFiles

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 560 · method

```
DiscoverLegacyIgnorePatternFiles(DirectoryReference workspaceDir, string enginePath = "Engine")
```

AST · строки 560–577

```
562 Объявляет — DirectoryReference engineDir = DirectoryReference.Combine(workspaceDir, enginePath);
563 Объявляет — List<DirectoryReference> baseDirs = [engineDir];
564 Вызывает AddRestrictedDirs(baseDirs, "Restricted")
565 Вызывает AddRestrictedDirs(baseDirs, "Platforms")
567 Объявляет — List<FileReference> files = [];
568 Перебор — foreach (DirectoryReference baseDir in baseDirs)
570   Объявляет — FileReference file = FileReference.Combine(baseDir, "Build", "Horde", "IgnorePatterns.txt");
571   Если FileReference.Exists(file)
573     Вызывает files.Add(file)
576 Возвращает files
```

<a id="sym-11293"></a>

## ReadIgnorePatternsFromWorkspaceAsync

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 582 · method

```
ReadIgnorePatternsFromWorkspaceAsync(DirectoryReference workspaceDir, string enginePath = "Engine")
```

AST · строки 582–609

```
584 Объявляет — Stopwatch timer = Stopwatch.StartNew();
586 Объявляет — List<FileReference> files = DiscoverIgnorePatternFiles(workspaceDir, enginePath);
588 Объявляет — List<(FileReference, Task)> tasks = [];
589 Перебор — foreach (FileReference file in files)
591   Вызывает _logger.LogDebug("Reading ignore patterns from {File}...", file)
592   Вызывает tasks.Add((file, ReadIgnorePatternsAsync(file)))
595 Перебор — foreach ((FileReference file, Task task) in tasks)
597   Защищённый блок — try
599     Операция — await task
601     Обработчик исключения — catch (Exception ex)
603       Вызывает _logger.LogError(ex, "Exception reading patterns from {File}: {Message}", file, ex.Message)
607 Вызывает _logger.LogDebug("Read {PatternCount} ignore patterns from {FileCount} files in {TimeMs}ms", IgnorePatterns.Count, tasks.Count, timer.ElapsedMilliseconds)
```

<a id="sym-11294"></a>

## ReadIgnorePatternsAsync

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 614 · method

```
ReadIgnorePatternsAsync(IEnumerable<FileReference> additionalFiles)
```

AST · строки 614–641

```
616 Объявляет — List<(FileReference, Task)> tasks = [];
617 Перебор — foreach (FileReference file in additionalFiles)
619   Если FileReference.Exists(file)
621     Вызывает _logger.LogDebug("Reading ignore patterns from {File}...", file)
622     Вызывает tasks.Add((file, ReadIgnorePatternsAsync(file)))
625   Иначе
626     Вызывает _logger.LogWarning("Ignore pattern file not found: {File}", file)
630 Перебор — foreach ((FileReference file, Task task) in tasks)
632   Защищённый блок — try
634     Операция — await task
636     Обработчик исключения — catch (Exception ex)
638       Вызывает _logger.LogError(ex, "Exception reading patterns from {File}: {Message}", file, ex.Message)
```

<a id="sym-11295"></a>

## WriteLine

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 647 · method

```
WriteLine(string line)
```

AST · строки 647–694

```
649 Объявляет — bool invalidJson = false;
651 Если line.Length > 0 && line[0] == '{'
653   Объявляет — int length = line.Length;
654   Цикл с условием — while (length > 0 && Char.IsWhiteSpace(line[length - 1]))
656     Операция — length--
659   Объявляет — byte[] data = Encoding.UTF8.GetBytes(line, 0, length);
660   Защищённый блок — try
662     Объявляет — JsonLogEvent jsonEvent;
663     Если JsonLogEvent.TryParse(data, out jsonEvent)
665       Вызывает ProcessData(true)
667       Если Regex.IsMatch(line, @"\\u003c-- Suspend Log Parsing --\\u003e", RegexOptions.IgnoreCase)
669         Операция — _matchingEnabled--
671       Иначе
671         Если Regex.IsMatch(line, @"\\u003c-- Resume Log Parsing --\\u003e", RegexOptions.IgnoreCase)
673           Операция — _matchingEnabled++
676       Если !TryIgnoreStructuredEvent(jsonEvent)
678         Вызывает _logger.Log(jsonEvent.Level, jsonEvent.EventId, jsonEvent, null, JsonLogEvent.Format)
680       Завершает вызов без значения
683     Записывает в invalidJson значение true
685     Обработчик исключения — catch (Exception ex)
687       Вызывает _logger.LogError(ex, "Exception while parsing log event: {Message}", ex.Message)
691 Вызывает _buffer.AddLine(StringUtils.ParseEscapeCodes(line))
693 Вызывает ProcessData(false, disableMatching: invalidJson)
```

<a id="sym-11296"></a>

## WriteData

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 700 · method

```
WriteData(ReadOnlyMemory<byte> data)
```

AST · строки 700–736

```
702 Объявляет — int baseIdx = 0;
703 Объявляет — int scanIdx = 0;
704 Объявляет — ReadOnlySpan<byte> span = data.Span;
707 Если _partialLine.Length > 0
709   Цикл — for (; scanIdx < span.Length; scanIdx++)
711     Если span[scanIdx] == '\n'
713       Вызывает _partialLine.WriteFixedLengthBytes(span.Slice(baseIdx, scanIdx - baseIdx))
714       Вызывает FlushPartialLine()
715       Записывает в baseIdx значение ++scanIdx
716       Выходит из ближайшего цикла или switch — break;
722 Цикл — for (; scanIdx < span.Length; scanIdx++)
724   Если span[scanIdx] == '\n'
726     Вызывает AddLine(data.Slice(baseIdx, scanIdx - baseIdx))
727     Записывает в baseIdx значение scanIdx + 1
732 Вызывает _partialLine.WriteFixedLengthBytes(span.Slice(baseIdx))
735 Вызывает ProcessData(false)
```

<a id="sym-11297"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 741 · method

```
Flush()
```

AST · строки 741–751

```
744 Если _partialLine.Length > 0
746   Вызывает FlushPartialLine()
750 Вызывает ProcessData(true)
```

<a id="sym-11298"></a>

## AddMatcher

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 756 · method

```
AddMatcher(ILogEventMatcher matcher)
```

AST · строки 756–766

```
758 Если matcher is null
760   Завершает вызов без значения
763 Вызывает _matchers.Add(matcher)
765 Вызывает RecalculateEnabledMatchers()
```

<a id="sym-11299"></a>

## PushToggle

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 771 · method

```
PushToggle(string matcherName, string layerName, bool enabled)
```

AST · строки 771–796

```
773 Если _matcherToggleLayers.Count > 1024
775   Вызывает _logger.LogWarning( "[LogEventParser] Over 1024 log event parser toggle layers have been pushed, no longer processing any more to avoid unbounded memory usage. Most recent toggle: matcher='{MatcherName}', layer='{LayerName}', enabled={Enabled}", matcherName, layerName, enabled)
780   Завершает вызов без значения
784 Вызывает _logger.LogTrace( "[LogEventParser] Most recent toggle: matcher='{MatcherName}', layer='{LayerName}', enabled={Enabled}", matcherName, layerName, enabled)
790 Вызывает _matcherToggleLayers.Push((matcherName, layerName, enabled))
791 Вызывает _matcherNameToEnabled.TryGetValue(matcherName, out int enabledCount)
792 Обновляет enabledCount операцией += с enabled ? 1 : -1
793 Записывает в _matcherNameToEnabled[matcherName] значение enabledCount
795 Вызывает RecalculateEnabledMatchers()
```

<a id="sym-11300"></a>

## PopToggle

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 798 · method

```
PopToggle(string layerName)
```

AST · строки 798–823

```
800 Вызывает _logger.LogTrace("[LogEventParser] Popping most recent toggle: layer='{LayerName}'", layerName)
802 Если _matcherToggleLayers.Count == 0
804   Вызывает _logger.LogWarning("[LogEventParser] Popped empty stack, layer='{LayerName}'", layerName)
805   Завершает вызов без значения
808 Записывает в (string matcherName, string? layerNameFromPop, bool enabled) значение _matcherToggleLayers.Pop()
810 Если layerName.Length != 0 && !String.Equals(layerName, layerNameFromPop, StringComparison.OrdinalIgnoreCase)
812   Вызывает _logger.LogWarning( "[LogEventParser] Given layer '{LayerName}' is not the same as last pushed layer '{LayerNameFromPop}', please check your logic.", layerName, layerNameFromPop)
820 Обновляет _matcherNameToEnabled[matcherName] операцией += с enabled ? -1 : 1
822 Вызывает RecalculateEnabledMatchers()
```

<a id="sym-11301"></a>

## RecalculateEnabledMatchers

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 828 · method

```
RecalculateEnabledMatchers()
```

AST · строки 828–844

```
830 Вызывает _enabledMatchers.Clear()
833 Вызывает _matcherNameToEnabled.TryGetValue("*", out int allCount)
835 Перебор — foreach (ILogEventMatcher matcher in _matchers)
837   Вызывает _matcherNameToEnabled.TryGetValue(matcher.GetMatcherName(), out int enabledCount)
839   Если enabledCount + allCount >= 0
841     Вызывает _enabledMatchers.Add(matcher)
```

<a id="sym-11302"></a>

## AddLine

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 850 · method

```
AddLine(ReadOnlyMemory<byte> data)
```

AST · строки 850–870

```
852 Если data.Length > 0 && data.Span[data.Length - 1] == '\r'
854   Записывает в data значение data.Slice(0, data.Length - 1)
856 Если data.Length > 0 && data.Span[0] == '{'
858   Объявляет — JsonLogEvent jsonEvent;
859   Если JsonLogEvent.TryParse(data, out jsonEvent)
861     Вызывает ProcessData(true)
862     Если !TryIgnoreStructuredEvent(jsonEvent)
864       Вызывает _logger.LogJsonLogEvent(jsonEvent)
866     Завершает вызов без значения
869 Вызывает _buffer.AddLine(StringUtils.ParseEscapeCodes(Encoding.UTF8.GetString(data.Span)))
```

<a id="sym-11303"></a>

## FlushPartialLine

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 875 · method

```
FlushPartialLine()
```

AST · строки 875–879

```
877 Вызывает AddLine(_partialLine.ToByteArray())
878 Вызывает _partialLine.Clear()
```

<a id="sym-11304"></a>

## HandleLogEventParserCommand

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 886 · method

```
HandleLogEventParserCommand(string line)
```

AST · строки 886–911

```
888 Объявляет — Match match = MatcherToggleRegex().Match(line);
889 Если match.Success
891   Объявляет — string action = match.Groups["Action"].Value;
892   Объявляет — string matcherName = match.Groups["MatcherName"].Value;
893   Объявляет — string layerName = match.Groups["LayerName"].Value;
894   Выбор ветви — switch (action.ToUpperInvariant())
895     Операция — { case "RESUME": PushToggle(matcherName, layerName, true); break; case "SUSPEND": PushToggle(matcherName, layerName, false); break; case "POP": PopToggle(layerName); break; }
906   Вызывает _buffer.MoveNext()
907   Возвращает true
910 Возвращает false
```

<a id="sym-11305"></a>

## ProcessData

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 918 · method

```
ProcessData(bool bFlush, bool disableMatching = false)
```

AST · строки 918–1003

```
920 Вызывает _activeTimer.Start()
921 Объявляет — int startLineCount = _buffer.Length;
922 Если ProcessIncomplete(bFlush)
924   Цикл с условием — while (_buffer.Length > 0)
926     Объявляет — string? line = _buffer[0];
927     Если line == null
929       Записывает в line значение ""
931     Иначе
931       Если HandleLogEventParserCommand(line)
933         Переходит к следующей итерации — continue;
935       Иначе
935         Если Regex.IsMatch(line, "<-- Suspend Log Parsing -->", RegexOptions.IgnoreCase)
937           Операция — _matchingEnabled--
939         Иначе
939           Если Regex.IsMatch(line, "<-- Resume Log Parsing -->", RegexOptions.IgnoreCase)
941             Операция — _matchingEnabled++
943           Иначе
943             Если _matchingEnabled >= 0 && !disableMatching
945               Записывает в (ILogEventMatcher? matcher, LogEventMatch? match) значение MatchEvent()
948               Если _buffer.Length < 1024 && !bFlush && (_buffer.NeedMoreData || match is { IsComplete: false })
950                 Если !_buffer.NeedMoreData && FindMatchingIgnorePattern(IgnorePatterns, line, _logger) == null
952                   Вызывает WriteEvents(match!.Events)
953                   Вызывает Debug.Assert(matcher != null)
954                   Записывает в _incompleteMatcher значение matcher
955                   Записывает в _incompleteEventCount значение match.Events.Count
957                 Выходит из ближайшего цикла или switch — break;
963               Если match != null
965                 Объявляет — IgnorePatternEntry? ignoredBy = FindMatchingIgnorePattern(IgnorePatterns, line, _logger);
966                 Если ignoredBy == null
968                   Вызывает WriteEvents(match.Events)
969                   Вызывает _buffer.Advance(match.Events.Count)
970                   Переходит к следующей итерации — continue;
973                 Вызывает WriteIgnoredLine(line, ignoredBy.Value, match.Events[0].Level)
974                 Вызывает _buffer.MoveNext()
975                 Переходит к следующей итерации — continue;
979     Вызывает _logger.Log(LogLevel.Information, KnownLogEvents.None, line, null, (state, exception) => state)
980     Вызывает _buffer.MoveNext()
983 Обновляет _linesParsed операцией += с startLineCount - _buffer.Length
984 Вызывает _activeTimer.Stop()
986 Объявляет — const double UpdateIntervalSeconds = 30.0;
987 Объявляет — double elapsedSeconds = _timer.Elapsed.TotalSeconds;
988 Если elapsedSeconds > UpdateIntervalSeconds
990   Объявляет — const double WarnPct = 0.5;
991   Объявляет — double activeSeconds = _activeTimer.Elapsed.TotalSeconds;
992   Объявляет — double activePct = activeSeconds / elapsedSeconds;
994   Если activePct > WarnPct
996     Вызывает _logger.LogInformation(KnownLogEvents.Systemic_LogParserBottleneck, "EpicGames.Core.LogEventParser is taking a significant amount of CPU time: {Active:n1}s/{Total:n1}s ({Pct:n1}%). Processed {NumLines} lines in last {Interval} seconds ({NumLinesInBuffer} in buffer).", activeSeconds, elapsedSeconds, activePct * 100.0, _linesParsed, UpdateIntervalSeconds, _buffer.Length)
999   Вызывает _activeTimer.Reset()
1000   Вызывает _timer.Restart()
1001   Записывает в _linesParsed значение 0
```

<a id="sym-11306"></a>

## ProcessIncomplete

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 1010 · method

```
ProcessIncomplete(bool bFlush)
```

AST · строки 1010–1031

```
1012 Если _incompleteMatcher != null
1014   Объявляет — LogEventMatch match = _incompleteMatcher.Match(_buffer)!;
1015   Вызывает Debug.Assert(match.Events.Count >= _incompleteEventCount)
1016   Вызывает WriteEvents(match.Events.Skip(_incompleteEventCount))
1019   Если _buffer.Length < 1024 && !bFlush && !match.IsComplete
1021     Записывает в _incompleteEventCount значение match.Events.Count
1022     Возвращает false
1025   Записывает в _incompleteMatcher значение null
1026   Записывает в _incompleteEventCount значение 0
1027   Вызывает _buffer.Advance(match.Events.Count)
1030 Возвращает true
```

<a id="sym-11307"></a>

## MatchEvent

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 1037 · method

```
MatchEvent()
```

AST · строки 1037–1058

```
1039 Объявляет — ILogEventMatcher? currentMatcher = null;
1040 Объявляет — LogEventMatch? currentMatch = null;
1041 Перебор — foreach (ILogEventMatcher matcher in _enabledMatchers)
1043   Защищённый блок — try
1045     Объявляет — LogEventMatch? match = matcher.Match(_buffer);
1046     Если match != null && (currentMatch == null || match.Priority > currentMatch.Priority)
1048       Записывает в currentMatcher значение matcher
1049       Записывает в currentMatch значение match
1052     Обработчик исключения — catch (Exception ex)
1054       Вызывает _logger.LogWarning(KnownLogEvents.Systemic_LogEventMatcher, ex, "Exception while parsing log events with {Type}. Buffer size {Length}.", matcher.GetType().Name, _buffer.Length)
1057 Возвращает (currentMatcher, currentMatch)
```

<a id="sym-11308"></a>

## WriteEvents

Source/Programs/Shared/EpicGames.Core/Logging/LogEventParser.cs, строка 1064 · method

```
WriteEvents(IEnumerable<LogEvent> logEvents)
```

AST · строки 1064–1074

```
1066 Перебор — foreach (LogEvent logEvent in logEvents)
1068   Вызывает _logger.Log(logEvent.Level, logEvent.Id, logEvent, null, (state, exception) => state.ToString())
1069   Перебор — foreach (ILogEventSink logEventSink in _logEventSinks)
1071     Вызывает logEventSink.ProcessEvent(logEvent)
```

<a id="sym-11309"></a>

## Push

Source/Programs/Shared/EpicGames.Core/Logging/LogIndent.cs, строка 42 · method

```
Push(string indent)
```

AST · строки 42–50

```
44 Объявляет — State? prevState = s_currentState.Value;
45 Если prevState != null
47   Записывает в indent значение prevState.Indent + indent
49 Записывает в s_currentState.Value значение new State(prevState, indent)
```

<a id="sym-11310"></a>

## Pop

Source/Programs/Shared/EpicGames.Core/Logging/LogIndent.cs, строка 55 · method

```
Pop()
```

AST · строки 55–58

```
57 Записывает в s_currentState.Value значение s_currentState.Value!.PrevState
```

<a id="sym-11311"></a>

## LogIndentScope

Source/Programs/Shared/EpicGames.Core/Logging/LogIndentScope.cs, строка 21 · method

```
LogIndentScope(string indent)
```

Границы Ctags · строки 21–24

```
23 Вызывает LogIndent.Push(indent)
```

<a id="sym-11312"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/LogIndentScope.cs, строка 29 · method

```
Dispose()
```

AST · строки 29–36

```
31 Если !_disposed
33   Вызывает LogIndent.Pop()
34   Записывает в _disposed значение true
```

<a id="sym-11313"></a>

## LogStatusScope

Source/Programs/Shared/EpicGames.Core/Logging/LogStatusScope.cs, строка 22 · method

```
LogStatusScope(string message)
```

Границы Ctags · строки 22–26

```
24 Записывает в _message значение message
25 Вызывает Log.PushStatus(message)
```

<a id="sym-11314"></a>

## LogStatusScope

Source/Programs/Shared/EpicGames.Core/Logging/LogStatusScope.cs, строка 33 · method

```
LogStatusScope(string format, params object[] args)
```

Границы Ctags · строки 33–36

```
35 Пустое тело функции.
```

<a id="sym-11315"></a>

## SetMessage

Source/Programs/Shared/EpicGames.Core/Logging/LogStatusScope.cs, строка 42 · method

```
SetMessage(string message)
```

AST · строки 42–46

```
44 Записывает в _message значение message
45 Вызывает Log.UpdateStatus(message)
```

<a id="sym-11316"></a>

## SetMessage

Source/Programs/Shared/EpicGames.Core/Logging/LogStatusScope.cs, строка 53 · method

```
SetMessage(string format, params object[] args)
```

AST · строки 53–56

```
55 Вызывает SetMessage(String.Format(format, args))
```

<a id="sym-11317"></a>

## SetProgress

Source/Programs/Shared/EpicGames.Core/Logging/LogStatusScope.cs, строка 62 · method

```
SetProgress(string progress)
```

AST · строки 62–68

```
64 Объявляет — StringBuilder fullMessage = new(_message);
65 Вызывает fullMessage.Append(' ')
66 Вызывает fullMessage.Append(progress)
67 Вызывает Log.UpdateStatus(fullMessage.ToString())
```

<a id="sym-11318"></a>

## SetProgress

Source/Programs/Shared/EpicGames.Core/Logging/LogStatusScope.cs, строка 75 · method

```
SetProgress(string format, params object[] args)
```

AST · строки 75–81

```
77 Объявляет — StringBuilder fullMessage = new(_message);
78 Вызывает fullMessage.Append(' ')
79 Вызывает fullMessage.AppendFormat(format, args)
80 Вызывает Log.UpdateStatus(fullMessage.ToString())
```

<a id="sym-11319"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Logging/LogStatusScope.cs, строка 86 · method

```
Dispose()
```

AST · строки 86–93

```
88 Если _message != null
90   Вызывает Log.PopStatus()
91   Записывает в _message значение null!
```

<a id="sym-11320"></a>

## LogValueTypeAttribute

Source/Programs/Shared/EpicGames.Core/Logging/LogValue.cs, строка 48 · method

```
LogValueTypeAttribute(string? name = null)
```

AST файла · строки 48–48

```
48 Результат выражения — Name = name
```

<a id="sym-11321"></a>

## LogValue

Source/Programs/Shared/EpicGames.Core/Logging/LogValue.cs, строка 77 · method

```
LogValue(Utf8String type, string text, Dictionary<Utf8String, object?>? properties = null)
```

Границы Ctags · строки 77–82

```
79 Записывает в Type значение type
80 Записывает в Text значение text
81 Записывает в Properties значение properties
```

<a id="sym-11322"></a>

## SourceFile

Source/Programs/Shared/EpicGames.Core/Logging/LogValue.cs, строка 89 · method

```
SourceFile(FileReference file, string text)
```

AST · строки 89–92

```
91 Возвращает new LogValue(LogValueType.SourceFile, text, new Dictionary<Utf8String, object?> { [LogEventPropertyName.File] = file.FullName })
```

<a id="sym-11323"></a>

## Link

Source/Programs/Shared/EpicGames.Core/Logging/LogValue.cs, строка 98 · method

```
Link(Uri target)
```

AST · строки 98–101

```
100 Возвращает Link(target, target.ToString())
```

<a id="sym-11324"></a>

## Link

Source/Programs/Shared/EpicGames.Core/Logging/LogValue.cs, строка 108 · method

```
Link(Uri target, string text)
```

AST · строки 108–111

```
110 Возвращает new LogValue(LogValueType.Link, text, new Dictionary<Utf8String, object?> { [LogEventPropertyName.Target] = target.ToString() })
```

<a id="sym-11325"></a>

## FromObject

Source/Programs/Shared/EpicGames.Core/Logging/LogValue.cs, строка 127 · method

```
FromObject(Utf8String type, string text, object obj)
```

AST · строки 127–143

```
129 Объявляет — Type objType = obj.GetType();
131 Объявляет — Dictionary<Utf8String, object?>? properties = null;
132 Перебор — foreach (PropertyInfo propertyInfo in objType.GetProperties())
134   Если propertyInfo.GetCustomAttribute<JsonIgnoreAttribute>() == null
136     Объявляет — string name = propertyInfo.GetCustomAttribute<JsonPropertyNameAttribute>()?.Name ?? propertyInfo.Name;
137     Обновляет properties операцией ??= с []
138     Записывает в properties[new Utf8String(name)] значение propertyInfo.GetValue(obj)!
142 Возвращает new LogValue(type, text, properties)
```

<a id="sym-11326"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Logging/LogValue.cs, строка 146 · method

```
ToString()
```

AST · строки 146–149

```
148 Возвращает Text
```

<a id="sym-11327"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 25 · method

```
Format(object value, Utf8JsonWriter writer)
```

Комментарий исходника

```
<summary>
Format an object to a JSON output stream
</summary>
<param name="value"></param>
<param name="writer"></param>
```

<a id="sym-11328"></a>

## LogValueFormatterAttribute

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 43 · method

```
LogValueFormatterAttribute(Type type)
```

Границы Ctags · строки 43–46

```
45 Записывает в Type значение type
```

<a id="sym-11329"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 56 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 56–56

```
56 Результат выражения — writer.WriteBooleanValue((bool)value)
```

<a id="sym-11330"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 61 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 61–61

```
61 Результат выражения — writer.WriteNumberValue((int)value)
```

<a id="sym-11331"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 66 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 66–66

```
66 Результат выражения — writer.WriteNumberValue((uint)value)
```

<a id="sym-11332"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 71 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 71–71

```
71 Результат выражения — writer.WriteNumberValue((long)value)
```

<a id="sym-11333"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 76 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 76–76

```
76 Результат выражения — writer.WriteNumberValue((ulong)value)
```

<a id="sym-11334"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 81 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 81–81

```
81 Результат выражения — writer.WriteNumberValue((float)value)
```

<a id="sym-11335"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 86 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 86–86

```
86 Результат выражения — writer.WriteNumberValue((double)value)
```

<a id="sym-11336"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 91 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 91–91

```
91 Результат выражения — writer.WriteStringValue(value.ToString())
```

<a id="sym-11337"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 96 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 96–101

```
98 Вызывает writer.WriteStartArray()
99 Вызывает Format((Activity)value, writer)
100 Вызывает writer.WriteEndArray()
```

<a id="sym-11338"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 103 · method

```
Format(Activity activity, Utf8JsonWriter writer)
```

AST · строки 103–122

```
105 Если activity.Parent != null
107   Вызывает Format(activity.Parent, writer)
110 Вызывает writer.WriteStartObject()
111 Вызывает writer.WriteString("name", activity.OperationName)
112 Если activity.Tags.Any()
114   Вызывает writer.WriteStartObject("tags")
115   Перебор — foreach (KeyValuePair<string, string?> pair in activity.Tags)
117     Вызывает writer.WriteString(pair.Key, pair.Value)
119   Вызывает writer.WriteEndObject()
121 Вызывает writer.WriteEndObject()
```

<a id="sym-11339"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 131 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 131–139

```
133 Вызывает writer.WriteStartArray()
134 Перебор — foreach (object element in (IEnumerable)value)
136   Вызывает _elementFormatter.Format(element, writer)
138 Вызывает writer.WriteEndArray()
```

<a id="sym-11340"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 144 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 144–159

```
146 Объявляет — LogValue logValue = (LogValue)value;
147 Вызывает writer.WriteStartObject()
148 Вызывает writer.WriteString(LogEventPropertyName.Type, logValue.Type)
149 Вызывает writer.WriteString(LogEventPropertyName.Text, logValue.Text)
150 Если logValue.Properties != null
152   Перебор — foreach (KeyValuePair<Utf8String, object?> pair in logValue.Properties)
154     Вызывает writer.WritePropertyName(pair.Key)
155     Вызывает WritePropertyValue(pair.Value, writer)
158 Вызывает writer.WriteEndObject()
```

<a id="sym-11341"></a>

## AnnotateTypeFormatter

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 223 · method

```
AnnotateTypeFormatter(string type)
```

AST файла · строки 223–223

```
223 Результат выражения — _type = new Utf8String(type)
```

<a id="sym-11342"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 225 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 225–231

```
227 Вызывает writer.WriteStartObject()
228 Вызывает writer.WriteString(LogEventPropertyName.Type, _type)
229 Вызывает writer.WriteString(LogEventPropertyName.Text, value.ToString())
230 Вызывает writer.WriteEndObject()
```

<a id="sym-11343"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 236 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 236–246

```
238 Объявляет — Dictionary<string, object> dictionary = (Dictionary<string, object>)value;
239 Вызывает writer.WriteStartObject()
240 Перебор — foreach (KeyValuePair<string, object> kvp in dictionary)
242   Вызывает writer.WritePropertyName(kvp.Key)
243   Вызывает Format(kvp.Value, writer)
245 Вызывает writer.WriteEndObject()
```

<a id="sym-11344"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 251 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 251–261

```
253 Объявляет — Dictionary<Utf8String, object> dictionary = (Dictionary<Utf8String, object>)value;
254 Вызывает writer.WriteStartObject()
255 Перебор — foreach (KeyValuePair<Utf8String, object> kvp in dictionary)
257   Вызывает writer.WritePropertyName(kvp.Key)
258   Вызывает LogValueFormatter.Format(kvp.Value, writer)
260 Вызывает writer.WriteEndObject()
```

<a id="sym-11345"></a>

## Format

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 266 · method

```
Format(object value, Utf8JsonWriter writer)
```

AST · строки 266–273

```
268 Объявляет — FileReference file = (FileReference)value;
269 Вызывает writer.WriteStartObject()
270 Вызывает writer.WriteString(LogEventPropertyName.Type, (file.HasExtension(".uasset") || file.HasExtension(".umap")) ? LogValueType.Asset : LogValueType.SourceFile)
271 Вызывает writer.WriteString(LogEventPropertyName.Text, file.FullName)
272 Вызывает writer.WriteEndObject()
```

<a id="sym-11346"></a>

## GetDefaultFormatters

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 280 · method

```
GetDefaultFormatters()
```

AST · строки 280–297

```
282 Объявляет — ConcurrentDictionary<Type, ILogValueFormatter> formatters = new();
283 Вызывает formatters.TryAdd(typeof(bool), new BoolFormatter())
284 Вызывает formatters.TryAdd(typeof(int), new Int32Formatter())
285 Вызывает formatters.TryAdd(typeof(uint), new UInt32Formatter())
286 Вызывает formatters.TryAdd(typeof(long), new Int64Formatter())
287 Вызывает formatters.TryAdd(typeof(ulong), new UInt64Formatter())
288 Вызывает formatters.TryAdd(typeof(float), new FloatFormatter())
289 Вызывает formatters.TryAdd(typeof(double), new DoubleFormatter())
290 Вызывает formatters.TryAdd(typeof(string), s_stringFormatter)
291 Вызывает formatters.TryAdd(typeof(Dictionary<string, object>), new DictionaryFormatter())
292 Вызывает formatters.TryAdd(typeof(Dictionary<Utf8String, object>), new Utf8DictionaryFormatter())
293 Вызывает formatters.TryAdd(typeof(LogValue), new StructuredLogValueFormatter())
294 Вызывает formatters.TryAdd(typeof(FileReference), new FileReferenceFormatter())
295 Вызывает formatters.TryAdd(typeof(Activity), new ActivityFormatter())
296 Возвращает formatters
```

<a id="sym-11347"></a>

## WriteTypedValue

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 305 · method

```
WriteTypedValue(Utf8JsonWriter writer, string type, string text)
```

AST · строки 305–311

```
307 Вызывает writer.WriteStartObject()
308 Вызывает writer.WriteString(LogEventPropertyName.Type, type)
309 Вызывает writer.WriteString(LogEventPropertyName.Text, text)
310 Вызывает writer.WriteEndObject()
```

<a id="sym-11348"></a>

## RegisterFormatter

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 318 · method

```
RegisterFormatter(Type type, ILogValueFormatter formatter)
```

AST · строки 318–321

```
320 Вызывает s_formatters.TryAdd(type, formatter)
```

<a id="sym-11349"></a>

## RegisterTypeAnnotation

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 327 · method

```
RegisterTypeAnnotation(string type)
```

AST · строки 327–330

```
329 Вызывает s_formatters.TryAdd(typeof(T), new AnnotateTypeFormatter(type))
```

<a id="sym-11350"></a>

## GetFormatter

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 337 · method

```
GetFormatter(Type type)
```

AST · строки 337–353

```
339 Цикл — for (; ; )
341   Объявляет — ILogValueFormatter? formatter;
342   Если s_formatters.TryGetValue(type, out formatter)
344     Возвращает formatter
347   Записывает в formatter значение GetFormatterUncached(type)
348   Если s_formatters.TryAdd(type, formatter)
350     Возвращает formatter
```

<a id="sym-11351"></a>

## GetFormatterUncached

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 355 · method

```
GetFormatterUncached(Type type)
```

AST · строки 355–375

```
357 Объявляет — LogValueFormatterAttribute? formatterAttribute = type.GetCustomAttribute<LogValueFormatterAttribute>();
358 Если formatterAttribute != null
360   Возвращает (ILogValueFormatter)Activator.CreateInstance(formatterAttribute.Type)!
363 Объявляет — LogValueTypeAttribute? typeAttribute = type.GetCustomAttribute<LogValueTypeAttribute>();
364 Если typeAttribute != null
366   Возвращает new AnnotateTypeFormatter(typeAttribute.Name ?? type.Name)
369 Если TryGetEnumerableType(type, out Type? elementType)
371   Возвращает new EnumerableFormatter(GetFormatter(elementType))
374 Возвращает s_stringFormatter
```

<a id="sym-11352"></a>

## TryGetEnumerableType

Source/Programs/Shared/EpicGames.Core/Logging/LogValueFormatter.cs, строка 377 · method

```
TryGetEnumerableType(Type type, [NotNullWhen(true)] out Type? elementType)
```

AST · строки 377–390

```
379 Перебор — foreach (Type interfaceType in type.GetInterfaces())
381   Если interfaceType.IsGenericType && interfaceType.GetGenericTypeDefinition() == typeof(IEnumerable<>)
383     Записывает в elementType значение interfaceType.GetGenericArguments()[0]
384     Возвращает true
388 Записывает в elementType значение null
389 Возвращает false
```

<a id="sym-11353"></a>

## Render

Source/Programs/Shared/EpicGames.Core/Logging/MessageTemplate.cs, строка 27 · method

```
Render(string format, IEnumerable<KeyValuePair<string, object?>>? properties)
```

AST · строки 27–32

```
29 Объявляет — StringBuilder result = new();
30 Вызывает Render(format, properties, result)
31 Возвращает result.ToString()
```

<a id="sym-11354"></a>

## Render

Source/Programs/Shared/EpicGames.Core/Logging/MessageTemplate.cs, строка 40 · method

```
Render(string format, IEnumerable<KeyValuePair<string, object?>>? properties, StringBuilder result)
```

AST · строки 40–121

```
42 Объявляет — int nextOffset = 0;
44 Объявляет — List<(int, int)>? names = ParsePropertyNames(format);
45 Если names != null && properties != null
47   Перебор — foreach ((int offset, int length) in names)
49     Объявляет — ReadOnlySpan<char> argument = format.AsSpan(offset, length);
51     Объявляет — string? formatSpecifier = null;
54     Объявляет — int formatSpecifierIdx = argument.IndexOf(':');
55     Если formatSpecifierIdx != -1
57       Записывает в formatSpecifier значение argument.Slice(formatSpecifierIdx + 1).ToString()
58       Записывает в argument значение argument.Slice(0, formatSpecifierIdx)
62     Объявляет — int alignment = 0;
64     Объявляет — int alignmentIdx = argument.IndexOf(',');
65     Если alignmentIdx != -1 && Int32.TryParse(argument.Slice(alignmentIdx + 1), NumberStyles.Integer | NumberStyles.AllowLeadingSign, null, out alignment)
67       Записывает в argument значение argument.Slice(0, alignmentIdx)
71     Объявляет — object? value;
72     Если TryGetPropertyValue(argument, properties, out value)
75       Объявляет — int startOffset = offset - 1;
76       Если format[startOffset] == '@' || format[startOffset] == '$'
78         Операция — startOffset--
80       Вызывает Unescape(format.AsSpan(nextOffset, startOffset - nextOffset), result)
83       Объявляет — string? rendered;
84       Если format[offset] == '@'
86         Записывает в rendered значение JsonSerializer.Serialize(value, value?.GetType() ?? typeof(object), new JsonSerializerOptions { PropertyNamingPolicy = JsonNamingPolicy.CamelCase })
88       Иначе
88         Если formatSpecifier != null && value is IFormattable formattable
90           Записывает в rendered значение formattable.ToString(formatSpecifier, null)
93         Иначе
94           Записывает в rendered значение value?.ToString() ?? "null"
98       Объявляет — int leftPad = Math.Max(alignment - rendered.Length, 0);
99       Если leftPad > 0
101         Вызывает result.Append(' ', leftPad)
105       Вызывает result.Append(rendered)
108       Объявляет — int rightPad = Math.Max(-alignment - rendered.Length, 0);
109       Если rightPad > 0
111         Вызывает result.Append(' ', rightPad)
115       Записывает в nextOffset значение offset + length + 1
120 Вызывает Unescape(format.AsSpan(nextOffset, format.Length - nextOffset), result)
```

<a id="sym-11355"></a>

## Escape

Source/Programs/Shared/EpicGames.Core/Logging/MessageTemplate.cs, строка 128 · method

```
Escape(string text)
```

AST · строки 128–133

```
130 Объявляет — StringBuilder result = new();
131 Вызывает Escape(text, result)
132 Возвращает result.ToString()
```

<a id="sym-11356"></a>

## Escape

Source/Programs/Shared/EpicGames.Core/Logging/MessageTemplate.cs, строка 140 · method

```
Escape(ReadOnlySpan<char> text, StringBuilder result)
```

AST · строки 140–150

```
142 Перебор — foreach (char character in text)
144   Вызывает result.Append(character)
145   Если character == '{' || character == '}'
147     Вызывает result.Append(character)
```

<a id="sym-11357"></a>

## Unescape

Source/Programs/Shared/EpicGames.Core/Logging/MessageTemplate.cs, строка 157 · method

```
Unescape(string text)
```

AST · строки 157–162

```
159 Объявляет — StringBuilder result = new();
160 Вызывает Unescape(text.AsSpan(), result)
161 Возвращает result.ToString()
```

<a id="sym-11358"></a>

## Unescape

Source/Programs/Shared/EpicGames.Core/Logging/MessageTemplate.cs, строка 169 · method

```
Unescape(ReadOnlySpan<char> text, StringBuilder result)
```

AST · строки 169–180

```
171 Объявляет — char lastChar = '\0';
172 Перебор — foreach (char character in text)
174   Если (character != '{' && character != '}') || character != lastChar
176     Вызывает result.Append(character)
178   Записывает в lastChar значение character
```

<a id="sym-11359"></a>

## ParsePropertyNames

Source/Programs/Shared/EpicGames.Core/Logging/MessageTemplate.cs, строка 187 · method

```
ParsePropertyNames(string format)
```

AST · строки 187–214

```
189 Объявляет — List<(int, int)>? names = null;
190 Цикл — for (int idx = 0; idx < format.Length - 1; idx++)
192   Если format[idx] == '{'
194     Если format[idx + 1] == '{'
196       Операция — idx++
199     Иначе
200       Объявляет — int startIdx = idx + 1;
202       Записывает в idx значение format.IndexOf('}', startIdx)
203       Если idx == -1
205         Выходит из ближайшего цикла или switch — break;
207       Обновляет names операцией ??= с []
209       Вызывает names.Add((startIdx, idx - startIdx))
213 Возвращает names
```

<a id="sym-11360"></a>

## ParsePropertyValues

Source/Programs/Shared/EpicGames.Core/Logging/MessageTemplate.cs, строка 223 · method

```
ParsePropertyValues(string format, object[] args, Dictionary<string, object?> properties)
```

AST · строки 223–256

```
225 Объявляет — List<(int, int)>? offsets = ParsePropertyNames(format);
226 Если offsets != null
228   Цикл — for (int idx = 0; idx < offsets.Count; idx++)
230     Объявляет — string name = format.Substring(offsets[idx].Item1, offsets[idx].Item2);
233     Объявляет — int specifierIdx = name.IndexOf(':', 0);
234     Если specifierIdx != -1
236       Записывает в name значение name.Substring(0, specifierIdx)
239     Объявляет — int number;
240     Если Int32.TryParse(name, out number)
242       Если number >= 0 && number < args.Length
244         Записывает в properties[name] значение args[number]
248     Иначе
249       Если idx < args.Length
251         Записывает в properties[name] значение args[idx]
```

<a id="sym-11361"></a>

## TryGetPropertyValue

Source/Programs/Shared/EpicGames.Core/Logging/MessageTemplate.cs, строка 265 · method

```
TryGetPropertyValue(ReadOnlySpan<char> name, IEnumerable<KeyValuePair<string, object?>> properties, out object? value)
```

AST · строки 265–295

```
267 Объявляет — int number;
268 Если Int32.TryParse(name, NumberStyles.Integer, null, out number)
270   Перебор — foreach (KeyValuePair<string, object?> property in properties)
272     Если number == 0
274       Записывает в value значение property.Value
275       Возвращает true
277     Операция — number--
281 Иначе
282   Перебор — foreach (KeyValuePair<string, object?> property in properties)
284     Объявляет — ReadOnlySpan<char> parameterName = property.Key.AsSpan();
285     Если name.Equals(parameterName, StringComparison.Ordinal)
287       Записывает в value значение property.Value
288       Возвращает true
293 Записывает в value значение null
294 Возвращает false
```

<a id="sym-11362"></a>

## PrefixLogger

Source/Programs/Shared/EpicGames.Core/Logging/PrefixLogger.cs, строка 22 · method

```
PrefixLogger(string prefix, ILogger inner)
```

Границы Ctags · строки 22–26

```
24 Записывает в _prefix значение prefix
25 Записывает в _inner значение inner
```

<a id="sym-11363"></a>

## Log

Source/Programs/Shared/EpicGames.Core/Logging/PrefixLogger.cs, строка 35 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 35–51

```
37 Если state is IEnumerable<KeyValuePair<string, object>> enumerable
39   Объявляет — List<KeyValuePair<string, object>> copy = [.. enumerable];
41   Объявляет — int idx = copy.FindIndex(x => x.Key.Equals("{OriginalFormat}", StringComparison.OrdinalIgnoreCase));
42   Если idx != -1 && copy[idx].Value is string format
44     Записывает в copy[idx] значение new KeyValuePair<string, object>(copy[idx].Key, "{_tag} " + format)
45     Вызывает copy.Add(new KeyValuePair<string, object>("_tag", _prefix))
46     Вызывает _inner.Log(logLevel, eventId, copy, exception, (s, e) => $"{_prefix} {formatter(state, exception)}")
47     Завершает вызов без значения
50 Вызывает _inner.Log(logLevel, eventId, state, exception, formatter)
```

<a id="sym-11364"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Core/Logging/StartupTraceListener.cs, строка 19 · method

```
CopyTo(TraceListener other)
```

AST · строки 19–25

```
21 Перебор — foreach (string line in _buffer.ToString().Split("\n"))
23   Вызывает other.WriteLine(line)
```

<a id="sym-11365"></a>

## Write

Source/Programs/Shared/EpicGames.Core/Logging/StartupTraceListener.cs, строка 31 · method

```
Write(string? message)
```

AST · строки 31–38

```
33 Если NeedIndent
35   Вызывает WriteIndent()
37 Вызывает _buffer.Append(message)
```

<a id="sym-11366"></a>

## WriteLine

Source/Programs/Shared/EpicGames.Core/Logging/StartupTraceListener.cs, строка 44 · method

```
WriteLine(string? message)
```

AST · строки 44–48

```
46 Вызывает Write(message)
47 Вызывает _buffer.Append('\n')
```

<a id="sym-11367"></a>

## CreateJobObject

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 96 · method

```
CreateJobObject(IntPtr securityAttributes, IntPtr name)
```

Явное объявление · строки 96–96

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11368"></a>

## SetInformationJobObject

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 102 · method

```
SetInformationJobObject(SafeFileHandle hJob, int jobObjectInfoClass, IntPtr lpJobObjectInfo, int cbJobObjectInfoLength)
```

Явное объявление · строки 102–102

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11369"></a>

## QueryInformationJobObject

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 105 · method

```
QueryInformationJobObject(SafeFileHandle hJob, int JobObjectInformationClass, out JOBOBJECT_BASIC_ACCOUNTING_INFORMATION lpJobObjectInformation, int cbJobObjectInformationLength, out int lpReturnLength)
```

Явное объявление · строки 105–105

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11370"></a>

## QueryInformationJobObject

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 108 · method

```
QueryInformationJobObject(SafeFileHandle hJob, int JobObjectInformationClass, out JOBOBJECT_EXTENDED_LIMIT_INFORMATION lpJobObjectInformation, int cbJobObjectInformationLength, out int lpReturnLength)
```

Явное объявление · строки 108–108

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11371"></a>

## IsProcessInJob

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 114 · method

```
IsProcessInJob(IntPtr hProcess, IntPtr hJob, out bool result)
```

Явное объявление · строки 114–114

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11372"></a>

## GetCurrentProcess

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 117 · method

```
GetCurrentProcess()
```

Явное объявление · строки 117–117

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11373"></a>

## ManagedProcessGroup

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 139 · method

```
ManagedProcessGroup(bool bKillOnJobClose = true)
```

Границы Ctags · строки 139–167

```
141 Если SupportsJobObjects
144   Записывает в JobHandle значение CreateJobObject(IntPtr.Zero, IntPtr.Zero)
145   Если JobHandle == null
147     Выбрасывает исключение — throw new Win32Exception();
151   Объявляет — JOBOBJECT_EXTENDED_LIMIT_INFORMATION limitInformation = new();
152   Записывает в limitInformation.BasicLimitInformation.LimitFlags значение JOB_OBJECT_LIMIT_BREAKAWAY_OK
153   Если bKillOnJobClose
155     Обновляет limitInformation.BasicLimitInformation.LimitFlags операцией |= с JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE
158   Объявляет — int length = Marshal.SizeOf(typeof(JOBOBJECT_EXTENDED_LIMIT_INFORMATION));
159   Объявляет — IntPtr limitInformationPtr = Marshal.AllocHGlobal(length);
160   Вызывает Marshal.StructureToPtr(limitInformation, limitInformationPtr, false)
162   Если SetInformationJobObject(JobHandle, JobObjectExtendedLimitInformation, limitInformationPtr, length) == 0
164     Выбрасывает исключение — throw new Win32Exception();
```

<a id="sym-11374"></a>

## AddProcess

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 179 · method

```
AddProcess(IntPtr processHandle)
```

AST · строки 179–194

```
181 Если SupportsJobObjects && AssignProcessToJobObject(JobHandle, processHandle) == 0
184   Объявляет — int originalError = Marshal.GetLastWin32Error();
186   Объявляет — bool bProcessInJob;
187   Вызывает IsProcessInJob(GetCurrentProcess(), IntPtr.Zero, out bProcessInJob)
189   Если !bProcessInJob
191     Выбрасывает исключение — throw new Win32ExceptionWithCode(originalError, "Unable to assign process to job object");
```

<a id="sym-11375"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 223 · method

```
Dispose()
```

AST · строки 223–227

```
225 Вызывает JobHandle?.Dispose()
226 Записывает в JobHandle значение null
```

<a id="sym-11376"></a>

## CloseHandle

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 287 · method

```
CloseHandle(IntPtr hObject)
```

Явное объявление · строки 287–287

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11377"></a>

## CreatePipe

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 290 · method

```
CreatePipe(out SafeFileHandle hReadPipe, out SafeFileHandle hWritePipe, SECURITY_ATTRIBUTES lpPipeAttributes, uint nSize)
```

Явное объявление · строки 290–290

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11378"></a>

## SetHandleInformation

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 293 · method

```
SetHandleInformation(SafeFileHandle hObject, int dwMask, int dwFlags)
```

Явное объявление · строки 293–293

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11379"></a>

## CreateProcess

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 315 · method

```
CreateProcess( string? lpApplicationName, StringBuilder lpCommandLine, IntPtr lpProcessAttributes, IntPtr lpThreadAttributes, bool bInheritHandles, ProcessCreationFlags dwCreationFlags, IntPtr lpEnvironment, string? lpCurrentDirectory, STARTUPINFOEX lpStartupInfo, PROCESS_INFORMATION lpProcessInformation)
```

Явное объявление · строки 315–315

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11380"></a>

## ResumeThread

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 319 · method

```
ResumeThread(IntPtr hThread)
```

Явное объявление · строки 319–319

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11381"></a>

## GetCurrentProcess

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 322 · method

```
GetCurrentProcess()
```

Явное объявление · строки 322–322

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11382"></a>

## DuplicateHandle

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 327 · method

```
DuplicateHandle( IntPtr hSourceProcessHandle, SafeHandle hSourceHandle, IntPtr hTargetProcess, out SafeFileHandle targetHandle, int dwDesiredAccess, [MarshalAs(UnmanagedType.Bool)] bool bInheritHandle, int dwOptions )
```

Явное объявление · строки 327–327

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11383"></a>

## GetExitCodeProcess

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 338 · method

```
GetExitCodeProcess(SafeProcessHandle hProcess, out int lpExitCode)
```

Явное объявление · строки 338–338

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11384"></a>

## TerminateProcess

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 341 · method

```
TerminateProcess(SafeHandleZeroOrMinusOneIsInvalid hProcess, uint uExitCode)
```

Явное объявление · строки 341–341

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11385"></a>

## WaitForSingleObject

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 347 · method

```
WaitForSingleObject(SafeHandleZeroOrMinusOneIsInvalid hHandle, uint dwMilliseconds)
```

Явное объявление · строки 347–347

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11386"></a>

## GetProcessTimes

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 351 · method

```
GetProcessTimes(SafeHandleZeroOrMinusOneIsInvalid hProcess, out System.Runtime.InteropServices.ComTypes.FILETIME lpCreationTime, out System.Runtime.InteropServices.ComTypes.FILETIME lpExitTime, out System.Runtime.InteropServices.ComTypes.FILETIME lpKernelTime, out System.Runtime.InteropServices.ComTypes.FILETIME lpUserTime)
```

Явное объявление · строки 351–351

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11387"></a>

## GetActiveProcessorGroupCount

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 358 · method

```
GetActiveProcessorGroupCount()
```

Явное объявление · строки 358–358

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11388"></a>

## GetActiveProcessorCount

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 361 · method

```
GetActiveProcessorCount(ushort GroupNumber)
```

Явное объявление · строки 361–361

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11389"></a>

## SetThreadGroupAffinity

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 374 · method

```
SetThreadGroupAffinity(IntPtr hThread, GROUP_AFFINITY GroupAffinity, GROUP_AFFINITY? PreviousGroupAffinity)
```

Явное объявление · строки 374–374

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11390"></a>

## FileTimeToDateTime

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 385 · method

```
FileTimeToDateTime(System.Runtime.InteropServices.ComTypes.FILETIME time)
```

AST · строки 385–398

```
387 Объявляет — ulong high = (ulong)time.dwHighDateTime;
388 Объявляет — uint low = (uint)time.dwLowDateTime;
389 Объявляет — long fileTime = (long)((high << 32) + low);
390 Защищённый блок — try
392   Возвращает DateTime.FromFileTimeUtc(fileTime)
394   Обработчик исключения — catch (ArgumentOutOfRangeException)
396     Возвращает DateTime.MinValue
```

<a id="sym-11391"></a>

## ChannelReadStream

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 507 · method

```
ChannelReadStream(ChannelReader<ChannelBuffer> reader, ObjectPool<ChannelBuffer> bufferPool)
```

Границы Ctags · строки 507–511

```
509 Записывает в _reader значение reader
510 Записывает в _bufferPool значение bufferPool
```

<a id="sym-11392"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 518 · method

```
Flush()
```

AST · строки 518–518

```
518 Пустое тело функции.
```

<a id="sym-11393"></a>

## Seek

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 519 · method

```
Seek(long offset, SeekOrigin origin)
```

AST · строки 519–519

```
519 Результат выражения — throw new NotSupportedException()
```

<a id="sym-11394"></a>

## SetLength

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 520 · method

```
SetLength(long value)
```

AST · строки 520–520

```
520 Результат выражения — throw new NotSupportedException()
```

<a id="sym-11395"></a>

## Write

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 521 · method

```
Write(byte[] buffer, int offset, int count)
```

AST · строки 521–521

```
521 Результат выражения — throw new NotSupportedException()
```

<a id="sym-11396"></a>

## Read

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 523 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 523–528

```
526 Объявляет — Task<int> readTask = Task.Run(async () => await ReadAsync(buffer.AsMemory(offset, count), CancellationToken.None));
527 Возвращает readTask.GetAwaiter().GetResult()
```

<a id="sym-11397"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 530 · method

```
ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 530–555

```
532 Если _currentBuf != null && _currentPos == _currentBuf._length
534   Вызывает _bufferPool.Return(_currentBuf)
535   Записывает в _currentBuf значение null
536   Записывает в _currentPos значение 0
539 Цикл с условием — while (_currentBuf == null)
541   Если !await _reader.WaitToReadAsync(cancellationToken)
543     Возвращает 0
545   Если _reader.TryRead(out _currentBuf)
547     Выходит из ближайшего цикла или switch — break;
551 Объявляет — int readLen = Math.Min(_currentBuf._length - _currentPos, buffer.Length);
552 Вызывает _currentBuf._data.AsSpan(_currentPos, readLen).CopyTo(buffer.Span)
553 Обновляет _currentPos операцией += с readLen
554 Возвращает readLen
```

<a id="sym-11398"></a>

## CreateManagedProcessPortable

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 863 · method

```
CreateManagedProcessPortable(string fileName, string commandLine, string? workingDirectory, IReadOnlyDictionary<string, string>? environment, ProcessPriorityClass priority, ManagedProcessFlags flags)
```

AST · строки 863–934

```
870 Записывает в commandLine значение commandLine.Replace('\'', '\"')
873 Записывает в _frameworkProcess значение new Process()
874 Записывает в _frameworkProcess.StartInfo.FileName значение fileName
875 Записывает в _frameworkProcess.StartInfo.Arguments значение commandLine
876 Записывает в _frameworkProcess.StartInfo.WorkingDirectory значение workingDirectory
877 Записывает в _frameworkProcess.StartInfo.RedirectStandardInput значение true
878 Записывает в _frameworkProcess.StartInfo.RedirectStandardOutput значение true
879 Записывает в _frameworkProcess.StartInfo.RedirectStandardError значение true
880 Записывает в _frameworkProcess.StartInfo.UseShellExecute значение false
881 Записывает в _frameworkProcess.StartInfo.CreateNoWindow значение true
882 Обновляет _frameworkProcess.Exited операцией += с (sender, e) => { _frameworkExitTime = DateTime.Now; }
887 Если environment != null
889   Перебор — foreach (KeyValuePair<string, string> pair in environment)
891     Записывает в _frameworkProcess.StartInfo.EnvironmentVariables[pair.Key] значение pair.Value
895 Записывает в _frameworkStartTime значение _frameworkExitTime = DateTime.Now
896 Вызывает _frameworkProcess.Start()
898 Защищённый блок — try
900   Записывает в _frameworkProcess.PriorityClass значение priority
902   Обработчик исключения — catch
906 Записывает в Id значение _frameworkProcess.Id
907 Записывает в StdIn значение _frameworkProcess.StandardInput.BaseStream
909 Если (flags & ManagedProcessFlags.MergeOutputPipes) != 0
912   Записывает в _frameworkBufferPool значение ObjectPool.Create<ChannelBuffer>()
913   Записывает в _frameworkChannel значение Channel.CreateBounded<ChannelBuffer>(new BoundedChannelOptions(128) { FullMode = BoundedChannelFullMode.Wait, SingleReader = true, SingleWriter = false })
914   Записывает в _frameworkCancellationSource значение new CancellationTokenSource()
916   Записывает в StdOut значение new ChannelReadStream(_frameworkChannel.Reader, _frameworkBufferPool)
917   Записывает в StdOutText значение new StreamReader(StdOut, Console.OutputEncoding)
919   Записывает в StdErr значение StdOut
920   Записывает в StdErrText значение StdOutText
922   Объявляет — CancellationToken cancellationToken = _frameworkCancellationSource.Token;
923   Объявляет — Task stdOutTask = Task.Run(() => CopyPipeAsync(_frameworkProcess.StandardOutput.BaseStream, _frameworkChannel, cancellationToken));
924   Объявляет — Task stdErrTask = Task.Run(() => CopyPipeAsync(_frameworkProcess.StandardError.BaseStream, _frameworkChannel, cancellationToken));
925   Записывает в _frameworkOutputTask значение Task.WhenAll(stdOutTask, stdErrTask).ContinueWith(x => _frameworkChannel.Writer.Complete(), TaskScheduler.Default)
928 Иначе
929   Записывает в StdOut значение _frameworkProcess.StandardOutput.BaseStream
930   Записывает в StdOutText значение _frameworkProcess.StandardOutput
931   Записывает в StdErr значение _frameworkProcess.StandardError.BaseStream
932   Записывает в StdErrText значение _frameworkProcess.StandardError
```

<a id="sym-11399"></a>

## CopyPipeAsync

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 942 · method

```
CopyPipeAsync(Stream source, ChannelWriter<ChannelBuffer> target, CancellationToken cancellationToken)
```

AST · строки 942–957

```
944 Цикл — for (; ; )
946   Объявляет — ChannelBuffer buffer = _frameworkBufferPool!.Get();
947   Объявляет — int readLen = await source.ReadAsync(buffer._data, 0, buffer._data.Length, cancellationToken);
949   Если readLen == 0
951     Выходит из ближайшего цикла или switch — break;
954   Записывает в buffer._length значение readLen
955   Операция — await target.WriteAsync(buffer, cancellationToken)
```

<a id="sym-11400"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 962 · method

```
Dispose()
```

AST · строки 962–1010

```
964 Если _processHandle != null
966   Записывает в _ значение TerminateProcess(_processHandle, 0)
967   Записывает в _ значение WaitForSingleObject(_processHandle, INFINITE)
969   Вызывает _processHandle.Dispose()
970   Записывает в _processHandle значение null
973 Вызывает _stdInWrite?.Dispose()
974 Записывает в _stdInWrite значение null
975 Вызывает _stdOutRead?.Dispose()
976 Записывает в _stdOutRead значение null
978 Вызывает StdIn?.Dispose()
979 Вызывает StdOut?.Dispose()
980 Вызывает StdOutText?.Dispose()
981 Вызывает StdErr?.Dispose()
982 Вызывает StdErrText?.Dispose()
983 Вызывает _accountingProcessGroup?.Dispose()
985 Если _frameworkProcess != null
987   Вызывает _frameworkCancellationSource?.Cancel()
989   Если !_frameworkProcess.HasExited
992     Защищённый блок — try
994       Вызывает _frameworkProcess.Kill(true)
996       Обработчик исключения — catch
998     Защищённый блок — try
1000       Вызывает _frameworkProcess.WaitForExit()
1002       Обработчик исключения — catch
1005   Вызывает _frameworkProcess.Dispose()
1006   Записывает в _frameworkProcess значение null
1008   Вызывает _frameworkOutputTask?.ContinueWith(x => _frameworkCancellationSource?.Dispose(), TaskScheduler.Default)
```

<a id="sym-11401"></a>

## Read

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1019 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 1019–1028

```
1022 Объявляет — Task<int> readTask = StdOut!.ReadAsync(buffer, offset, count);
1023 Цикл с условием — while (!readTask.Wait(20))
1027 Возвращает readTask.Result
```

<a id="sym-11402"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1038 · method

```
ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken)
```

AST · строки 1038–1041

```
1040 Возвращает await StdOut!.ReadAsync(buffer, offset, count, cancellationToken)
```

<a id="sym-11403"></a>

## CopyToAsync

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1049 · method

```
CopyToAsync(Stream outputStream, CancellationToken cancellationToken)
```

AST · строки 1049–1052

```
1051 Возвращает StdOut!.CopyToAsync(outputStream, cancellationToken)
```

<a id="sym-11404"></a>

## CopyToAsync

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1061 · method

```
CopyToAsync(Action<byte[], int, int> writeOutput, int bufferSize, CancellationToken cancellationToken)
```

AST · строки 1061–1069

```
1063 Вложенное определение — Task WriteOutputAsync(byte[] buffer, int offset, int length, CancellationToken cancellationToken)
1068 Возвращает CopyToAsync(WriteOutputAsync, bufferSize, cancellationToken)
```

<a id="sym-11405"></a>

## CopyToAsync

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1078 · method

```
CopyToAsync(Func<byte[], int, int, CancellationToken, Task> writeOutputAsync, int bufferSize, CancellationToken cancellationToken)
```

AST · строки 1078–1100

```
1080 Объявляет — TaskCompletionSource<bool> taskCompletionSource = new(TaskCreationOptions.RunContinuationsAsynchronously);
1081 Область использования — using (CancellationTokenRegistration registration = cancellationToken.Register(() => taskCompletionSource.SetResult(false)))
1083   Объявляет — byte[] buffer = new byte[bufferSize];
1084   Цикл — for (; ; )
1086     Объявляет — Task<int> readTask = StdOut.ReadAsync(buffer, 0, bufferSize, cancellationToken);
1087     Записывает в _ значение readTask.ContinueWith(x => _ = x.Exception, CancellationToken.None, TaskContinuationOptions.OnlyOnFaulted, TaskScheduler.Default)
1089     Объявляет — Task completedTask = await Task.WhenAny(readTask, taskCompletionSource.Task);
1090     Вызывает cancellationToken.ThrowIfCancellationRequested()
1092     Объявляет — int bytes = await readTask;
1093     Если bytes == 0
1095       Выходит из ближайшего цикла или switch — break;
1097     Операция — await writeOutputAsync(buffer, 0, bytes, cancellationToken)
```

<a id="sym-11406"></a>

## ReadLineAsync

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1107 · method

```
ReadLineAsync(CancellationToken cancellationToken = default)
```

AST · строки 1107–1160

```
1109 Цикл — for (; ; )
1112   Если _bCarriageReturn && _bufferPos < _bufferLen
1114     Если _buffer[_bufferPos] == '\n'
1116       Операция — _bufferPos++
1118     Записывает в _bCarriageReturn значение false
1122   Цикл — for (int idx = _bufferPos; idx < _bufferLen; idx++)
1124     Объявляет — byte character = _buffer[idx];
1125     Если character == '\r' || character == '\n'
1127       Объявляет — string line = Console.OutputEncoding.GetString(_buffer, _bufferPos, idx - _bufferPos);
1128       Записывает в _bCarriageReturn значение (character == '\r')
1129       Записывает в _bufferPos значение idx + 1
1130       Возвращает line
1135   Если _bufferPos > 0
1137     Вызывает Array.Copy(_buffer, _bufferPos, _buffer, 0, _bufferLen - _bufferPos)
1138     Обновляет _bufferLen операцией -= с _bufferPos
1139     Записывает в _bufferPos значение 0
1141   Иначе
1141     Если _bufferLen == _buffer.Length
1143       Вызывает Array.Resize(ref _buffer, _buffer.Length + (32 * 1024))
1147   Объявляет — int numBytesRead = await ReadAsync(_buffer, _bufferLen, _buffer.Length - _bufferLen, cancellationToken);
1148   Если numBytesRead == 0
1150     Объявляет — string? line = null;
1151     Если _bufferPos < _bufferLen
1153       Записывает в line значение Console.OutputEncoding.GetString(_buffer, _bufferPos, _bufferLen - _bufferPos)
1154       Записывает в _bufferPos значение _bufferLen
1156     Возвращает line
1158   Обновляет _bufferLen операцией += с numBytesRead
```

<a id="sym-11407"></a>

## ReadAllLines

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1166 · method

```
ReadAllLines()
```

AST · строки 1166–1217

```
1170 Объявляет — List<string> outputLines = [];
1171 Объявляет — byte[] buffer = new byte[32 * 1024];
1172 Объявляет — byte lastCharacter = 0;
1173 Объявляет — int numBytesInBuffer = 0;
1174 Цикл — for (; ; )
1177   Если numBytesInBuffer == buffer.Length
1179     Вызывает Array.Resize(ref buffer, buffer.Length + 32 * 1024)
1183   Объявляет — int numBytesRead = Read(buffer, numBytesInBuffer, buffer.Length - numBytesInBuffer);
1184   Если numBytesRead == 0
1186     Если numBytesInBuffer > 0
1188       Вызывает outputLines.Add(Console.OutputEncoding.GetString(buffer, 0, numBytesInBuffer))
1190     Выходит из ближайшего цикла или switch — break;
1194   Обновляет numBytesInBuffer операцией += с numBytesRead
1197   Объявляет — int lastStartIdx = 0;
1198   Цикл — for (int idx = 0; idx < numBytesInBuffer; idx++)
1200     Если buffer[idx] == '\r' || buffer[idx] == '\n'
1202       Если buffer[idx] != '\n' || lastCharacter != '\r'
1204         Вызывает outputLines.Add(Console.OutputEncoding.GetString(buffer, lastStartIdx, idx - lastStartIdx))
1206       Записывает в lastStartIdx значение idx + 1
1208     Записывает в lastCharacter значение buffer[idx]
1212   Вызывает Array.Copy(buffer, lastStartIdx, buffer, 0, buffer.Length - lastStartIdx)
1213   Обновляет numBytesInBuffer операцией -= с lastStartIdx
1215 Вызывает WaitForExit()
1216 Возвращает outputLines
```

<a id="sym-11408"></a>

## ReadLineAsync

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1223 · method

```
ReadLineAsync()
```

AST · строки 1223–1226

```
1225 Возвращает await StdOutText!.ReadLineAsync()
```

<a id="sym-11409"></a>

## TryReadLine

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1244 · method

```
TryReadLine([NotNullWhen(true)] out string? line, CancellationToken? token = null)
```

AST · строки 1244–1268

```
1246 Защищённый блок — try
1249   Объявляет — Task<string?> readLineTask = StdOutText!.ReadLineAsync();
1250   Цикл — for (; ; )
1252     Объявляет — const int MillisecondsTimeout = 20;
1253     Если token.HasValue ? readLineTask.Wait(MillisecondsTimeout, token.Value) : readLineTask.Wait(MillisecondsTimeout)
1257       Записывает в line значение readLineTask.IsCompleted ? readLineTask.Result : null
1258       Возвращает line != null
1262   Обработчик исключения — catch (OperationCanceledException)
1265     Записывает в line значение null
1266     Возвращает false
```

<a id="sym-11410"></a>

## WaitForExit

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1274 · method

```
WaitForExit()
```

AST · строки 1274–1287

```
1276 Если _frameworkProcess == null
1278   Если WaitForSingleObject(_processHandle!, INFINITE) == WAIT_FAILED
1280     Выбрасывает исключение — throw new Win32Exception();
1284 Иначе
1285   Вызывает _frameworkProcess.WaitForExit()
```

<a id="sym-11411"></a>

## ProcessWaitHandle

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1291 · method

```
ProcessWaitHandle(SafeProcessHandle processHandle)
```

Границы Ctags · строки 1291–1294

```
1293 Записывает в SafeWaitHandle значение new SafeWaitHandle(processHandle.DangerousGetHandle(), false)
```

<a id="sym-11412"></a>

## WaitForExitAsync

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1300 · method

```
WaitForExitAsync(CancellationToken cancellationToken = default)
```

AST · строки 1300–1311

```
1302 Если _frameworkProcess == null
1304   Объявляет — using ProcessWaitHandle waitHandle = new(_processHandle!);
1305   Операция — await waitHandle.WaitOneAsync(cancellationToken)
1308 Иначе
1309   Операция — await _frameworkProcess.WaitForExitAsync(cancellationToken)
```

<a id="sym-11413"></a>

## GetCurrentEnvVars

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1420 · method

```
GetCurrentEnvVars()
```

AST · строки 1420–1433

```
1422 Объявляет — Dictionary<string, string> newEnvironment = [];
1423 Перебор — foreach (object? envVar in Environment.GetEnvironmentVariables())
1425   Объявляет — System.Collections.DictionaryEntry entry = (System.Collections.DictionaryEntry)envVar!;
1426   Объявляет — string key = entry.Key.ToString()!;
1427   Если !newEnvironment.ContainsKey(key)
1429     Записывает в newEnvironment[key] значение entry.Value!.ToString()!
1432 Возвращает newEnvironment
```

<a id="sym-11414"></a>

## Kill

Source/Programs/Shared/EpicGames.Core/ManagedProcess.cs, строка 1439 · method

```
Kill(bool killDescendants = true)
```

AST · строки 1439–1466

```
1441 Если _frameworkProcess != null
1443   Если _frameworkProcess.HasExited
1445     Завершает вызов без значения
1449   Защищённый блок — try
1451     Вызывает _frameworkProcess.Kill(killDescendants)
1453     Обработчик исключения — catch
1455   Защищённый блок — try
1457     Вызывает _frameworkProcess.WaitForExit()
1459     Обработчик исключения — catch
1462 Иначе
1463   Записывает в _ значение TerminateProcess(_processHandle!, 0)
1464   Записывает в _ значение WaitForSingleObject(_processHandle!, INFINITE)
```

<a id="sym-11415"></a>

## Md5Hash

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 49 · method

```
Md5Hash(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 49–57

```
51 Если memory.Length != NumBytes
53   Выбрасывает исключение — throw new ArgumentException($"Md5Hash must be {NumBytes} bytes long");
56 Записывает в Memory значение memory
```

<a id="sym-11416"></a>

## Compute

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 64 · method

```
Compute(ReadOnlySpan<byte> data)
```

AST · строки 64–72

```
66 Объявляет — byte[] output = new byte[NumBytes];
67 Если !MD5.TryHashData(data, output, out int bytesWritten) || bytesWritten != NumBytes
69   Выбрасывает исключение — throw new Exception("Unable to hash data");
71 Возвращает new Md5Hash(output)
```

<a id="sym-11417"></a>

## Compute

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 79 · method

```
Compute(Stream stream)
```

AST · строки 79–85

```
81 Область использования — using (MD5 hasher = MD5.Create())
83   Возвращает new Md5Hash(hasher.ComputeHash(stream))
```

<a id="sym-11418"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 92 · method

```
Parse(string text)
```

AST · строки 92–95

```
94 Возвращает new Md5Hash(StringUtils.ParseHexString(text))
```

<a id="sym-11419"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 102 · method

```
Parse(Utf8String text)
```

AST · строки 102–105

```
104 Возвращает new Md5Hash(StringUtils.ParseHexString(text.Span))
```

<a id="sym-11420"></a>

## CompareTo

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 108 · method

```
CompareTo(Md5Hash other)
```

AST · строки 108–122

```
110 Объявляет — ReadOnlySpan<byte> a = Span;
111 Объявляет — ReadOnlySpan<byte> b = other.Span;
113 Цикл — for (int idx = 0; idx < a.Length && idx < b.Length; idx++)
115   Объявляет — int compare = a[idx] - b[idx];
116   Если compare != 0
118     Возвращает compare
121 Возвращает a.Length - b.Length
```

<a id="sym-11421"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 131 · method

```
GetHashCode()
```

AST · строки 131–131

```
131 Результат выражения — BinaryPrimitives.ReadInt32LittleEndian(Span)
```

<a id="sym-11422"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 134 · method

```
ToString()
```

AST · строки 134–134

```
134 Результат выражения — StringUtils.FormatHexString(Memory.Span)
```

<a id="sym-11423"></a>

## operator ==

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 139 · method

```
operator ==(Md5Hash a, Md5Hash b)
```

Комментарий исходника

```
<summary>
Test two hash values for equality
</summary>
```

<a id="sym-11424"></a>

## operator !=

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 144 · method

```
operator !=(Md5Hash a, Md5Hash b)
```

Комментарий исходника

```
<summary>
Test two hash values for equality
</summary>
```

<a id="sym-11425"></a>

## operator >

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 149 · method

```
operator >(Md5Hash a, Md5Hash b)
```

Комментарий исходника

```
<summary>
Tests whether A > B
</summary>
```

<a id="sym-11426"></a>

## operator <

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 154 · method

```
operator <(Md5Hash a, Md5Hash b)
```

Комментарий исходника

```
<summary>
Tests whether A is less than B
</summary>
```

<a id="sym-11427"></a>

## operator <=

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 164 · method

```
operator <=(Md5Hash a, Md5Hash b)
```

Комментарий исходника

```
<summary>
Tests whether A is less than or equal to B
</summary>
```

<a id="sym-11428"></a>

## ReadMd5Hash

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 177 · method

```
ReadMd5Hash(this MemoryReader reader)
```

AST · строки 177–180

```
179 Возвращает new Md5Hash(reader.ReadFixedLengthBytes(Md5Hash.NumBytes))
```

<a id="sym-11429"></a>

## WriteMd5Hash

Source/Programs/Shared/EpicGames.Core/Md5Hash.cs, строка 187 · method

```
WriteMd5Hash(this MemoryWriter writer, Md5Hash hash)
```

AST · строки 187–190

```
189 Вызывает writer.WriteFixedLengthBytes(hash.Span)
```

<a id="sym-11430"></a>

## MappedFile

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 39 · method

```
MappedFile(MemoryMappedFileCache cache, FileReference locator, FileInfo fileInfo)
```

Границы Ctags · строки 39–62

```
41 Записывает в _cache значение cache
43 Записывает в Key значение locator
44 Записывает в ListNode значение new LinkedListNode<MappedFile>(this)
46 Записывает в _fileInfo значение fileInfo
48 Защищённый блок — try
50   Записывает в _memoryMappedFile значение MemoryMappedFile.CreateFromFile(fileInfo.FullName, FileMode.Open, null, 0, MemoryMappedFileAccess.Read)
51   Записывает в _memoryMappedViewAccessor значение _memoryMappedFile.CreateViewAccessor(0, 0, MemoryMappedFileAccess.Read)
52   Записывает в _memoryMappedView значение new MemoryMappedView(_memoryMappedViewAccessor)
54   Записывает в _data значение _memoryMappedView.GetMemory(0, (int)Math.Min(fileInfo.Length, Int32.MaxValue))
55   Вызывает Interlocked.Add(ref _cache._mappedSize, _data.Length)
57   Обработчик исключения — catch
59     Вызывает Dispose()
60     Выбрасывает исключение — throw;
```

<a id="sym-11431"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 64 · method

```
Dispose()
```

AST · строки 64–83

```
66 Вызывает Interlocked.Add(ref _cache._mappedSize, -_data.Length)
67 Записывает в _data значение ReadOnlyMemory<byte>.Empty
68 Вызывает _memoryMappedView?.Dispose()
69 Записывает в _memoryMappedView значение null
70 Вызывает _memoryMappedViewAccessor?.Dispose()
71 Записывает в _memoryMappedViewAccessor значение null
72 Вызывает _memoryMappedFile?.Dispose()
73 Записывает в _memoryMappedFile значение null
75 Если _deleteOnDispose
77   Защищённый блок — try
79     Вызывает _fileInfo.Delete()
81     Обработчик исключения — catch
```

<a id="sym-11432"></a>

## GetData

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 85 · method

```
GetData(int offset, int? length)
```

AST · строки 85–95

```
87 Если length == null
89   Возвращает _data.Slice(offset)
92 Иначе
93   Возвращает _data.Slice(offset, Math.Min(length.Value, _data.Length - offset))
```

<a id="sym-11433"></a>

## AddRef

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 97 · method

```
AddRef()
```

AST · строки 97–100

```
99 Вызывает Interlocked.Increment(ref _refCount)
```

<a id="sym-11434"></a>

## Release

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 102 · method

```
Release()
```

AST · строки 102–108

```
104 Если Interlocked.Decrement(ref _refCount) == 0
106   Вызывает Dispose()
```

<a id="sym-11435"></a>

## DeleteOnDispose

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 110 · method

```
DeleteOnDispose()
```

AST · строки 110–113

```
112 Записывает в _deleteOnDispose значение true
```

<a id="sym-11436"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 115 · method

```
ToString()
```

AST · строки 115–115

```
115 Результат выражения — Key.ToString()
```

<a id="sym-11437"></a>

## Clone

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 133 · method

```
Clone()
```

AST · строки 133–137

```
135 Вызывает _mappedFile?.AddRef()
136 Возвращает new MappedFileHandle(_mappedFile, _data)
```

<a id="sym-11438"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 139 · method

```
Dispose()
```

AST · строки 139–148

```
141 Если _mappedFile != null
143   Вызывает _mappedFile.Release()
144   Записывает в _mappedFile значение null!
147 Записывает в _data значение ReadOnlyMemory<byte>.Empty
```

<a id="sym-11439"></a>

## MemoryMappedFileCache

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 165 · method

```
MemoryMappedFileCache(long maxMappedSize = 1024L * 1024 * 1024, int maxMappedCount = 128)
```

Границы Ctags · строки 165–169

```
167 Записывает в _maxMappedSize значение maxMappedSize
168 Записывает в _maxMappedCount значение maxMappedCount
```

<a id="sym-11440"></a>

## Clear

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 174 · method

```
Clear()
```

AST · строки 174–180

```
176 Под блокировкой — lock (_lockObject)
178   Вызывает UnmapFiles(0, 0)
```

<a id="sym-11441"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 183 · method

```
Dispose()
```

AST · строки 183–184

```
184 Результат выражения — Clear()
```

<a id="sym-11442"></a>

## Read

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 192 · method

```
Read(FileReference file, int offset, int? length)
```

AST · строки 192–203

```
194 Под блокировкой — lock (_lockObject)
196   Объявляет — MappedFile? mappedFile = FindOrAddMappedFile(file);
197   Если mappedFile == null
199     Возвращает ReadOnlyMemoryOwner.Create(ReadOnlyMemory<byte>.Empty, null)
201   Возвращает new MappedFileHandle(mappedFile, mappedFile.GetData(offset, length))
```

<a id="sym-11443"></a>

## Delete

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 209 · method

```
Delete(FileReference file)
```

AST · строки 209–228

```
211 Под блокировкой — lock (_lockObject)
213   Объявляет — MappedFile? mappedFile;
214   Если _pathToMappedFile.TryGetValue(file, out mappedFile)
216     Вызывает mappedFile.DeleteOnDispose()
218     Вызывает _pathToMappedFile.Remove(file)
219     Вызывает _mappedFiles.Remove(mappedFile.ListNode)
221     Вызывает mappedFile.Release()
224   Иначе
225     Вызывает FileReference.Delete(file)
```

<a id="sym-11444"></a>

## FindOrAddMappedFile

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 233 · method

```
FindOrAddMappedFile(FileReference key)
```

AST · строки 233–259

```
235 Объявляет — MappedFile? mappedFile;
236 Если !_pathToMappedFile.TryGetValue(key, out mappedFile)
238   Объявляет — FileInfo fileInfo = key.ToFileInfo();
239   Если !fileInfo.Exists
241     Выбрасывает исключение — throw new FileNotFoundException($"Unable to find file '{key}'", key.FullName);
243   Если fileInfo.Length == 0
245     Возвращает null
248   Объявляет — long maxSize = _maxMappedSize - fileInfo.Length;
249   Если _mappedSize > maxSize || _mappedFiles.Count + 1 > _maxMappedCount
251     Вызывает UnmapFiles(maxSize, _maxMappedCount - 1)
254   Записывает в mappedFile значение new MappedFile(this, key, fileInfo)
255   Вызывает _pathToMappedFile.Add(key, mappedFile)
256   Вызывает _mappedFiles.AddFirst(mappedFile.ListNode)
258 Возвращает mappedFile
```

<a id="sym-11445"></a>

## UnmapFiles

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 266 · method

```
UnmapFiles(long maxMappedSize, int maxMappedCount)
```

AST · строки 266–279

```
268 Цикл — for (LinkedListNode<MappedFile>? listNode = _mappedFiles.Last; listNode != null && (_mappedSize > maxMappedSize || _mappedFiles.Count > maxMappedCount);)
270   Объявляет — LinkedListNode<MappedFile>? nextListNode = listNode.Previous;
271   Если listNode.Value.RefCount == 1
273     Вызывает _pathToMappedFile.Remove(listNode.Value.Key)
274     Вызывает _mappedFiles.Remove(listNode)
275     Вызывает listNode.Value.Release()
277   Записывает в listNode значение nextListNode
```

<a id="sym-11446"></a>

## WriteRefStats

Source/Programs/Shared/EpicGames.Core/MemoryMappedFileCache.cs, строка 284 · method

```
WriteRefStats(ILogger logger)
```

AST · строки 284–301

```
286 Под блокировкой — lock (_lockObject)
288   Вызывает logger.LogInformation("Memory mapped file cache using {NumEntries:n0}/{MaxEntries:n0} ({Size:n0}mb/{MaxSize:n0}mb)", _mappedFiles.Count, _maxMappedCount, _mappedSize, _maxMappedSize)
290   Объявляет — int referencedCount = 0;
291   Объявляет — ulong referencedSize = 0;
292   Перебор — foreach (MappedFile mappedFile in _mappedFiles.OrderByDescending(x => x.RefCount).ThenBy(x => x.Key).TakeWhile(x => x.RefCount > 1))
294     Вызывает logger.LogInformation("Mapped file {File} has {NumRefs} references", mappedFile.Key, mappedFile.RefCount)
295     Операция — referencedCount++
296     Обновляет referencedSize операцией += с mappedFile.MappedSize
299   Вызывает logger.LogInformation("{NumFiles:n0} files have more than one reference count ({SizeMb:n1}mb)", referencedCount, referencedSize / (1024.0 * 1024.0))
```

<a id="sym-11447"></a>

## MemoryWrapper

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 23 · method

```
MemoryWrapper(byte* pointer, int length)
```

Границы Ctags · строки 23–27

```
25 Записывает в _pointer значение pointer
26 Записывает в _length значение length
```

<a id="sym-11448"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 30 · method

```
GetSpan()
```

AST · строки 30–30

```
30 Результат выражения — new(_pointer, _length)
```

<a id="sym-11449"></a>

## Pin

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 33 · method

```
Pin(int elementIndex)
```

AST · строки 33–33

```
33 Результат выражения — new(_pointer + elementIndex)
```

<a id="sym-11450"></a>

## Unpin

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 36 · method

```
Unpin()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-11451"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 39 · method

```
Dispose(bool disposing)
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-11452"></a>

## MapViewOfFile

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 48 · method

```
MapViewOfFile(SafeMemoryMappedFileHandle handle, uint desiredAccess, uint fileOffsetHigh, uint fileOffsetLow, long numberOfBytes)
```

Явное объявление · строки 48–48

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11453"></a>

## UnmapViewOfFile

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 51 · method

```
UnmapViewOfFile(void* ptr)
```

Явное объявление · строки 51–51

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11454"></a>

## MemoryMappedView

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 63 · method

```
MemoryMappedView(MemoryMappedFile memoryMappedFile, long offset, long length, MemoryMappedFileAccess access = MemoryMappedFileAccess.ReadWrite)
```

Границы Ctags · строки 63–102

```
65 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
67   Объявляет — uint accessFlags = access switch { MemoryMappedFileAccess.Read => FILE_MAP_READ, MemoryMappedFileAccess.ReadWrite => FILE_MAP_READ | FILE_MAP_WRITE, MemoryMappedFileAccess.Write => FILE_MAP_WRITE, MemoryMappedFileAccess.CopyOnWrite => FILE_MAP_READ | FILE_MAP_WRITE | FILE_MAP_COPY, MemoryMappedFileAccess.ReadExecute => FILE_MAP_READ | FILE_MAP_EXECUTE, MemoryMappedFileAccess.ReadWriteExecute => FILE_MAP_READ | FILE_MAP_WRITE | FILE_MAP_EXECUTE, _ => FILE_MAP_READ | FILE_MAP_WRITE };
78   Записывает в _data значение (byte*)MapViewOfFile(memoryMappedFile.SafeMemoryMappedFileHandle, accessFlags, (uint)(offset >> 32), (uint)offset, length)
79   Если _data == null
81     Объявляет — int status = Marshal.GetLastWin32Error();
82     Выбрасывает исключение — throw new Win32Exception(status, $"Unable to create memory mapped file (GetLastError() == {status})");
85   Записывает в _disposeMethod значение () => { UnmapViewOfFile(_data); }
91 Иначе
92   Объявляет — MemoryMappedViewAccessor memoryMappedViewAccessor = memoryMappedFile.CreateViewAccessor(offset, length, access);
93   Вызывает memoryMappedViewAccessor.SafeMemoryMappedViewHandle.AcquirePointer(ref _data)
94   Вызывает Trace.Assert(_data != null)
96   Записывает в _disposeMethod значение () => { memoryMappedViewAccessor.SafeMemoryMappedViewHandle.ReleasePointer(); memoryMappedViewAccessor.Dispose(); }
```

<a id="sym-11455"></a>

## MemoryMappedView

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 108 · method

```
MemoryMappedView(MemoryMappedViewAccessor memoryMappedViewAccessor)
```

Границы Ctags · строки 108–112

```
110 Вызывает memoryMappedViewAccessor.SafeMemoryMappedViewHandle.AcquirePointer(ref _data)
111 Записывает в _disposeMethod значение () => memoryMappedViewAccessor.SafeMemoryMappedViewHandle.ReleasePointer()
```

<a id="sym-11456"></a>

## GetPointer

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 117 · method

```
GetPointer()
```

AST · строки 117–117

```
117 Результат выражения — _data
```

<a id="sym-11457"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 125 · method

```
GetMemory(long offset, int length)
```

AST · строки 125–129

```
127 Объявляет — MemoryWrapper wrapper = new(_data + offset, length);
128 Возвращает wrapper.Memory
```

<a id="sym-11458"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryMappedView.cs, строка 132 · method

```
Dispose()
```

AST · строки 132–140

```
134 Если _disposeMethod != null
136   Вызывает _disposeMethod()
137   Записывает в _disposeMethod значение null
139 Записывает в _data значение null
```

<a id="sym-11459"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 20 · method

```
GetMemory(int minSize = 1)
```

Комментарий исходника

```
<summary>
Gets a block of memory with at least the given size
</summary>
<param name="minSize">Minimum size of the returned data</param>
<returns>Memory of at least the given size</returns>
```

<a id="sym-11460"></a>

## Advance

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 26 · method

```
Advance(int length)
```

Комментарий исходника

```
<summary>
Updates the current position within the input buffer
</summary>
<param name="length">Number of bytes to advance by</param>
```

<a id="sym-11461"></a>

## MemoryReader

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 51 · method

```
MemoryReader(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 51–54

```
53 Записывает в RemainingMemory значение memory
```

<a id="sym-11462"></a>

## CheckEmpty

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 59 · method

```
CheckEmpty()
```

AST · строки 59–65

```
61 Если RemainingMemory.Length > 0
63   Выбрасывает исключение — throw new Exception($"Serialization is not at expected offset within the input buffer ({RemainingMemory.Length} bytes unused)");
```

<a id="sym-11463"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 68 · method

```
GetMemory(int minSize)
```

AST · строки 68–68

```
68 Результат выражения — RemainingMemory
```

<a id="sym-11464"></a>

## Advance

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 71 · method

```
Advance(int length)
```

AST · строки 71–71

```
71 Результат выражения — RemainingMemory = RemainingMemory.Slice(length)
```

<a id="sym-11465"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 85 · method

```
GetSpan(this IMemoryReader reader, int minSize)
```

AST · строки 85–85

```
85 Результат выражения — reader.GetMemory(minSize).Span
```

<a id="sym-11466"></a>

## ReadBoolean

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 92 · method

```
ReadBoolean(this IMemoryReader reader)
```

AST · строки 92–95

```
94 Возвращает ReadUInt8(reader) != 0
```

<a id="sym-11467"></a>

## ReadInt8

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 102 · method

```
ReadInt8(this IMemoryReader reader)
```

AST · строки 102–107

```
104 Объявляет — sbyte value = (sbyte)reader.GetSpan(1)[0];
105 Вызывает reader.Advance(1)
106 Возвращает value
```

<a id="sym-11468"></a>

## ReadUInt8

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 114 · method

```
ReadUInt8(this IMemoryReader reader)
```

AST · строки 114–119

```
116 Объявляет — byte value = reader.GetSpan(1)[0];
117 Вызывает reader.Advance(1)
118 Возвращает value
```

<a id="sym-11469"></a>

## ReadInt16

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 126 · method

```
ReadInt16(this IMemoryReader reader)
```

AST · строки 126–131

```
128 Объявляет — short value = BinaryPrimitives.ReadInt16LittleEndian(reader.GetSpan(sizeof(short)));
129 Вызывает reader.Advance(sizeof(short))
130 Возвращает value
```

<a id="sym-11470"></a>

## ReadUInt16

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 138 · method

```
ReadUInt16(this IMemoryReader reader)
```

AST · строки 138–143

```
140 Объявляет — ushort value = BinaryPrimitives.ReadUInt16LittleEndian(reader.GetSpan(sizeof(ushort)));
141 Вызывает reader.Advance(sizeof(ushort))
142 Возвращает value
```

<a id="sym-11471"></a>

## ReadInt32

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 150 · method

```
ReadInt32(this IMemoryReader reader)
```

AST · строки 150–155

```
152 Объявляет — int value = BinaryPrimitives.ReadInt32LittleEndian(reader.GetSpan(sizeof(int)));
153 Вызывает reader.Advance(sizeof(int))
154 Возвращает value
```

<a id="sym-11472"></a>

## ReadUInt32

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 162 · method

```
ReadUInt32(this IMemoryReader reader)
```

AST · строки 162–167

```
164 Объявляет — uint value = BinaryPrimitives.ReadUInt32LittleEndian(reader.GetSpan(sizeof(uint)));
165 Вызывает reader.Advance(sizeof(uint))
166 Возвращает value
```

<a id="sym-11473"></a>

## ReadInt64

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 174 · method

```
ReadInt64(this IMemoryReader reader)
```

AST · строки 174–179

```
176 Объявляет — long value = BinaryPrimitives.ReadInt64LittleEndian(reader.GetSpan(sizeof(long)));
177 Вызывает reader.Advance(sizeof(long))
178 Возвращает value
```

<a id="sym-11474"></a>

## ReadUInt64

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 186 · method

```
ReadUInt64(this IMemoryReader reader)
```

AST · строки 186–191

```
188 Объявляет — ulong value = BinaryPrimitives.ReadUInt64LittleEndian(reader.GetSpan(sizeof(ulong)));
189 Вызывает reader.Advance(sizeof(ulong))
190 Возвращает value
```

<a id="sym-11475"></a>

## ReadDateTime

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 197 · method

```
ReadDateTime(this IMemoryReader reader)
```

AST · строки 197–201

```
199 Объявляет — ulong encoded = reader.ReadUnsignedVarInt();
200 Возвращает new DateTime((long)encoded >> 2, (DateTimeKind)(encoded & 3UL))
```

<a id="sym-11476"></a>

## ReadGuidNetOrder

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 207 · method

```
ReadGuidNetOrder(this IMemoryReader reader)
```

AST · строки 207–212

```
209 Объявляет — Guid guid = new(reader.GetMemory(16).Slice(0, 16).Span);
210 Вызывает reader.Advance(16)
211 Возвращает guid
```

<a id="sym-11477"></a>

## ReadGuidUnrealOrder

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 218 · method

```
ReadGuidUnrealOrder(this IMemoryReader reader)
```

AST · строки 218–223

```
220 Объявляет — Guid guid = GuidUtils.ReadGuidUnrealOrder(reader.GetSpan(16));
221 Вызывает reader.Advance(16)
222 Возвращает guid
```

<a id="sym-11478"></a>

## ReadVariableLengthBytes

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 230 · method

```
ReadVariableLengthBytes(this IMemoryReader reader)
```

AST · строки 230–234

```
232 Объявляет — int length = (int)reader.ReadUnsignedVarInt();
233 Возвращает ReadFixedLengthBytes(reader, length)
```

<a id="sym-11479"></a>

## ReadVariableLengthBytesWithInt32Length

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 240 · method

```
ReadVariableLengthBytesWithInt32Length(this IMemoryReader reader)
```

AST · строки 240–244

```
242 Объявляет — int length = ReadInt32(reader);
243 Возвращает ReadFixedLengthBytes(reader, length)
```

<a id="sym-11480"></a>

## ReadFixedLengthBytes

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 252 · method

```
ReadFixedLengthBytes(this IMemoryReader reader, int length)
```

AST · строки 252–257

```
254 Объявляет — ReadOnlyMemory<byte> bytes = reader.GetMemory(length).Slice(0, length);
255 Вызывает reader.Advance(length)
256 Возвращает bytes
```

<a id="sym-11481"></a>

## ReadList

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 265 · method

```
ReadList(this IMemoryReader reader, List<T> list, Func<T> readItem)
```

AST · строки 265–274

```
267 Объявляет — int length = (int)reader.ReadUnsignedVarInt();
268 Вызывает list.EnsureCapacity(list.Count + length)
270 Цикл — for (int idx = 0; idx < length; idx++)
272   Вызывает list.Add(readItem())
```

<a id="sym-11482"></a>

## ReadList

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 281 · method

```
ReadList(this IMemoryReader reader, Func<T> readItem)
```

AST · строки 281–286

```
283 Объявляет — List<T> list = [];
284 Вызывает ReadList(reader, list, readItem)
285 Возвращает list
```

<a id="sym-11483"></a>

## ReadList

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 293 · method

```
ReadList(this IMemoryReader reader, Func<IMemoryReader, T> readItem)
```

AST · строки 293–304

```
295 Объявляет — int length = (int)reader.ReadUnsignedVarInt();
297 Объявляет — List<T> list = new(length);
298 Цикл — for (int idx = 0; idx < length; idx++)
300   Вызывает list.Add(readItem(reader))
303 Возвращает list
```

<a id="sym-11484"></a>

## ReadVariableLengthArray

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 311 · method

```
ReadVariableLengthArray(this IMemoryReader reader, Func<T> readItem)
```

AST · строки 311–315

```
313 Объявляет — int length = (int)reader.ReadUnsignedVarInt();
314 Возвращает ReadFixedLengthArray(reader, length, readItem)
```

<a id="sym-11485"></a>

## ReadVariableLengthArray

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 322 · method

```
ReadVariableLengthArray(this IMemoryReader reader, Func<IMemoryReader, T> readItem)
```

AST · строки 322–326

```
324 Объявляет — int length = (int)reader.ReadUnsignedVarInt();
325 Возвращает ReadFixedLengthArray(reader, length, readItem)
```

<a id="sym-11486"></a>

## ReadVariableLengthArrayWithInt32Length

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 333 · method

```
ReadVariableLengthArrayWithInt32Length(this IMemoryReader reader, Func<T> readItem)
```

AST · строки 333–337

```
335 Объявляет — int length = ReadInt32(reader);
336 Возвращает ReadFixedLengthArray(reader, length, readItem)
```

<a id="sym-11487"></a>

## ReadFixedLengthArray

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 346 · method

```
ReadFixedLengthArray(this IMemoryReader reader, int length, Func<T> readItem)
```

AST · строки 346–359

```
348 Если length == 0
350   Возвращает []
353 Объявляет — T[] array = new T[length];
354 Цикл — for (int idx = 0; idx < length; idx++)
356   Записывает в array[idx] значение readItem()
358 Возвращает array
```

<a id="sym-11488"></a>

## ReadFixedLengthArray

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 367 · method

```
ReadFixedLengthArray(this IMemoryReader reader, int length, Func<IMemoryReader, T> readItem)
```

AST · строки 367–380

```
369 Если length == 0
371   Возвращает []
374 Объявляет — T[] array = new T[length];
375 Цикл — for (int idx = 0; idx < length; idx++)
377   Записывает в array[idx] значение readItem(reader)
379 Возвращает array
```

<a id="sym-11489"></a>

## ReadString

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 455 · method

```
ReadString(this IMemoryReader reader)
```

AST · строки 455–455

```
455 Результат выражения — ReadString(reader, Encoding.UTF8)
```

<a id="sym-11490"></a>

## ReadString

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 463 · method

```
ReadString(this IMemoryReader reader, Encoding encoding)
```

AST · строки 463–476

```
465 Объявляет — int length = (int)reader.ReadUnsignedVarInt();
466 Если length == 0
468   Возвращает String.Empty
471 Объявляет — ReadOnlySpan<byte> span = reader.GetSpan(length).Slice(0, length);
472 Объявляет — string str = encoding.GetString(span);
473 Вызывает reader.Advance(length)
475 Возвращает str
```

<a id="sym-11491"></a>

## ReadOptionalString

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 483 · method

```
ReadOptionalString(this IMemoryReader reader)
```

AST · строки 483–483

```
483 Результат выражения — ReadOptionalString(reader, Encoding.UTF8)
```

<a id="sym-11492"></a>

## ReadOptionalString

Source/Programs/Shared/EpicGames.Core/MemoryReader.cs, строка 491 · method

```
ReadOptionalString(this IMemoryReader reader, Encoding encoding)
```

AST · строки 491–508

```
493 Объявляет — int length = (int)reader.ReadUnsignedVarInt();
494 Если length == 0
496   Возвращает null
499 Иначе
500   Операция — length--
502   Объявляет — ReadOnlySpan<byte> span = reader.GetSpan(length).Slice(0, length);
503   Объявляет — string str = encoding.GetString(span);
504   Вызывает reader.Advance(length)
506   Возвращает str
```

<a id="sym-11493"></a>

## MemoryReaderStream

Source/Programs/Shared/EpicGames.Core/MemoryReaderStream.cs, строка 18 · method

```
MemoryReaderStream(IMemoryReader reader)
```

Границы Ctags · строки 18–21

```
20 Записывает в _reader значение reader
```

<a id="sym-11494"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/MemoryReaderStream.cs, строка 39 · method

```
Flush()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-11495"></a>

## Read

Source/Programs/Shared/EpicGames.Core/MemoryReaderStream.cs, строка 42 · method

```
Read(Span<byte> buffer)
```

AST · строки 42–61

```
44 Объявляет — int sizeRead = 0;
45 Цикл с условием — while (buffer.Length > 0)
47   Объявляет — ReadOnlyMemory<byte> memory = _reader.GetMemory();
48   Если memory.Length == 0
50     Выходит из ближайшего цикла или switch — break;
53   Объявляет — int copyLength = Math.Min(buffer.Length, memory.Length);
54   Вызывает memory.Slice(0, copyLength).Span.CopyTo(buffer)
55   Вызывает _reader.Advance(copyLength)
56   Обновляет sizeRead операцией += с copyLength
58   Записывает в buffer значение buffer.Slice(copyLength)
60 Возвращает sizeRead
```

<a id="sym-11496"></a>

## Read

Source/Programs/Shared/EpicGames.Core/MemoryReaderStream.cs, строка 64 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 64–64

```
64 Результат выражения — Read(buffer.AsSpan(offset, count))
```

<a id="sym-11497"></a>

## Seek

Source/Programs/Shared/EpicGames.Core/MemoryReaderStream.cs, строка 67 · method

```
Seek(long offset, SeekOrigin origin)
```

AST · строки 67–67

```
67 Результат выражения — throw new NotSupportedException()
```

<a id="sym-11498"></a>

## SetLength

Source/Programs/Shared/EpicGames.Core/MemoryReaderStream.cs, строка 70 · method

```
SetLength(long value)
```

AST · строки 70–70

```
70 Результат выражения — throw new NotSupportedException()
```

<a id="sym-11499"></a>

## Write

Source/Programs/Shared/EpicGames.Core/MemoryReaderStream.cs, строка 73 · method

```
Write(byte[] buffer, int offset, int count)
```

AST · строки 73–73

```
73 Результат выражения — throw new NotSupportedException()
```

<a id="sym-11500"></a>

## MemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 49 · method

```
MemoryWriter(Memory<byte> memory)
```

Границы Ctags · строки 49–52

```
51 Записывает в _memory значение memory
```

<a id="sym-11501"></a>

## CheckEmpty

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 57 · method

```
CheckEmpty()
```

AST · строки 57–63

```
59 Если _length < _memory.Length
61   Выбрасывает исключение — throw new Exception($"Serialization is not at expected offset within the output buffer ({_length}/{_memory.Length} bytes used)");
```

<a id="sym-11502"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 69 · method

```
GetSpan(int sizeHint)
```

AST · строки 69–69

```
69 Результат выражения — _memory.Slice(_length).Span
```

<a id="sym-11503"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 72 · method

```
GetMemory(int sizeHint)
```

AST · строки 72–72

```
72 Результат выражения — _memory.Slice(_length)
```

<a id="sym-11504"></a>

## Advance

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 75 · method

```
Advance(int length)
```

AST · строки 75–75

```
75 Результат выражения — _length += length
```

<a id="sym-11505"></a>

## ArrayMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 100 · method

```
ArrayMemoryWriter(int initialSize)
```

Границы Ctags · строки 100–103

```
102 Записывает в _data значение new byte[initialSize]
```

<a id="sym-11506"></a>

## Clear

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 111 · method

```
Clear()
```

AST · строки 111–114

```
113 Записывает в _length значение 0
```

<a id="sym-11507"></a>

## Resize

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 120 · method

```
Resize(int newLength)
```

AST · строки 120–127

```
122 Если newLength > _length
124   Вызывает Array.Resize(ref _data, newLength)
126 Записывает в _length значение newLength
```

<a id="sym-11508"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 130 · method

```
GetSpan(int sizeHint = 0)
```

AST · строки 130–130

```
130 Результат выражения — GetMemory(sizeHint).Span
```

<a id="sym-11509"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 133 · method

```
GetMemory(int minSize = 0)
```

AST · строки 133–141

```
135 Объявляет — int requiredLength = _length + Math.Max(minSize, 1);
136 Если _data.Length < requiredLength
138   Вызывает Array.Resize(ref _data, requiredLength + 4096)
140 Возвращает _data.AsMemory(_length)
```

<a id="sym-11510"></a>

## Advance

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 144 · method

```
Advance(int length)
```

AST · строки 144–147

```
146 Обновляет _length операцией += с length
```

<a id="sym-11511"></a>

## PooledMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 174 · method

```
PooledMemoryWriter(int initialSize = 4096)
```

Границы Ctags · строки 174–177

```
176 Пустое тело функции.
```

<a id="sym-11512"></a>

## PooledMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 184 · method

```
PooledMemoryWriter(MemoryPool<byte> pool, int initialSize = 4096)
```

Границы Ctags · строки 184–188

```
186 Записывает в _pool значение pool
187 Записывает в _owner значение pool.Rent(initialSize)
```

<a id="sym-11513"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 191 · method

```
Dispose()
```

AST · строки 191–195

```
193 Вызывает Dispose(true)
194 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-11514"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 201 · method

```
Dispose(bool disposing)
```

AST · строки 201–204

```
203 Вызывает _owner.Dispose()
```

<a id="sym-11515"></a>

## Clear

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 212 · method

```
Clear()
```

AST · строки 212–215

```
214 Записывает в _length значение 0
```

<a id="sym-11516"></a>

## Clear

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 220 · method

```
Clear(int minSize)
```

AST · строки 220–228

```
222 Вызывает Clear()
223 Если minSize > _owner.Memory.Length
225   Вызывает _owner.Dispose()
226   Записывает в _owner значение _pool.Rent(minSize)
```

<a id="sym-11517"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 231 · method

```
GetSpan(int sizeHint = 0)
```

AST · строки 231–231

```
231 Результат выражения — GetMemory(sizeHint).Span
```

<a id="sym-11518"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 234 · method

```
GetMemory(int minSize = 0)
```

AST · строки 234–246

```
236 Объявляет — int requiredLength = _length + Math.Max(minSize, 1);
237 Если _memory.Length < requiredLength
239   Объявляет — IMemoryOwner<byte> newOwner = _pool.Rent(requiredLength + Math.Max(requiredLength / 2, 4096));
240   Вызывает _memory.CopyTo(newOwner.Memory)
241   Записывает в _memory значение newOwner.Memory
242   Вызывает _owner.Dispose()
243   Записывает в _owner значение newOwner
245 Возвращает _memory.Slice(_length)
```

<a id="sym-11519"></a>

## Advance

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 249 · method

```
Advance(int length)
```

AST · строки 249–252

```
251 Обновляет _length операцией += с length
```

<a id="sym-11520"></a>

## Chunk

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 283 · method

```
Chunk(int runningIndex, Memory<byte> data)
```

Границы Ctags · строки 283–287

```
285 Записывает в RunningIndex значение runningIndex
286 Записывает в Data значение data
```

<a id="sym-11521"></a>

## Release

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 292 · method

```
Release()
```

AST · строки 292–292

```
292 Пустое тело функции.
```

<a id="sym-11522"></a>

## ChunkedMemoryWriterBase

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 322 · method

```
ChunkedMemoryWriterBase(Chunk initialChunk, int chunkSize)
```

Границы Ctags · строки 322–327

```
324 Записывает в _currentChunk значение initialChunk
325 Вызывает _chunks.Add(initialChunk)
326 Записывает в _chunkSize значение chunkSize
```

<a id="sym-11523"></a>

## CreateChunk

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 332 · method

```
CreateChunk(int runningIndex, int size)
```

Явное объявление · строки 332–332

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-11524"></a>

## Clear

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 337 · method

```
Clear()
```

AST · строки 337–346

```
339 Перебор — foreach (Chunk chunk in _chunks)
341   Вызывает chunk.Release()
344 Вызывает _chunks.Clear()
345 Записывает в Length значение 0
```

<a id="sym-11525"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 349 · method

```
GetSpan(int minSize)
```

AST · строки 349–349

```
349 Результат выражения — GetMemory(minSize).Span
```

<a id="sym-11526"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 352 · method

```
GetMemory(int sizeHint)
```

AST · строки 352–353

```
353 Результат выражения — GetMemory(0, sizeHint)
```

<a id="sym-11527"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 361 · method

```
GetMemory(int usedSize, int desiredSize)
```

AST · строки 361–384

```
363 Объявляет — int requiredSize = _currentChunk.Length + Math.Max(desiredSize, 1);
364 Если requiredSize > _currentChunk.Data.Length
366   Объявляет — int runningIndex = _currentChunk.RunningIndex + _currentChunk.Length;
367   Объявляет — Chunk nextChunk = CreateChunk(runningIndex, Math.Max(desiredSize, _chunkSize));
369   Если usedSize > 0
371     Объявляет — ReadOnlyMemory<byte> usedData = _currentChunk.Data.Slice(_currentChunk.Length, usedSize);
372     Вызывает usedData.CopyTo(nextChunk.Data)
374   Если _currentChunk.Length == 0
376     Вызывает _currentChunk.Release()
377     Вызывает _chunks.RemoveAt(_chunks.Count - 1)
380   Записывает в _currentChunk значение nextChunk
381   Вызывает _chunks.Add(_currentChunk)
383 Возвращает _currentChunk.Data.Slice(_currentChunk.Length)
```

<a id="sym-11528"></a>

## Advance

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 387 · method

```
Advance(int length)
```

AST · строки 387–396

```
389 Если length < 0 || _currentChunk.Length + length > _currentChunk.Data.Length
391   Выбрасывает исключение — throw new ArgumentException("Length exceeds possible size of data written to output buffer", nameof(length));
394 Обновляет _currentChunk.Length операцией += с length
395 Обновляет Length операцией += с length
```

<a id="sym-11529"></a>

## AppendTo

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 402 · method

```
AppendTo(ReadOnlySequenceBuilder<byte> builder)
```

AST · строки 402–408

```
404 Перебор — foreach (Chunk chunk in _chunks)
406   Вызывает builder.Append(chunk.WrittenMemory)
```

<a id="sym-11530"></a>

## AsSequence

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 414 · method

```
AsSequence()
```

AST · строки 414–419

```
416 Объявляет — ReadOnlySequenceBuilder<byte> builder = new();
417 Вызывает AppendTo(builder)
418 Возвращает builder.Construct()
```

<a id="sym-11531"></a>

## AsSequence

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 426 · method

```
AsSequence(int offset)
```

AST · строки 426–430

```
429 Возвращает AsSequence().Slice(offset)
```

<a id="sym-11532"></a>

## AsSequence

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 438 · method

```
AsSequence(int offset, int length)
```

AST · строки 438–443

```
441 Объявляет — ReadOnlySequence<byte> sequence = AsSequence();
442 Возвращает sequence.Slice(offset, Math.Min(length, sequence.Length - offset))
```

<a id="sym-11533"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 449 · method

```
CopyTo(Span<byte> span)
```

AST · строки 449–456

```
451 Перебор — foreach (Chunk chunk in _chunks)
453   Объявляет — Span<byte> output = span.Slice(chunk.RunningIndex);
454   Вызывает chunk.WrittenSpan.CopyTo(output)
```

<a id="sym-11534"></a>

## CopyToAsync

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 463 · method

```
CopyToAsync(Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 463–469

```
465 Перебор — foreach (Chunk chunk in _chunks)
467   Операция — await stream.WriteAsync(chunk.WrittenMemory, cancellationToken)
```

<a id="sym-11535"></a>

## ToByteArray

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 475 · method

```
ToByteArray()
```

AST · строки 475–480

```
477 Объявляет — byte[] data = new byte[Length];
478 Вызывает CopyTo(data)
479 Возвращает data
```

<a id="sym-11536"></a>

## ChunkedArrayMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 492 · method

```
ChunkedArrayMemoryWriter(int chunkSize = 4096)
```

Границы Ctags · строки 492–494

```
494 Пустое тело функции.
```

<a id="sym-11537"></a>

## ChunkedArrayMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 501 · method

```
ChunkedArrayMemoryWriter(int initialChunkSize, int nextChunkSize)
```

Границы Ctags · строки 501–503

```
503 Пустое тело функции.
```

<a id="sym-11538"></a>

## CreateChunk

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 506 · method

```
CreateChunk(int runningIndex, int size)
```

AST · строки 506–506

```
506 Результат выражения — new(runningIndex, new byte[size])
```

<a id="sym-11539"></a>

## PooledChunk

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 518 · method

```
PooledChunk(int runningIndex, IMemoryOwner<byte> owner)
```

Границы Ctags · строки 518–522

```
521 Записывает в Owner значение owner
```

<a id="sym-11540"></a>

## Release

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 524 · method

```
Release()
```

AST · строки 524–524

```
524 Результат выражения — Owner.Dispose()
```

<a id="sym-11541"></a>

## ChunkedMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 533 · method

```
ChunkedMemoryWriter(int chunkSize)
```

Границы Ctags · строки 533–535

```
535 Пустое тело функции.
```

<a id="sym-11542"></a>

## ChunkedMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 542 · method

```
ChunkedMemoryWriter(int initialSize = 4096, int chunkSize = 4096)
```

Границы Ctags · строки 542–545

```
544 Пустое тело функции.
```

<a id="sym-11543"></a>

## ChunkedMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 553 · method

```
ChunkedMemoryWriter(IMemoryAllocator<byte> allocator, int initialSize = 4096, int chunkSize = 4096)
```

Границы Ctags · строки 553–557

```
556 Записывает в _allocator значение allocator
```

<a id="sym-11544"></a>

## CreateChunk

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 560 · method

```
CreateChunk(int runningIndex, int size)
```

AST · строки 560–560

```
560 Результат выражения — new PooledChunk(runningIndex, _allocator.Alloc(size, null))
```

<a id="sym-11545"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 563 · method

```
Dispose()
```

AST · строки 563–566

```
565 Вызывает Clear()
```

<a id="sym-11546"></a>

## BufferChunk

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 578 · method

```
BufferChunk(int runningIndex, IRefCountedHandle<Memory<byte>> handle)
```

Границы Ctags · строки 578–582

```
581 Записывает в Handle значение handle
```

<a id="sym-11547"></a>

## Release

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 584 · method

```
Release()
```

AST · строки 584–587

```
586 Вызывает Handle.Dispose()
```

<a id="sym-11548"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 596 · method

```
Dispose()
```

AST · строки 596–602

```
598 Цикл — for (int idx = 0; idx < _handles.Length; idx++)
600   Вызывает _handles[idx].Dispose()
```

<a id="sym-11549"></a>

## RefCountedMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 614 · method

```
RefCountedMemoryWriter(IMemoryAllocator<byte> allocator, int chunkSize, object? allocationTag = null)
```

Границы Ctags · строки 614–616

```
616 Пустое тело функции.
```

<a id="sym-11550"></a>

## RefCountedMemoryWriter

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 625 · method

```
RefCountedMemoryWriter(IMemoryAllocator<byte> allocator, int initialSize, int chunkSize, object? allocationTag)
```

Границы Ctags · строки 625–630

```
628 Записывает в _allocator значение allocator
629 Записывает в _allocationTag значение allocationTag
```

<a id="sym-11551"></a>

## CreateChunk

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 633 · method

```
CreateChunk(int runningIndex, int size)
```

AST · строки 633–633

```
633 Результат выражения — new BufferChunk(runningIndex, RefCountedHandle.Create(_allocator.Alloc(size, _allocationTag)))
```

<a id="sym-11552"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 636 · method

```
Dispose()
```

AST · строки 636–639

```
638 Вызывает Clear()
```

<a id="sym-11553"></a>

## AsRefCountedMemory

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 644 · method

```
AsRefCountedMemory()
```

AST · строки 644–644

```
644 Результат выражения — AsRefCountedMemory(0, Length)
```

<a id="sym-11554"></a>

## AsRefCountedMemory

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 649 · method

```
AsRefCountedMemory(int offset)
```

AST · строки 649–649

```
649 Результат выражения — AsRefCountedMemory(offset, Length - offset)
```

<a id="sym-11555"></a>

## AsRefCountedMemory

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 654 · method

```
AsRefCountedMemory(int offset, int length)
```

AST · строки 654–672

```
656 Объявляет — IRefCountedHandle<ReadOnlySequence<byte>> sequence = AsRefCountedSequence(offset, length);
657 Если sequence.Target.IsSingleSegment
659   Возвращает RefCountedHandle.Create(sequence.Target.First, sequence)
662 Защищённый блок — try
664   Объявляет — IRefCountedHandle<Memory<byte>> allocation = RefCountedHandle.Create(_allocator.Alloc(length, _allocationTag));
665   Вызывает sequence.Target.CopyTo(allocation.Target.Span)
666   Возвращает RefCountedHandle.Create<ReadOnlyMemory<byte>>(allocation.Target.Slice(0, length), allocation)
668 finally
670   Вызывает sequence.Dispose()
```

<a id="sym-11556"></a>

## AsRefCountedSequence

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 677 · method

```
AsRefCountedSequence()
```

AST · строки 677–677

```
677 Результат выражения — AsRefCountedSequence(0, Length)
```

<a id="sym-11557"></a>

## AsRefCountedSequence

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 682 · method

```
AsRefCountedSequence(int offset)
```

AST · строки 682–682

```
682 Результат выражения — AsRefCountedSequence(offset, Length - offset)
```

<a id="sym-11558"></a>

## AsRefCountedSequence

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 687 · method

```
AsRefCountedSequence(int offset, int length)
```

AST · строки 687–708

```
689 Объявляет — int minChunkIdx = 0;
690 Цикл с условием — while (minChunkIdx + 1 < Chunks.Count && offset > Chunks[minChunkIdx + 1].RunningIndex)
692   Операция — minChunkIdx++
695 Объявляет — int maxChunkIdx = minChunkIdx + 1;
696 Цикл с условием — while (maxChunkIdx < Chunks.Count && offset + length > Chunks[maxChunkIdx].RunningIndex)
698   Операция — maxChunkIdx++
701 Объявляет — IDisposable[] handles = new IDisposable[maxChunkIdx - minChunkIdx];
702 Цикл — for (int chunkIdx = minChunkIdx; chunkIdx < maxChunkIdx; chunkIdx++)
704   Записывает в handles[chunkIdx - minChunkIdx] значение ((BufferChunk)Chunks[chunkIdx]).Handle.AddRef()
707 Возвращает new RefCountedHandle<ReadOnlySequence<byte>>(AsSequence(offset, length), new ArrayDisposer(handles))
```

<a id="sym-11559"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 721 · method

```
GetSpan(this IMemoryWriter writer, int minSize)
```

AST · строки 721–721

```
721 Результат выражения — writer.GetMemory(minSize).Span
```

<a id="sym-11560"></a>

## GetMemoryAndAdvance

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 728 · method

```
GetMemoryAndAdvance(this IMemoryWriter writer, int length)
```

AST · строки 728–733

```
730 Объявляет — Memory<byte> memory = writer.GetMemory(length);
731 Вызывает writer.Advance(length)
732 Возвращает memory.Slice(0, length)
```

<a id="sym-11561"></a>

## GetSpanAndAdvance

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 740 · method

```
GetSpanAndAdvance(this IMemoryWriter writer, int length)
```

AST · строки 740–740

```
740 Результат выражения — GetMemoryAndAdvance(writer, length).Span
```

<a id="sym-11562"></a>

## WriteBoolean

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 747 · method

```
WriteBoolean(this IMemoryWriter writer, bool value)
```

AST · строки 747–750

```
749 Вызывает WriteUInt8(writer, value ? (byte)1 : (byte)0)
```

<a id="sym-11563"></a>

## WriteInt8

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 757 · method

```
WriteInt8(this IMemoryWriter writer, sbyte value)
```

AST · строки 757–760

```
759 Вызывает WriteUInt8(writer, (byte)value)
```

<a id="sym-11564"></a>

## WriteUInt8

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 767 · method

```
WriteUInt8(this IMemoryWriter writer, byte value)
```

AST · строки 767–771

```
769 Записывает в writer.GetSpan(1)[0] значение (byte)value
770 Вызывает writer.Advance(1)
```

<a id="sym-11565"></a>

## WriteInt16

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 778 · method

```
WriteInt16(this IMemoryWriter writer, short value)
```

AST · строки 778–783

```
780 Объявляет — Span<byte> span = GetSpan(writer, sizeof(short));
781 Вызывает BinaryPrimitives.WriteInt16LittleEndian(span, value)
782 Вызывает writer.Advance(sizeof(short))
```

<a id="sym-11566"></a>

## WriteUInt16

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 790 · method

```
WriteUInt16(this IMemoryWriter writer, ushort value)
```

AST · строки 790–795

```
792 Объявляет — Span<byte> span = GetSpan(writer, sizeof(ushort));
793 Вызывает BinaryPrimitives.WriteUInt16LittleEndian(span, value)
794 Вызывает writer.Advance(sizeof(ushort))
```

<a id="sym-11567"></a>

## WriteInt32

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 802 · method

```
WriteInt32(this IMemoryWriter writer, int value)
```

AST · строки 802–807

```
804 Объявляет — Span<byte> span = GetSpan(writer, sizeof(int));
805 Вызывает BinaryPrimitives.WriteInt32LittleEndian(span, value)
806 Вызывает writer.Advance(sizeof(int))
```

<a id="sym-11568"></a>

## WriteUInt32

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 814 · method

```
WriteUInt32(this IMemoryWriter writer, uint value)
```

AST · строки 814–819

```
816 Объявляет — Span<byte> span = GetSpan(writer, sizeof(uint));
817 Вызывает BinaryPrimitives.WriteUInt32LittleEndian(span, value)
818 Вызывает writer.Advance(sizeof(uint))
```

<a id="sym-11569"></a>

## WriteInt64

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 826 · method

```
WriteInt64(this IMemoryWriter writer, long value)
```

AST · строки 826–831

```
828 Объявляет — Span<byte> span = GetSpan(writer, sizeof(long));
829 Вызывает BinaryPrimitives.WriteInt64LittleEndian(span, value)
830 Вызывает writer.Advance(sizeof(long))
```

<a id="sym-11570"></a>

## WriteUInt64

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 838 · method

```
WriteUInt64(this IMemoryWriter writer, ulong value)
```

AST · строки 838–843

```
840 Объявляет — Span<byte> span = GetSpan(writer, sizeof(ulong));
841 Вызывает BinaryPrimitives.WriteUInt64LittleEndian(span, value)
842 Вызывает writer.Advance(sizeof(ulong))
```

<a id="sym-11571"></a>

## WriteDateTime

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 850 · method

```
WriteDateTime(this IMemoryWriter writer, DateTime value)
```

AST · строки 850–854

```
852 Объявляет — ulong encoded = ((ulong)value.Ticks << 2) | (ulong)value.Kind;
853 Вызывает writer.WriteUnsignedVarInt(encoded)
```

<a id="sym-11572"></a>

## WriteGuidNetOrder

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 861 · method

```
WriteGuidNetOrder(this IMemoryWriter writer, Guid guid)
```

AST · строки 861–869

```
863 Объявляет — Memory<byte> buffer = writer.GetMemory(16);
864 Если !guid.TryWriteBytes(buffer.Slice(0, 16).Span)
866   Выбрасывает исключение — throw new InvalidOperationException("Unable to write guid to buffer");
868 Вызывает writer.Advance(16)
```

<a id="sym-11573"></a>

## WriteGuidUnrealOrder

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 876 · method

```
WriteGuidUnrealOrder(this IMemoryWriter writer, Guid guid)
```

AST · строки 876–880

```
878 Вызывает GuidUtils.WriteGuidUnrealOrder(writer.GetSpan(16), guid)
879 Вызывает writer.Advance(16)
```

<a id="sym-11574"></a>

## WriteFixedLengthBytes

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 887 · method

```
WriteFixedLengthBytes(this IMemoryWriter writer, ReadOnlySpan<byte> span)
```

AST · строки 887–891

```
889 Объявляет — Span<byte> target = GetSpanAndAdvance(writer, span.Length);
890 Вызывает span.CopyTo(target)
```

<a id="sym-11575"></a>

## WriteFixedLengthBytes

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 898 · method

```
WriteFixedLengthBytes(this IMemoryWriter writer, ReadOnlySequence<byte> sequence)
```

AST · строки 898–902

```
900 Объявляет — Span<byte> span = GetSpanAndAdvance(writer, (int)sequence.Length);
901 Вызывает sequence.CopyTo(span)
```

<a id="sym-11576"></a>

## WriteList

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 910 · method

```
WriteList(this IMemoryWriter writer, IReadOnlyList<T> list, Action<T> writeItem)
```

AST · строки 910–913

```
912 Вызывает WriteVariableLengthArray(writer, list, writeItem)
```

<a id="sym-11577"></a>

## WriteList

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 921 · method

```
WriteList(this IMemoryWriter writer, IReadOnlyList<T> list, Action<IMemoryWriter, T> writeItem)
```

AST · строки 921–924

```
923 Вызывает WriteVariableLengthArray(writer, list, writeItem)
```

<a id="sym-11578"></a>

## WriteVariableLengthBytes

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 931 · method

```
WriteVariableLengthBytes(this IMemoryWriter writer, ReadOnlySpan<byte> bytes)
```

AST · строки 931–937

```
933 Объявляет — int lengthBytes = VarInt.MeasureUnsigned(bytes.Length);
934 Объявляет — Span<byte> span = GetSpanAndAdvance(writer, lengthBytes + bytes.Length);
935 Вызывает VarInt.WriteUnsigned(span, bytes.Length)
936 Вызывает bytes.CopyTo(span[lengthBytes..])
```

<a id="sym-11579"></a>

## WriteVariableLengthBytes

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 944 · method

```
WriteVariableLengthBytes(this IMemoryWriter writer, ReadOnlySequence<byte> sequence)
```

AST · строки 944–950

```
946 Объявляет — int lengthBytes = VarInt.MeasureUnsigned((int)sequence.Length);
947 Объявляет — Span<byte> span = GetSpanAndAdvance(writer, (int)(lengthBytes + sequence.Length));
948 Вызывает VarInt.WriteUnsigned(span, (int)sequence.Length)
949 Вызывает sequence.CopyTo(span[lengthBytes..])
```

<a id="sym-11580"></a>

## WriteVariableLengthBytesWithInt32Length

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 957 · method

```
WriteVariableLengthBytesWithInt32Length(this IMemoryWriter writer, ReadOnlySpan<byte> bytes)
```

AST · строки 957–961

```
959 Вызывает writer.WriteInt32(bytes.Length)
960 Вызывает writer.WriteFixedLengthBytes(bytes)
```

<a id="sym-11581"></a>

## WriteVariableLengthArray

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 969 · method

```
WriteVariableLengthArray(this IMemoryWriter writer, IReadOnlyList<T> list, Action<T> writeItem)
```

AST · строки 969–973

```
971 Вызывает writer.WriteUnsignedVarInt(list.Count)
972 Вызывает WriteFixedLengthArray(writer, list, writeItem)
```

<a id="sym-11582"></a>

## WriteVariableLengthArray

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 981 · method

```
WriteVariableLengthArray(this IMemoryWriter writer, IReadOnlyList<T> list, Action<IMemoryWriter, T> writeItem)
```

AST · строки 981–985

```
983 Вызывает writer.WriteUnsignedVarInt(list.Count)
984 Вызывает WriteFixedLengthArray(writer, list, writeItem)
```

<a id="sym-11583"></a>

## WriteVariableLengthArrayWithInt32Length

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 993 · method

```
WriteVariableLengthArrayWithInt32Length(this IMemoryWriter writer, T[] array, Action<T> writeItem)
```

AST · строки 993–997

```
995 Вызывает WriteInt32(writer, array.Length)
996 Вызывает WriteFixedLengthArray(writer, array, writeItem)
```

<a id="sym-11584"></a>

## WriteFixedLengthArray

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 1006 · method

```
WriteFixedLengthArray(this IMemoryWriter writer, IReadOnlyList<T> list, Action<T> writeItem)
```

AST · строки 1006–1012

```
1008 Цикл — for (int idx = 0; idx < list.Count; idx++)
1010   Вызывает writeItem(list[idx])
```

<a id="sym-11585"></a>

## WriteFixedLengthArray

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 1019 · method

```
WriteFixedLengthArray(this IMemoryWriter writer, IReadOnlyList<T> list, Action<IMemoryWriter, T> writeItem)
```

AST · строки 1019–1025

```
1021 Цикл — for (int idx = 0; idx < list.Count; idx++)
1023   Вызывает writeItem(writer, list[idx])
```

<a id="sym-11586"></a>

## WriteString

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 1066 · method

```
WriteString(this IMemoryWriter writer, string str)
```

AST · строки 1066–1066

```
1066 Результат выражения — WriteString(writer, str, Encoding.UTF8)
```

<a id="sym-11587"></a>

## WriteString

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 1074 · method

```
WriteString(this IMemoryWriter writer, string str, Encoding encoding)
```

AST · строки 1074–1084

```
1076 Объявляет — int stringBytes = encoding.GetByteCount(str);
1077 Объявляет — int lengthBytes = VarInt.MeasureUnsigned(stringBytes);
1079 Объявляет — Span<byte> span = writer.GetSpan(lengthBytes + stringBytes);
1080 Вызывает VarInt.WriteUnsigned(span, stringBytes)
1081 Вызывает encoding.GetBytes(str, span[lengthBytes..])
1083 Вызывает writer.Advance(lengthBytes + stringBytes)
```

<a id="sym-11588"></a>

## WriteOptionalString

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 1091 · method

```
WriteOptionalString(this IMemoryWriter writer, string? str)
```

AST · строки 1091–1091

```
1091 Результат выражения — WriteOptionalString(writer, str, Encoding.UTF8)
```

<a id="sym-11589"></a>

## WriteOptionalString

Source/Programs/Shared/EpicGames.Core/MemoryWriter.cs, строка 1099 · method

```
WriteOptionalString(this IMemoryWriter writer, string? str, Encoding encoding)
```

AST · строки 1099–1119

```
1101 Если str == null
1103   Объявляет — Span<byte> span = writer.GetSpan(1);
1104   Записывает в span[0] значение 0
1106   Вызывает writer.Advance(1)
1109 Иначе
1110   Объявляет — int stringBytes = encoding.GetByteCount(str);
1111   Объявляет — int lengthBytes = VarInt.MeasureUnsigned(stringBytes + 1);
1113   Объявляет — Span<byte> span = writer.GetSpan(lengthBytes + stringBytes);
1114   Вызывает VarInt.WriteUnsigned(span, stringBytes + 1)
1115   Вызывает encoding.GetBytes(str, span[lengthBytes..])
1117   Вызывает writer.Advance(lengthBytes + stringBytes)
```

<a id="sym-11590"></a>

## MemoryWriterStream

Source/Programs/Shared/EpicGames.Core/MemoryWriterStream.cs, строка 19 · method

```
MemoryWriterStream(IMemoryWriter writer)
```

Границы Ctags · строки 19–22

```
21 Записывает в _writer значение writer
```

<a id="sym-11591"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/MemoryWriterStream.cs, строка 40 · method

```
Flush()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-11592"></a>

## Read

Source/Programs/Shared/EpicGames.Core/MemoryWriterStream.cs, строка 43 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 43–43

```
43 Результат выражения — throw new NotSupportedException()
```

<a id="sym-11593"></a>

## Seek

Source/Programs/Shared/EpicGames.Core/MemoryWriterStream.cs, строка 46 · method

```
Seek(long offset, SeekOrigin origin)
```

AST · строки 46–46

```
46 Результат выражения — throw new NotSupportedException()
```

<a id="sym-11594"></a>

## SetLength

Source/Programs/Shared/EpicGames.Core/MemoryWriterStream.cs, строка 49 · method

```
SetLength(long value)
```

AST · строки 49–49

```
49 Результат выражения — throw new NotSupportedException()
```

<a id="sym-11595"></a>

## Write

Source/Programs/Shared/EpicGames.Core/MemoryWriterStream.cs, строка 52 · method

```
Write(ReadOnlySpan<byte> buffer)
```

AST · строки 52–65

```
54 Цикл с условием — while (buffer.Length > 0)
56   Объявляет — Memory<byte> current = _writer.GetMemory();
58   Объявляет — int copyLength = Math.Min(current.Length, buffer.Length);
59   Вызывает buffer.Slice(0, copyLength).CopyTo(current.Span)
60   Вызывает _writer.Advance(copyLength)
61   Обновляет _length операцией += с copyLength
63   Записывает в buffer значение buffer.Slice(copyLength)
```

<a id="sym-11596"></a>

## Write

Source/Programs/Shared/EpicGames.Core/MemoryWriterStream.cs, строка 68 · method

```
Write(byte[] buffer, int offset, int count)
```

AST · строки 68–68

```
68 Результат выражения — Write(buffer.AsSpan(offset, count))
```

<a id="sym-11597"></a>

## ForAsync

Source/Programs/Shared/EpicGames.Core/ParallelTask.cs, строка 24 · method

```
ForAsync(int fromInclusive, int toExclusive, Action<int> action)
```

AST · строки 24–27

```
26 Возвращает ForEachAsync(Enumerable.Range(fromInclusive, toExclusive - fromInclusive), action)
```

<a id="sym-11598"></a>

## ForEachAsync

Source/Programs/Shared/EpicGames.Core/ParallelTask.cs, строка 37 · method

```
ForEachAsync(IEnumerable<T> collection, Action<T> action)
```

AST · строки 37–50

```
39 Объявляет — ExecutionDataflowBlockOptions options = new();
40 Записывает в options.MaxDegreeOfParallelism значение DataflowBlockOptions.Unbounded
42 Объявляет — ActionBlock<T> actions = new(action, options);
43 Перебор — foreach (T item in collection)
45   Вызывает actions.Post(item)
47 Вызывает actions.Complete()
49 Возвращает actions.Completion
```

<a id="sym-11599"></a>

## ForEachAsync

Source/Programs/Shared/EpicGames.Core/ParallelTask.cs, строка 61 · method

```
ForEachAsync(IEnumerable<T> collection, Func<T, Task> action, int maxDegreeOfParallelism)
```

AST · строки 61–74

```
63 Объявляет — ExecutionDataflowBlockOptions options = new();
64 Записывает в options.MaxDegreeOfParallelism значение maxDegreeOfParallelism
66 Объявляет — ActionBlock<T> actions = new(action, options);
67 Перебор — foreach (T item in collection)
69   Вызывает actions.Post(item)
71 Вызывает actions.Complete()
73 Возвращает actions.Completion
```

<a id="sym-11600"></a>

## OpenProcess

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 26 · method

```
OpenProcess(uint dwDesiredAccess, bool bInheritHandle, uint processId)
```

Явное объявление · строки 26–26

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11601"></a>

## TerminateProcess

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 30 · method

```
TerminateProcess(SafeProcessHandle hProcess, uint uExitCode)
```

Явное объявление · строки 30–30

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11602"></a>

## QueryFullProcessImageName

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 34 · method

```
QueryFullProcessImageName([In] SafeProcessHandle hProcess, [In] int dwFlags, [Out] StringBuilder lpExeName, ref int lpdwSize)
```

Явное объявление · строки 34–34

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11603"></a>

## EnumProcesses

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 38 · method

```
EnumProcesses([MarshalAs(UnmanagedType.LPArray, ArraySubType = UnmanagedType.U4)][In][Out] uint[] processIds, int arraySizeBytes, [MarshalAs(UnmanagedType.U4)] out int bytesCopied)
```

Явное объявление · строки 38–38

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11604"></a>

## WaitForMultipleObjects

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 43 · method

```
WaitForMultipleObjects(int nCount, IntPtr[] lpHandles, bool bWaitAll, uint dwMilliseconds)
```

Явное объявление · строки 43–43

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11605"></a>

## NtQueryInformationProcess

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 68 · method

```
NtQueryInformationProcess(IntPtr processHandle, int processInformationClass, ref ProcessBasicInformation processInformation, int processInformationLength, out int returnLength)
```

Явное объявление · строки 68–68

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11606"></a>

## ReadProcessMemory

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 71 · method

```
ReadProcessMemory( IntPtr hProcess, IntPtr lpBaseAddress, byte[] lpBuffer, int dwSize, out int lpNumberOfBytesRead)
```

Явное объявление · строки 71–71

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11607"></a>

## ReadProcessMemory

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 79 · method

```
ReadProcessMemory( IntPtr hProcess, IntPtr lpBaseAddress, ref IntPtr lpBuffer, int dwSize, out int lpNumberOfBytesRead)
```

Явное объявление · строки 79–79

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11608"></a>

## TerminateProcesses

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 93 · method

```
TerminateProcesses(Predicate<FileReference> predicate, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 93–103

```
95 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
97   Возвращает TerminateProcessesWin32(predicate, logger, cancellationToken)
100 Иначе
101   Возвращает TerminateProcessesGenericPlatform(predicate, logger, cancellationToken)
```

<a id="sym-11609"></a>

## TerminateProcessesWin32

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 113 · method

```
TerminateProcessesWin32(Predicate<FileReference> predicate, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 113–198

```
115 Объявляет — Dictionary<int, int> processToCount = [];
116 Цикл — for (; ; )
118   Вызывает cancellationToken.ThrowIfCancellationRequested()
121   Объявляет — int numProcessIds;
122   Объявляет — uint[] processIds = new uint[512];
123   Цикл — for (; ; )
125     Объявляет — int maxBytes = processIds.Length * sizeof(uint);
126     Объявляет — int numBytes = 0;
127     Если !EnumProcesses(processIds, maxBytes, out numBytes)
129       Выбрасывает исключение — throw new Win32ExceptionWithCode("Unable to enumerate processes");
131     Если numBytes < maxBytes
133       Записывает в numProcessIds значение numBytes / sizeof(uint)
134       Выходит из ближайшего цикла или switch — break;
136     Записывает в processIds значение new uint[processIds.Length + 256]
140   Объявляет — List<SafeProcessHandle> waitHandles = [];
141   Защищённый блок — try
144     Перебор — foreach (uint processId in processIds)
146       Объявляет — SafeProcessHandle handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_TERMINATE, false, processId);
147       Защищённый блок — try
149         Если !handle.IsInvalid
151           Объявляет — int characters = 260;
152           Объявляет — StringBuilder buffer = new(characters);
153           Если QueryFullProcessImageName(handle, 0, buffer, ref characters) > 0
155             Объявляет — FileReference imageFile = new(buffer.ToString(0, characters));
156             Если predicate(imageFile)
158               Вызывает logger.LogInformation("Terminating {ImageName} ({ProcessId})", imageFile, processId)
159               Если TerminateProcess(handle, 9)
161                 Вызывает waitHandles.Add(handle)
164               Иначе
165                 Вызывает logger.LogInformation("Failed call to TerminateProcess ({Code})", Marshal.GetLastWin32Error())
167               Вызывает handle.SetHandleAsInvalid()
172       finally
174         Вызывает handle.Dispose()
179     Если waitHandles.Count == 0
181       Возвращает true
185     Если WaitForMultipleObjects(waitHandles.Count, [.. waitHandles.Select(x => x.DangerousGetHandle())], true, 10 * 1000) == WAIT_FAILED
187       Вызывает logger.LogInformation("Failed call to WaitForMultipleObjects ({Code})", Marshal.GetLastWin32Error())
190   finally
192     Перебор — foreach (SafeProcessHandle waitHandle in waitHandles)
194       Вызывает waitHandle.Close()
```

<a id="sym-11610"></a>

## TerminateProcessesGenericPlatform

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 207 · method

```
TerminateProcessesGenericPlatform(Predicate<FileReference> predicate, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 207–284

```
209 Объявляет — bool result = true;
210 Объявляет — Dictionary<(int, DateTime), int> processToCount = [];
211 Цикл — for (; ; )
213   Вызывает cancellationToken.ThrowIfCancellationRequested()
215   Объявляет — bool bNoMatches = true;
218   Объявляет — Process[] processes = Process.GetProcesses();
219   Перебор — foreach (Process process in processes)
222     Объявляет — FileReference? imageFile;
223     Защищённый блок — try
225       Записывает в imageFile значение new FileReference(process.MainModule!.FileName!)
227       Обработчик исключения — catch
229         Записывает в imageFile значение null
233     Если imageFile != null && predicate(imageFile)
236       Объявляет — (int, DateTime) uniqueId;
237       Защищённый блок — try
239         Записывает в uniqueId значение (process.Id, process.StartTime)
241         Обработчик исключения — catch
243           Записывает в uniqueId значение (process.Id, DateTime.MinValue)
247       Объявляет — const int MaxCount = 5;
248       Если !processToCount.TryGetValue(uniqueId, out int count) || count < MaxCount
250         Записывает в bNoMatches значение false
251         Защищённый блок — try
253           Вызывает logger.LogInformation("Terminating {ImageName} ({ProcessId})", imageFile, process.Id)
254           Вызывает process.Kill(true)
255           Если !process.WaitForExit(5 * 1000)
257             Вызывает logger.LogInformation("Termination still pending; will retry...")
260           Обработчик исключения — catch (Exception ex)
262             Операция — count++
263             Если count > 1
265               Вызывает logger.LogInformation(ex, "Exception while querying basic process info for pid {ProcessId}; will retry.", process.Id)
267             Иначе
267               Если count == MaxCount
269                 Вызывает logger.LogWarning(ex, "Unable to terminate process {ImageFile} ({ProcessId}): {Message}", imageFile, process.Id, ex.Message)
270                 Записывает в result значение false
272             Записывает в processToCount[uniqueId] значение count
279   Если bNoMatches
281     Возвращает result
```

<a id="sym-11611"></a>

## GetParentProcess

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 291 · method

```
GetParentProcess(Process process)
```

AST · строки 291–301

```
293 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
295   Возвращает GetParentProcessWin32(process)
298 Иначе
299   Выбрасывает исключение — throw new PlatformNotSupportedException();
```

<a id="sym-11612"></a>

## GetParentProcessWin32

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 304 · method

```
GetParentProcessWin32(Process process)
```

AST · строки 304–318

```
306 Защищённый блок — try
308   Объявляет — ProcessBasicInformation pbi = new();
309   Если NtQueryInformationProcess(process.Handle, 0, ref pbi, Marshal.SizeOf(pbi), out _) == 0
311     Возвращает Process.GetProcessById(pbi._inheritedFromUniqueProcessId.ToInt32())
314   Обработчик исключения — catch (Exception)
317 Возвращает null
```

<a id="sym-11613"></a>

## GetAncestorProcesses

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 325 · method

```
GetAncestorProcesses(Process process)
```

AST · строки 325–335

```
327 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
329   Возвращает GetAncestorProcessesWin32(process)
332 Иначе
333   Выбрасывает исключение — throw new PlatformNotSupportedException();
```

<a id="sym-11614"></a>

## GetAncestorProcessesWin32

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 338 · method

```
GetAncestorProcessesWin32(Process process)
```

AST · строки 338–346

```
340 Объявляет — Process? parentProcess = GetParentProcess(process);
341 Цикл с условием — while (parentProcess != null)
343   Передаёт управление итератору — yield return parentProcess;
344   Записывает в parentProcess значение GetParentProcess(parentProcess)
```

<a id="sym-11615"></a>

## GetProcessCommandLine

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 354 · method

```
GetProcessCommandLine(SafeProcessHandle hProcess)
```

AST · строки 354–372

```
356 Если hProcess == null || hProcess.IsInvalid
358   Возвращает null
361 Если !GetProcessBasicInfo(hProcess, out IntPtr pebBaseAddress, out _)
363   Возвращает null
366 Если pebBaseAddress == IntPtr.Zero
368   Возвращает null
371 Возвращает GetProcessCommandLineFromPeb(hProcess.DangerousGetHandle(), pebBaseAddress)
```

<a id="sym-11616"></a>

## GetProcessCommandLine

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 380 · method

```
GetProcessCommandLine(int processId)
```

AST · строки 380–391

```
382 Защищённый блок — try
384   Объявляет — using SafeProcessHandle hProcess = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION | PROCESS_VM_READ, false, (uint)processId);
385   Возвращает GetProcessCommandLine(hProcess)
387   Обработчик исключения — catch
389     Возвращает null
```

<a id="sym-11617"></a>

## GetProcessImageName

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 399 · method

```
GetProcessImageName(SafeProcessHandle hProcess)
```

AST · строки 399–413

```
401 Если hProcess == null || hProcess.IsInvalid
403   Возвращает null
406 Объявляет — int capacity = 260;
407 Объявляет — StringBuilder imageNameBuilder = new(capacity);
408 Если QueryFullProcessImageName(hProcess, 0, imageNameBuilder, ref capacity) > 0
410   Возвращает imageNameBuilder.ToString(0, capacity)
412 Возвращает null
```

<a id="sym-11618"></a>

## GetProcessImageName

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 421 · method

```
GetProcessImageName(int processId)
```

AST · строки 421–432

```
423 Защищённый блок — try
425   Объявляет — using SafeProcessHandle hProcess = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, (uint)processId);
426   Возвращает GetProcessImageName(hProcess)
428   Обработчик исключения — catch
430     Возвращает null
```

<a id="sym-11619"></a>

## GetParentProcessId

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 440 · method

```
GetParentProcessId(SafeProcessHandle hProcess)
```

AST · строки 440–452

```
442 Если hProcess == null || hProcess.IsInvalid
444   Возвращает 0
447 Если GetProcessBasicInfo(hProcess, out _, out int parentPid)
449   Возвращает parentPid
451 Возвращает 0
```

<a id="sym-11620"></a>

## GetProcessBasicInfo

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 458 · method

```
GetProcessBasicInfo(SafeProcessHandle hProcess, out IntPtr pebBaseAddress, out int parentPid)
```

AST · строки 458–486

```
460 Записывает в pebBaseAddress значение IntPtr.Zero
461 Записывает в parentPid значение 0
463 Защищённый блок — try
465   Объявляет — ProcessBasicInformation pbi = new();
466   Объявляет — int status = NtQueryInformationProcess( hProcess.DangerousGetHandle(), ProcessBasicInformationClass, ref pbi, Marshal.SizeOf(pbi), out _);
473   Если status != 0
475     Возвращает false
478   Записывает в pebBaseAddress значение pbi._pebBaseAddress
479   Записывает в parentPid значение pbi._inheritedFromUniqueProcessId.ToInt32()
480   Возвращает true
482   Обработчик исключения — catch
484     Возвращает false
```

<a id="sym-11621"></a>

## GetProcessCommandLineFromPeb

Source/Programs/Shared/EpicGames.Core/ProcessUtils.cs, строка 492 · method

```
GetProcessCommandLineFromPeb(IntPtr hProcess, IntPtr pebBaseAddress)
```

AST · строки 492–562

```
494 Защищённый блок — try
499   Объявляет — int processParametersOffset = IntPtr.Size == 8 ? 0x20 : 0x10;
501   Объявляет — IntPtr processParametersPtr = IntPtr.Zero;
502   Если !ReadProcessMemory( hProcess, pebBaseAddress + processParametersOffset, ref processParametersPtr, IntPtr.Size, out _)
509     Возвращает null
515   Объявляет — int commandLineOffset = IntPtr.Size == 8 ? 0x70 : 0x40;
518   Объявляет — byte[] unicodeStringBytes = new byte[Marshal.SizeOf<UnicodeString>()];
519   Если !ReadProcessMemory( hProcess, processParametersPtr + commandLineOffset, unicodeStringBytes, unicodeStringBytes.Length, out _)
526     Возвращает null
529   Объявляет — GCHandle handle = GCHandle.Alloc(unicodeStringBytes, GCHandleType.Pinned);
530   Защищённый блок — try
532     Объявляет — UnicodeString unicodeString = Marshal.PtrToStructure<UnicodeString>(handle.AddrOfPinnedObject());
534     Если unicodeString._length == 0 || unicodeString._buffer == IntPtr.Zero
536       Возвращает null
540     Объявляет — byte[] commandLineBytes = new byte[unicodeString._length];
541     Если !ReadProcessMemory( hProcess, unicodeString._buffer, commandLineBytes, commandLineBytes.Length, out _)
548       Возвращает null
551     Возвращает Encoding.Unicode.GetString(commandLineBytes)
553   finally
555     Вызывает handle.Free()
558   Обработчик исключения — catch
560     Возвращает null
```

<a id="sym-11622"></a>

## ProgressValue

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 20 · method

```
ProgressValue()
```

Границы Ctags · строки 20–23

```
22 Вызывает Clear()
```

<a id="sym-11623"></a>

## Clear

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 28 · method

```
Clear()
```

AST · строки 28–34

```
30 Записывает в _state значение new Tuple<string, float>("Starting...", 0.0f)
32 Вызывает _ranges.Clear()
33 Вызывает _ranges.Push(new Tuple<float, float>(0.0f, 1.0f))
```

<a id="sym-11624"></a>

## Set

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 45 · method

```
Set(string message)
```

AST · строки 45–51

```
47 Если _ranges.Count == 1
49   Записывает в _state значение new Tuple<string, float>(message, _state.Item2)
```

<a id="sym-11625"></a>

## Set

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 58 · method

```
Set(string message, float fraction)
```

AST · строки 58–68

```
60 Если _ranges.Count == 1
62   Записывает в _state значение new Tuple<string, float>(message, RelativeToAbsoluteFraction(fraction))
65 Иначе
66   Записывает в _state значение new Tuple<string, float>(_state.Item1, RelativeToAbsoluteFraction(fraction))
```

<a id="sym-11626"></a>

## Set

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 74 · method

```
Set(float fraction)
```

AST · строки 74–77

```
76 Записывает в _state значение new Tuple<string, float>(_state.Item1, RelativeToAbsoluteFraction(fraction))
```

<a id="sym-11627"></a>

## Increment

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 83 · method

```
Increment(float fraction)
```

AST · строки 83–86

```
85 Вызывает Set(_state.Item2 + RelativeToAbsoluteFraction(fraction))
```

<a id="sym-11628"></a>

## Push

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 92 · method

```
Push(float maxFraction)
```

AST · строки 92–95

```
94 Вызывает _ranges.Push(new Tuple<float, float>(_state.Item2, RelativeToAbsoluteFraction(maxFraction)))
```

<a id="sym-11629"></a>

## Pop

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 100 · method

```
Pop()
```

AST · строки 100–106

```
102 Если _ranges.Count > 1
104   Записывает в _state значение new Tuple<string, float>(_state.Item1, _ranges.Pop().Item2)
```

<a id="sym-11630"></a>

## RelativeToAbsoluteFraction

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 108 · method

```
RelativeToAbsoluteFraction(float fraction)
```

AST · строки 108–112

```
110 Объявляет — Tuple<float, float> range = _ranges.Peek();
111 Возвращает range.Item1 + (range.Item2 - range.Item1) * fraction
```

<a id="sym-11631"></a>

## ParseLine

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 131 · method

```
ParseLine(string line, ProgressValue value)
```

AST · строки 131–173

```
133 Объявляет — string trimLine = line.Trim();
134 Если trimLine.StartsWith(DirectivePrefix, StringComparison.Ordinal)
137   Объявляет — bool skipLine = false;
138   Вызывает ProcessInternal(trimLine.Substring(DirectivePrefix.Length), ref skipLine, value)
139   Возвращает null
142 Иначе
143   Объявляет — bool skipLine = false;
144   Объявляет — string remainingLine = line;
147   Если trimLine.EndsWith(']')
149     Цикл — for (int lastIdx = trimLine.Length - 2; lastIdx >= 0 && trimLine[lastIdx] != ']'; lastIdx--)
151       Если trimLine[lastIdx] == '['
153         Объявляет — string directiveSubstring = trimLine.Substring(lastIdx + 1, trimLine.Length - lastIdx - 2);
154         Если directiveSubstring.StartsWith(DirectivePrefix, StringComparison.Ordinal)
156           Вызывает ProcessInternal(directiveSubstring.Substring(DirectivePrefix.Length), ref skipLine, value)
157           Записывает в remainingLine значение line.Substring(0, lastIdx).TrimEnd()
159         Выходит из ближайшего цикла или switch — break;
164   Если skipLine
166     Возвращает null
169   Иначе
170     Возвращает remainingLine
```

<a id="sym-11632"></a>

## ProcessInternal

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 175 · method

```
ProcessInternal(string line, ref bool skipLine, ProgressValue value)
```

AST · строки 175–221

```
177 Объявляет — List<string> tokens = ParseTokens(line);
178 Цикл — for (int tokenIdx = 0; tokenIdx < tokens.Count;)
180   Объявляет — float fraction;
181   Если ReadFraction(tokens, ref tokenIdx, out fraction)
183     Вызывает value.Set(fraction)
185   Иначе
185     Если tokens[tokenIdx] == "push"
187       Операция — tokenIdx++
188       Если ReadFraction(tokens, ref tokenIdx, out fraction)
190         Вызывает value.Push(fraction)
193     Иначе
193       Если tokens[tokenIdx] == "pop"
195         Операция — tokenIdx++
196         Вызывает value.Pop()
198       Иначе
198         Если tokens[tokenIdx] == "increment"
200           Операция — tokenIdx++
201           Если ReadFraction(tokens, ref tokenIdx, out fraction)
203             Вызывает value.Increment(fraction)
206         Иначе
206           Если tokens[tokenIdx] == "skipline"
208             Операция — tokenIdx++
209             Записывает в skipLine значение true
211           Иначе
211             Если tokens[tokenIdx].Length >= 2 && (tokens[tokenIdx][0] == '\'' || tokens[tokenIdx][0] == '\"') && tokens[tokenIdx].Last() == tokens[tokenIdx].First()
213               Объявляет — string message = tokens[tokenIdx++];
214               Вызывает value.Set(message.Substring(1, message.Length - 2))
217             Иначе
218               Операция — tokenIdx++
```

<a id="sym-11633"></a>

## ParseTokens

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 223 · method

```
ParseTokens(string line)
```

AST · строки 223–263

```
225 Объявляет — List<string> tokens = [];
226 Цикл — for (int idx = 0; ;)
229   Цикл с условием — while (idx < line.Length && Char.IsWhiteSpace(line[idx]))
231     Операция — idx++
233   Если idx == line.Length
235     Выходит из ближайшего цикла или switch — break;
239   Если Char.IsLetterOrDigit(line[idx])
241     Объявляет — int startIdx = idx++;
242     Цикл с условием — while (idx < line.Length && Char.IsLetterOrDigit(line[idx]))
244       Операция — idx++
246     Вызывает tokens.Add(line.Substring(startIdx, idx - startIdx))
248   Иначе
248     Если line[idx] == '\'' || line[idx] == '\"'
250       Объявляет — int startIdx = idx++;
251       Цикл с условием — while (idx < line.Length && line[idx] != line[startIdx])
253         Операция — idx++
255       Вызывает tokens.Add(line.Substring(startIdx, ++idx - startIdx))
258     Иначе
259       Вызывает tokens.Add(line.Substring(idx++, 1))
262 Возвращает tokens
```

<a id="sym-11634"></a>

## ReadFraction

Source/Programs/Shared/EpicGames.Core/ProgressTextReader.cs, строка 265 · method

```
ReadFraction(List<string> tokens, ref int tokenIdx, out float fraction)
```

AST · строки 265–293

```
268 Если tokenIdx + 2 <= tokens.Count && tokens[tokenIdx + 1] == "%"
270   Объявляет — int numerator;
271   Если Int32.TryParse(tokens[tokenIdx], out numerator)
273     Записывает в fraction значение (float)numerator / 100.0f
274     Обновляет tokenIdx операцией += с 2
275     Возвращает true
280 Если tokenIdx + 3 <= tokens.Count && tokens[tokenIdx + 1] == "/"
282   Объявляет — int numerator, denominator;
283   Если Int32.TryParse(tokens[tokenIdx], out numerator) && Int32.TryParse(tokens[tokenIdx + 2], out denominator)
285     Записывает в fraction значение (float)numerator / (float)denominator
286     Обновляет tokenIdx операцией += с 3
287     Возвращает true
291 Записывает в fraction значение 0.0f
292 Возвращает false
```

<a id="sym-11635"></a>

## Add

Source/Programs/Shared/EpicGames.Core/QueryStringBuilder.cs, строка 19 · method

```
Add(string key, string value)
```

AST · строки 19–28

```
21 Если _builder.Length > 0
23   Вызывает _builder.Append('&')
25 Вызывает _builder.Append(key)
26 Вызывает _builder.Append('=')
27 Вызывает _builder.Append(Uri.EscapeDataString(value))
```

<a id="sym-11636"></a>

## Add

Source/Programs/Shared/EpicGames.Core/QueryStringBuilder.cs, строка 33 · method

```
Add(string key, IEnumerable<string>? values)
```

AST · строки 33–42

```
35 Если values != null
37   Перебор — foreach (string value in values)
39     Вызывает Add(key, value)
```

<a id="sym-11637"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/QueryStringBuilder.cs, строка 45 · method

```
ToString()
```

AST · строки 45–45

```
45 Результат выражения — _builder.ToString()
```

<a id="sym-11638"></a>

## ReadOnlyHashSet

Source/Programs/Shared/EpicGames.Core/ReadOnlyHashSet.cs, строка 25 · method

```
ReadOnlyHashSet(HashSet<T> inner)
```

Границы Ctags · строки 25–28

```
27 Записывает в _inner значение inner
```

<a id="sym-11639"></a>

## ReadOnlyHashSet

Source/Programs/Shared/EpicGames.Core/ReadOnlyHashSet.cs, строка 34 · method

```
ReadOnlyHashSet(IEnumerable<T> elements)
```

Границы Ctags · строки 34–37

```
36 Записывает в _inner значение [.. elements]
```

<a id="sym-11640"></a>

## ReadOnlyHashSet

Source/Programs/Shared/EpicGames.Core/ReadOnlyHashSet.cs, строка 44 · method

```
ReadOnlyHashSet(IEnumerable<T> elements, IEqualityComparer<T> comparer)
```

Границы Ctags · строки 44–47

```
46 Записывает в _inner значение new HashSet<T>(elements, comparer)
```

<a id="sym-11641"></a>

## Contains

Source/Programs/Shared/EpicGames.Core/ReadOnlyHashSet.cs, строка 64 · method

```
Contains(T item)
```

AST · строки 64–67

```
66 Возвращает _inner.Contains(item)
```

<a id="sym-11642"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/ReadOnlyHashSet.cs, строка 73 · method

```
GetEnumerator()
```

AST · строки 73–76

```
75 Возвращает _inner.GetEnumerator()
```

<a id="sym-11643"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/ReadOnlyHashSet.cs, строка 82 · method

```
IEnumerable.GetEnumerator()
```

Границы Ctags · строки 82–85

```
84 Возвращает ((IEnumerable)_inner).GetEnumerator()
```

<a id="sym-11644"></a>

## operator ReadOnlyHashSet<T>

Source/Programs/Shared/EpicGames.Core/ReadOnlyHashSet.cs, строка 91 · method

```
operator ReadOnlyHashSet<T>(HashSet<T> hashSet)
```

Границы Ctags · строки 91–94

```
93 Возвращает new ReadOnlyHashSet<T>(hashSet)
```

<a id="sym-11645"></a>

## BinarySearch

Source/Programs/Shared/EpicGames.Core/ReadOnlyListExtensions.cs, строка 20 · method

```
BinarySearch(this IReadOnlyList<T> list, T item)
```

AST · строки 20–23

```
22 Возвращает BinarySearch(list, x => x, item, Comparer<T>.Default)
```

<a id="sym-11646"></a>

## BinarySearch

Source/Programs/Shared/EpicGames.Core/ReadOnlyListExtensions.cs, строка 33 · method

```
BinarySearch(this IReadOnlyList<T> list, T item, IComparer<T> comparer)
```

AST · строки 33–36

```
35 Возвращает BinarySearch(list, x => x, item, comparer)
```

<a id="sym-11647"></a>

## BinarySearch

Source/Programs/Shared/EpicGames.Core/ReadOnlyListExtensions.cs, строка 47 · method

```
BinarySearch(this IReadOnlyList<TItem> list, Func<TItem, TField> projection, TField item)
```

AST · строки 47–50

```
49 Возвращает BinarySearch(list, projection, item, Comparer<TField>.Default)
```

<a id="sym-11648"></a>

## BinarySearch

Source/Programs/Shared/EpicGames.Core/ReadOnlyListExtensions.cs, строка 62 · method

```
BinarySearch(this IReadOnlyList<TItem> list, Func<TItem, TField> projection, TField item, IComparer<TField> comparer)
```

AST · строки 62–85

```
64 Объявляет — int lowerBound = 0;
65 Объявляет — int upperBound = list.Count - 1;
66 Цикл с условием — while (lowerBound <= upperBound)
68   Объявляет — int idx = lowerBound + (upperBound - lowerBound) / 2;
70   Объявляет — int comparison = comparer.Compare(projection(list[idx]), item);
71   Если comparison == 0
73     Возвращает idx
75   Иначе
75     Если comparison < 0
77       Записывает в lowerBound значение idx + 1
80     Иначе
81       Записывает в upperBound значение idx - 1
84 Возвращает ~lowerBound
```

<a id="sym-11649"></a>

## ConvertAll

Source/Programs/Shared/EpicGames.Core/ReadOnlyListExtensions.cs, строка 95 · method

```
ConvertAll(this IReadOnlyList<TInput> input, Func<TInput, TOutput> convert)
```

AST · строки 95–103

```
97 Объявляет — List<TOutput> outputs = new(input.Count);
98 Цикл — for (int idx = 0; idx < input.Count; idx++)
100   Вызывает outputs.Add(convert(input[idx]))
102 Возвращает outputs
```

<a id="sym-11650"></a>

## FindIndex

Source/Programs/Shared/EpicGames.Core/ReadOnlyListExtensions.cs, строка 112 · method

```
FindIndex(this IReadOnlyList<T> list, Predicate<T> predicate)
```

AST · строки 112–124

```
114 Объявляет — int foundIndex = -1;
115 Цикл — for (int idx = 0; idx < list.Count; idx++)
117   Если predicate(list[idx])
119     Записывает в foundIndex значение idx
120     Выходит из ближайшего цикла или switch — break;
123 Возвращает foundIndex
```

<a id="sym-11651"></a>

## GetOffset

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 25 · method

```
GetOffset(int index)
```

Комментарий исходника

```
<summary>
Gets the offset of an element within the
</summary>
<param name="index">Index of the element to find</param>
<returns>Offset of the element within the underlying data stream</returns>
```

<a id="sym-11652"></a>

## UniformReadOnlyMemoryArray

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 44 · method

```
UniformReadOnlyMemoryArray(ReadOnlyMemory<byte> data, int elementSize)
```

Границы Ctags · строки 44–48

```
46 Записывает в Data значение data
47 Записывает в ElementSize значение elementSize
```

<a id="sym-11653"></a>

## Measure

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 53 · method

```
Measure(ReadOnlySpan<byte> span, int elementSize)
```

AST · строки 53–53

```
53 Результат выражения — sizeof(int) + (BinaryPrimitives.ReadInt32LittleEndian(span) * elementSize)
```

<a id="sym-11654"></a>

## GetOffset

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 59 · method

```
GetOffset(int index)
```

AST · строки 59–59

```
59 Результат выражения — sizeof(int) + (index * ElementSize)
```

<a id="sym-11655"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 73 · method

```
GetEnumerator()
```

AST · строки 73–79

```
75 Цикл — for (int offset = sizeof(int); offset < Data.Length; offset += ElementSize)
77   Передаёт управление итератору — yield return Data.Slice(offset, ElementSize);
```

<a id="sym-11656"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 82 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-11657"></a>

## JaggedReadOnlyMemoryArray

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 96 · method

```
JaggedReadOnlyMemoryArray(ReadOnlyMemory<byte> data)
```

Границы Ctags · строки 96–100

```
98 Записывает в data значение data.Slice(0, Measure(data.Span))
99 Записывает в Data значение data
```

<a id="sym-11658"></a>

## Measure

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 105 · method

```
Measure(ReadOnlySpan<byte> span)
```

AST · строки 105–109

```
107 Объявляет — int offset = BinaryPrimitives.ReadInt32LittleEndian(span);
108 Возвращает BinaryPrimitives.ReadInt32LittleEndian(span.Slice(offset - sizeof(int)))
```

<a id="sym-11659"></a>

## GetOffset

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 126 · method

```
GetOffset(int index)
```

AST · строки 126–126

```
126 Результат выражения — BinaryPrimitives.ReadInt32LittleEndian(Data.Span.Slice(index * 4))
```

<a id="sym-11660"></a>

## GetEnumerator

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 129 · method

```
GetEnumerator()
```

AST · строки 129–138

```
131 Объявляет — int offset = GetOffset(0);
132 Цикл — for (int index = 0; index < Count; index++)
134   Объявляет — int nextOffset = GetOffset(index + 1);
135   Передаёт управление итератору — yield return Data.Slice(offset, nextOffset - offset);
136   Записывает в offset значение nextOffset
```

<a id="sym-11661"></a>

## IEnumerable.GetEnumerator

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryArray.cs, строка 141 · method

```
IEnumerable.GetEnumerator()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-11662"></a>

## ReadOnlyMemoryStream

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryStream.cs, строка 22 · method

```
ReadOnlyMemoryStream(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 22–25

```
24 Записывает в _memory значение memory
```

<a id="sym-11663"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryStream.cs, строка 43 · method

```
Flush()
```

AST · строки 43–45

```
44 Пустое тело функции.
```

<a id="sym-11664"></a>

## Read

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryStream.cs, строка 48 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 48–54

```
50 Объявляет — int copyLength = Math.Min(count, (int)(_memory.Length - Position));
51 Вызывает _memory.Slice((int)Position, copyLength).CopyTo(buffer.AsMemory(offset, copyLength))
52 Обновляет Position операцией += с copyLength
53 Возвращает copyLength
```

<a id="sym-11665"></a>

## Seek

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryStream.cs, строка 57 · method

```
Seek(long offset, SeekOrigin origin)
```

AST · строки 57–74

```
59 Выбор ветви — switch (origin)
60   Операция — { case SeekOrigin.Begin: Position = offset; break; case SeekOrigin.Current: Position += offset; break; case SeekOrigin.End: Position = _memory.Length + offset; break; default: throw new ArgumentException(null, nameof(origin)); }
73 Возвращает Position
```

<a id="sym-11666"></a>

## SetLength

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryStream.cs, строка 77 · method

```
SetLength(long value)
```

AST · строки 77–77

```
77 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-11667"></a>

## Write

Source/Programs/Shared/EpicGames.Core/ReadOnlyMemoryStream.cs, строка 80 · method

```
Write(byte[] buffer, int offset, int count)
```

AST · строки 80–80

```
80 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-11668"></a>

## Segment

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceBuilder.cs, строка 30 · method

```
Segment(long runningIndex, ReadOnlyMemory<T> memory)
```

Границы Ctags · строки 30–34

```
32 Записывает в RunningIndex значение runningIndex
33 Записывает в Memory значение memory
```

<a id="sym-11669"></a>

## SetNext

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceBuilder.cs, строка 36 · method

```
SetNext(Segment next)
```

AST · строки 36–39

```
38 Записывает в Next значение next
```

<a id="sym-11670"></a>

## Create

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceBuilder.cs, строка 54 · method

```
Create(IReadOnlyList<ReadOnlyMemory<T>> segments)
```

AST · строки 54–72

```
56 Если segments.Count == 0
58   Возвращает ReadOnlySequence<T>.Empty
61 Объявляет — Segment first = new(0, segments[0]);
62 Объявляет — Segment last = first;
64 Цикл — for (int idx = 1; idx < segments.Count; idx++)
66   Объявляет — Segment next = new(last.RunningIndex + last.Memory.Length, segments[idx]);
67   Вызывает last.SetNext(next)
68   Записывает в last значение next
71 Возвращает new ReadOnlySequence<T>(first, 0, last, last.Memory.Length)
```

<a id="sym-11671"></a>

## Append

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceBuilder.cs, строка 78 · method

```
Append(ReadOnlyMemory<T> memory)
```

AST · строки 78–85

```
80 Если memory.Length > 0
82   Вызывает _segments.Add(memory)
83   Обновляет Length операцией += с memory.Length
```

<a id="sym-11672"></a>

## Append

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceBuilder.cs, строка 91 · method

```
Append(ReadOnlySequence<T> sequence)
```

AST · строки 91–97

```
93 Перебор — foreach (ReadOnlyMemory<T> segment in sequence)
95   Вызывает Append(segment)
```

<a id="sym-11673"></a>

## Construct

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceBuilder.cs, строка 103 · method

```
Construct()
```

AST · строки 103–103

```
103 Результат выражения — Create(_segments)
```

<a id="sym-11674"></a>

## AsSingleSegment

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceBuilder.cs, строка 116 · method

```
AsSingleSegment(this ReadOnlySequence<T> sequence)
```

AST · строки 116–126

```
118 Если sequence.IsSingleSegment
120   Возвращает sequence.First
123 Иначе
124   Возвращает sequence.ToArray()
```

<a id="sym-11675"></a>

## ReadOnlySequenceStream

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceStream.cs, строка 28 · method

```
ReadOnlySequenceStream(ReadOnlySequence<byte> sequence)
```

Границы Ctags · строки 28–32

```
30 Записывает в _source значение sequence
31 Записывает в _remaining значение _source
```

<a id="sym-11676"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceStream.cs, строка 54 · method

```
Flush()
```

AST · строки 54–56

```
55 Пустое тело функции.
```

<a id="sym-11677"></a>

## Read

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceStream.cs, строка 59 · method

```
Read(Span<byte> buffer)
```

AST · строки 59–66

```
61 Объявляет — ReadOnlySpan<byte> firstSpan = _remaining.FirstSpan;
62 Объявляет — int copyLength = Math.Min(firstSpan.Length, buffer.Length);
63 Вызывает firstSpan.Slice(0, copyLength).CopyTo(buffer)
64 Записывает в _remaining значение _remaining.Slice(copyLength)
65 Возвращает copyLength
```

<a id="sym-11678"></a>

## Read

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceStream.cs, строка 69 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 69–69

```
69 Результат выражения — Read(buffer.AsSpan(offset, count))
```

<a id="sym-11679"></a>

## Seek

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceStream.cs, строка 72 · method

```
Seek(long offset, SeekOrigin origin)
```

AST · строки 72–89

```
74 Выбор ветви — switch (origin)
75   Операция — { case SeekOrigin.Begin: Position = offset; break; case SeekOrigin.Current: Position += offset; break; case SeekOrigin.End: Position = Length + offset; break; default: throw new ArgumentException(null, nameof(origin)); }
88 Возвращает Position
```

<a id="sym-11680"></a>

## SetLength

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceStream.cs, строка 92 · method

```
SetLength(long value)
```

AST · строки 92–92

```
92 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-11681"></a>

## Write

Source/Programs/Shared/EpicGames.Core/ReadOnlySequenceStream.cs, строка 95 · method

```
Write(byte[] buffer, int offset, int count)
```

AST · строки 95–95

```
95 Результат выражения — throw new InvalidOperationException()
```

<a id="sym-11682"></a>

## AddRef

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 17 · method

```
AddRef()
```

Комментарий исходника

```
<summary>
Increment the reference count and returns a new handle to it
</summary>
```

<a id="sym-11683"></a>

## AddRef

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 37 · method

```
AddRef()
```

Комментарий исходника

```
<inheritdoc cref="IRefCountedHandle.AddRef"/>
```

<a id="sym-11684"></a>

## IRefCountedHandle.AddRef

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 40 · method

```
IRefCountedHandle.AddRef()
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-11685"></a>

## Create

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 59 · method

```
Create(T target, IDisposable? owner)
```

AST · строки 59–62

```
61 Возвращает new RefCountedHandle<T>(target, owner)
```

<a id="sym-11686"></a>

## RefCountedHandle

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 92 · method

```
RefCountedHandle(T target, IDisposable? owner)
```

Границы Ctags · строки 92–96

```
94 Записывает в _refCountedDisposer значение new RefCountedDisposer(owner)
95 Записывает в _target значение target
```

<a id="sym-11687"></a>

## RefCountedHandle

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 98 · method

```
RefCountedHandle(T value, RefCountedDisposer disposer)
```

Границы Ctags · строки 98–102

```
100 Записывает в _refCountedDisposer значение disposer
101 Записывает в _target значение value
```

<a id="sym-11688"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 105 · method

```
Dispose()
```

AST · строки 105–112

```
107 Если _refCountedDisposer != null
109   Вызывает _refCountedDisposer.Release()
110   Записывает в _target значение default!
```

<a id="sym-11689"></a>

## AddRef

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 115 · method

```
AddRef()
```

AST · строки 115–121

```
117 Вызывает ObjectDisposedException.ThrowIf(_refCountedDisposer == null, typeof(RefCountedHandle<T>).Name)
119 Вызывает _refCountedDisposer.AddRef()
120 Возвращает new RefCountedHandle<T>(Target, _refCountedDisposer)
```

<a id="sym-11690"></a>

## AddRef

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 150 · method

```
AddRef()
```

AST · строки 150–150

```
150 Результат выражения — Interlocked.Increment(ref _value)
```

<a id="sym-11691"></a>

## Release

Source/Programs/Shared/EpicGames.Core/RefCountedHandle.cs, строка 156 · method

```
Release()
```

AST · строки 156–165

```
158 Объявляет — int count = Interlocked.Decrement(ref _value);
159 Если count == 0
161   Вызывает _owner?.Dispose()
162   Записывает в _owner значение null
164 Возвращает count
```

<a id="sym-11692"></a>

## RegistryConfigurationSource

Source/Programs/Shared/EpicGames.Core/RegistryConfigurationSource.cs, строка 30 · method

```
RegistryConfigurationSource(RegistryKey baseKey, string keyPath, string baseConfigName, Func<string, bool>? filter = null)
```

Границы Ctags · строки 30–36

```
32 Записывает в _baseKey значение baseKey
33 Записывает в _keyPath значение keyPath
34 Записывает в _baseConfigName значение baseConfigName
35 Записывает в _filter значение filter
```

<a id="sym-11693"></a>

## GetRegistryKey

Source/Programs/Shared/EpicGames.Core/RegistryConfigurationSource.cs, строка 42 · method

```
GetRegistryKey()
```

AST · строки 42–42

```
42 Результат выражения — _baseKey + "\\" + _keyPath
```

<a id="sym-11694"></a>

## RegistryConfigProvider

Source/Programs/Shared/EpicGames.Core/RegistryConfigurationSource.cs, строка 56 · method

```
RegistryConfigProvider(RegistryKey baseKey, string keyPath, string baseConfigName, Func<string, bool>? filter)
```

Границы Ctags · строки 56–62

```
58 Записывает в _baseKey значение baseKey
59 Записывает в _keyPath значение keyPath
60 Записывает в _baseConfigName значение baseConfigName
61 Записывает в _filter значение filter
```

<a id="sym-11695"></a>

## Load

Source/Programs/Shared/EpicGames.Core/RegistryConfigurationSource.cs, строка 64 · method

```
Load()
```

AST · строки 64–72

```
66 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
68   Объявляет — Dictionary<string, string?> data = [];
69   Вызывает GetValues(_baseKey, _keyPath, _baseConfigName, _filter, data)
70   Записывает в Data значение data
```

<a id="sym-11696"></a>

## GetValues

Source/Programs/Shared/EpicGames.Core/RegistryConfigurationSource.cs, строка 75 · method

```
GetValues(RegistryKey baseKey, string keyPath, string baseConfigName, Func<string, bool>? filter, Dictionary<string, string?> data)
```

AST · строки 75–100

```
77 Объявляет — using RegistryKey? registryKey = baseKey.OpenSubKey(keyPath);
78 Если registryKey != null
80   Объявляет — string[] subKeyNames = registryKey.GetSubKeyNames();
81   Перебор — foreach (string subKeyName in subKeyNames)
83     Вызывает GetValues(registryKey, subKeyName, $"{baseConfigName}:{subKeyName}", filter, data)
86   Объявляет — string[] valueNames = registryKey.GetValueNames();
87   Перебор — foreach (string valueName in valueNames)
89     Объявляет — object? value = registryKey.GetValue(valueName);
90     Если value != null
92       Объявляет — string name = $"{baseConfigName}:{valueName}";
93       Если filter == null || filter(name)
95         Записывает в data[name] значение value.ToString()
```

<a id="sym-11697"></a>

## GetModuleHandle

Source/Programs/Shared/EpicGames.Core/RuntimePlatform.cs, строка 67 · method

```
GetModuleHandle(string lpModuleName)
```

Явное объявление · строки 67–67

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11698"></a>

## GetProcAddress

Source/Programs/Shared/EpicGames.Core/RuntimePlatform.cs, строка 70 · method

```
GetProcAddress(IntPtr hModule, string procName)
```

Явное объявление · строки 70–70

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11699"></a>

## IsRunningOnWine

Source/Programs/Shared/EpicGames.Core/RuntimePlatform.cs, строка 75 · method

```
IsRunningOnWine()
```

AST · строки 75–83

```
77 Если OperatingSystem.IsWindows()
79   Объявляет — IntPtr ntdllHandle = GetModuleHandle("ntdll.dll");
80   Возвращает ntdllHandle.ToInt64() != 0 && GetProcAddress(ntdllHandle, "wine_get_version") != IntPtr.Zero
82 Возвращает false
```

<a id="sym-11700"></a>

## InitializeAndStart

Source/Programs/Shared/EpicGames.Core/ScopeProfiler.cs, строка 26 · method

```
InitializeAndStart(string programName, string hostAddress, int maxThreadCount)
```

AST · строки 26–26

```
26 Пустое тело функции.
```

<a id="sym-11701"></a>

## StopAndShutdown

Source/Programs/Shared/EpicGames.Core/ScopeProfiler.cs, строка 31 · method

```
StopAndShutdown()
```

AST · строки 31–31

```
31 Пустое тело функции.
```

<a id="sym-11702"></a>

## StartScope

Source/Programs/Shared/EpicGames.Core/ScopeProfiler.cs, строка 38 · method

```
StartScope(string name, bool bIsStall)
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-11703"></a>

## EndScope

Source/Programs/Shared/EpicGames.Core/ScopeProfiler.cs, строка 43 · method

```
EndScope()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-11704"></a>

## AddSpanAtTime

Source/Programs/Shared/EpicGames.Core/ScopeProfiler.cs, строка 55 · method

```
AddSpanAtTime(string name, ulong id, bool bStall, uint beginThreadId, uint endThreadId, ulong startTime, ulong endTime)
```

AST · строки 55–55

```
55 Пустое тело функции.
```

<a id="sym-11705"></a>

## Plot

Source/Programs/Shared/EpicGames.Core/ScopeProfiler.cs, строка 62 · method

```
Plot(string name, double value)
```

AST · строки 62–62

```
62 Пустое тело функции.
```

<a id="sym-11706"></a>

## FastTime

Source/Programs/Shared/EpicGames.Core/ScopeProfiler.cs, строка 68 · method

```
FastTime()
```

AST · строки 68–71

```
70 Возвращает 0
```

<a id="sym-11707"></a>

## GetCurrentThreadId

Source/Programs/Shared/EpicGames.Core/ScopeProfiler.cs, строка 77 · method

```
GetCurrentThreadId()
```

AST · строки 77–80

```
79 Возвращает 0
```

<a id="sym-11708"></a>

## Field

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 18 · method

```
Field(int pos, ReadOnlySpan<char> text)
```

Границы Ctags · строки 18–22

```
20 Записывает в Pos значение pos
21 Записывает в Text значение text
```

<a id="sym-11709"></a>

## SemVer

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 38 · method

```
SemVer(string text, int length)
```

Границы Ctags · строки 38–42

```
40 Записывает в _text значение text
41 Записывает в _length значение length
```

<a id="sym-11710"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 49 · method

```
Parse(string text)
```

AST · строки 49–57

```
51 Объявляет — SemVer result;
52 Если !TryParse(text, out result)
54   Выбрасывает исключение — throw new ArgumentException($"String '{text}' is not a valid semantic version string. See https://semver.org/.", nameof(text));
56 Возвращает result
```

<a id="sym-11711"></a>

## TryParse

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 65 · method

```
TryParse(string text, out SemVer semVer)
```

AST · строки 65–78

```
67 Объявляет — Match match = s_pattern.Match(text);
68 Если match.Success
70   Записывает в semVer значение new SemVer(text, match.Groups[1].Length)
71   Возвращает true
74 Иначе
75   Записывает в semVer значение default
76   Возвращает false
```

<a id="sym-11712"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 81 · method

```
GetHashCode()
```

AST · строки 81–81

```
81 Результат выражения — String.GetHashCode(_text.AsSpan(0, _length), StringComparison.Ordinal)
```

<a id="sym-11713"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 93 · method

```
ToString()
```

AST · строки 93–93

```
93 Результат выражения — _text
```

<a id="sym-11714"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 101 · method

```
Compare(SemVer lhs, SemVer rhs)
```

AST · строки 101–101

```
101 Результат выражения — Compare(lhs.Span, rhs.Span)
```

<a id="sym-11715"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 103 · method

```
Compare(ReadOnlySpan<char> lhs, ReadOnlySpan<char> rhs)
```

AST · строки 103–156

```
106 Объявляет — Field lhsField = GetField(lhs, 0);
107 Объявляет — Field rhsField = GetField(rhs, 0);
109 Объявляет — int diff = CompareNumericFields(lhsField.Text, rhsField.Text);
110 Если diff != 0
112   Возвращает diff
116 Записывает в lhsField значение GetField(lhs, lhsField.End + 1)
117 Записывает в rhsField значение GetField(rhs, rhsField.End + 1)
119 Записывает в diff значение CompareNumericFields(lhsField.Text, rhsField.Text)
120 Если diff != 0
122   Возвращает diff
126 Записывает в lhsField значение GetField(lhs, lhsField.End + 1)
127 Записывает в rhsField значение GetField(rhs, rhsField.End + 1)
129 Записывает в diff значение CompareNumericFields(lhsField.Text, rhsField.Text)
130 Если diff != 0
132   Возвращает diff
136 Если lhsField.End == lhs.Length || rhsField.End == rhs.Length
138   Возвращает ((lhsField.End == lhs.Length) ? 1 : 0) - ((rhsField.End == rhs.Length) ? 1 : 0)
142 Цикл с условием — while (lhsField.End < lhs.Length && rhsField.End < rhs.Length)
144   Записывает в lhsField значение GetField(lhs, lhsField.End + 1)
145   Записывает в rhsField значение GetField(rhs, rhsField.End + 1)
147   Записывает в diff значение CompareFields(lhsField.Text, rhsField.Text)
148   Если diff != 0
150     Возвращает diff
155 Возвращает ((lhsField.End == lhs.Length) ? 0 : 1) - ((rhsField.End == rhs.Length) ? 0 : 1)
```

<a id="sym-11716"></a>

## GetField

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 158 · method

```
GetField(ReadOnlySpan<char> text, int pos)
```

AST · строки 158–166

```
160 Объявляет — int end = pos + 1;
161 Цикл с условием — while (end < text.Length && text[end] != '.' && text[end] != '-' && text[end] != '+')
163   Операция — end++
165 Возвращает new Field(pos, text.Slice(pos, end - pos))
```

<a id="sym-11717"></a>

## CompareFields

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 168 · method

```
CompareFields(ReadOnlySpan<char> lhs, ReadOnlySpan<char> rhs)
```

AST · строки 168–183

```
175 Если IsNumeric(lhs)
177   Возвращает IsNumeric(rhs) ? CompareNumericFields(lhs, rhs) : -1
180 Иначе
181   Возвращает IsNumeric(rhs) ? +1 : lhs.SequenceCompareTo(rhs)
```

<a id="sym-11718"></a>

## CompareNumericFields

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 185 · method

```
CompareNumericFields(ReadOnlySpan<char> lhs, ReadOnlySpan<char> rhs)
```

AST · строки 185–188

```
187 Возвращает (lhs.Length == rhs.Length) ? lhs.SequenceCompareTo(rhs) : (lhs.Length - rhs.Length)
```

<a id="sym-11719"></a>

## IsNumeric

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 190 · method

```
IsNumeric(ReadOnlySpan<char> field)
```

AST · строки 190–200

```
192 Цикл — for (int i = 0; i < field.Length; i++)
194   Если field[i] < '0' || field[i] > '9'
196     Возвращает false
199 Возвращает true
```

<a id="sym-11720"></a>

## operator ==

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 205 · method

```
operator ==(SemVer lhs, SemVer rhs)
```

Комментарий исходника

```
<summary>
Compares two versions for equality
</summary>
```

<a id="sym-11721"></a>

## operator !=

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 210 · method

```
operator !=(SemVer lhs, SemVer rhs)
```

Комментарий исходника

```
<summary>
Compares two versions for inequality
</summary>
```

<a id="sym-11722"></a>

## operator <

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 215 · method

```
operator <(SemVer lhs, SemVer rhs)
```

Комментарий исходника

```
<summary>
Tests if one version has lower precedence than another
</summary>
```

<a id="sym-11723"></a>

## operator >=

Source/Programs/Shared/EpicGames.Core/SemVer.cs, строка 230 · method

```
operator >=(SemVer lhs, SemVer rhs)
```

Комментарий исходника

```
<summary>
Tests if one version has greater or equal precedence to another
</summary>
```

<a id="sym-11724"></a>

## ReleaseWrapper

Source/Programs/Shared/EpicGames.Core/SemaphoreSlimExtensions.cs, строка 19 · method

```
ReleaseWrapper(SemaphoreSlim semaphore)
```

Границы Ctags · строки 19–23

```
21 Записывает в _semaphore значение semaphore
22 Записывает в _disposed значение 0
```

<a id="sym-11725"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/SemaphoreSlimExtensions.cs, строка 25 · method

```
Dispose()
```

AST · строки 25–31

```
27 Если Interlocked.CompareExchange(ref _disposed, 1, 0) == 0
29   Вызывает _semaphore.Release()
```

<a id="sym-11726"></a>

## WaitDisposable

Source/Programs/Shared/EpicGames.Core/SemaphoreSlimExtensions.cs, строка 40 · method

```
WaitDisposable(this SemaphoreSlim semaphore, CancellationToken cancellationToken = default)
```

AST · строки 40–44

```
42 Вызывает semaphore.Wait(cancellationToken)
43 Возвращает new ReleaseWrapper(semaphore)
```

<a id="sym-11727"></a>

## WaitDisposableAsync

Source/Programs/Shared/EpicGames.Core/SemaphoreSlimExtensions.cs, строка 52 · method

```
WaitDisposableAsync(this SemaphoreSlim semaphore, CancellationToken cancellationToken = default)
```

AST · строки 52–56

```
54 Операция — await semaphore.WaitAsync(cancellationToken).ConfigureAwait(false)
55 Возвращает new ReleaseWrapper(semaphore)
```

<a id="sym-11728"></a>

## Sha1Hash

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 44 · method

```
Sha1Hash(ReadOnlySpan<byte> span)
```

Границы Ctags · строки 44–47

```
46 Пустое тело функции.
```

<a id="sym-11729"></a>

## Sha1Hash

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 55 · method

```
Sha1Hash(ulong a, ulong b, uint c)
```

Границы Ctags · строки 55–60

```
57 Записывает в _a значение a
58 Записывает в _b значение b
59 Записывает в _c значение c
```

<a id="sym-11730"></a>

## Compute

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 67 · method

```
Compute(ReadOnlySpan<byte> data)
```

AST · строки 67–75

```
69 Объявляет — byte[] output = new byte[20];
70 Если !SHA1.TryHashData(data, output, out int bytesWritten) || bytesWritten != NumBytes
72   Выбрасывает исключение — throw new Exception("Unable to hash data");
74 Возвращает new Sha1Hash(output)
```

<a id="sym-11731"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 82 · method

```
Parse(string text)
```

AST · строки 82–85

```
84 Возвращает new Sha1Hash(StringUtils.ParseHexString(text))
```

<a id="sym-11732"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 92 · method

```
Parse(ReadOnlySpan<byte> text)
```

AST · строки 92–95

```
94 Возвращает new Sha1Hash(StringUtils.ParseHexString(text))
```

<a id="sym-11733"></a>

## CompareTo

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 98 · method

```
CompareTo(Sha1Hash other)
```

AST · строки 98–112

```
100 Если _a != other._a
102   Возвращает (_a < other._a) ? -1 : +1
104 Иначе
104   Если _b != other._b
106     Возвращает (_b < other._b) ? -1 : +1
109   Иначе
110     Возвращает (_c < other._c) ? -1 : +1
```

<a id="sym-11734"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 121 · method

```
GetHashCode()
```

AST · строки 121–121

```
121 Результат выражения — (int)_a
```

<a id="sym-11735"></a>

## ToUtf8String

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 124 · method

```
ToUtf8String()
```

AST · строки 124–124

```
124 Результат выражения — StringUtils.FormatUtf8HexString(ToByteArray())
```

<a id="sym-11736"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 127 · method

```
ToString()
```

AST · строки 127–127

```
127 Результат выражения — StringUtils.FormatHexString(ToByteArray())
```

<a id="sym-11737"></a>

## ToByteArray

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 133 · method

```
ToByteArray()
```

AST · строки 133–138

```
135 Объявляет — byte[] data = new byte[NumBytes];
136 Вызывает CopyTo(data)
137 Возвращает data
```

<a id="sym-11738"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 144 · method

```
CopyTo(Span<byte> span)
```

AST · строки 144–149

```
146 Вызывает BinaryPrimitives.WriteUInt64BigEndian(span, _a)
147 Вызывает BinaryPrimitives.WriteUInt64BigEndian(span[8..], _b)
148 Вызывает BinaryPrimitives.WriteUInt32BigEndian(span[16..], _c)
```

<a id="sym-11739"></a>

## operator ==

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 154 · method

```
operator ==(Sha1Hash a, Sha1Hash b)
```

Комментарий исходника

```
<summary>
Test two hash values for equality
</summary>
```

<a id="sym-11740"></a>

## operator !=

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 159 · method

```
operator !=(Sha1Hash a, Sha1Hash b)
```

Комментарий исходника

```
<summary>
Test two hash values for equality
</summary>
```

<a id="sym-11741"></a>

## operator >

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 164 · method

```
operator >(Sha1Hash a, Sha1Hash b)
```

Комментарий исходника

```
<summary>
Tests whether A > B
</summary>
```

<a id="sym-11742"></a>

## operator <

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 169 · method

```
operator <(Sha1Hash a, Sha1Hash b)
```

Комментарий исходника

```
<summary>
Tests whether A is less than B
</summary>
```

<a id="sym-11743"></a>

## operator <=

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 179 · method

```
operator <=(Sha1Hash a, Sha1Hash b)
```

Комментарий исходника

```
<summary>
Tests whether A is less than or equal to B
</summary>
```

<a id="sym-11744"></a>

## ReadSha1Hash

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 192 · method

```
ReadSha1Hash(this IMemoryReader reader)
```

AST · строки 192–197

```
194 Объявляет — ReadOnlySpan<byte> span = reader.GetSpan(Sha1Hash.NumBytes);
195 Вызывает reader.Advance(Sha1Hash.NumBytes)
196 Возвращает new Sha1Hash(span)
```

<a id="sym-11745"></a>

## WriteSha1Hash

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 204 · method

```
WriteSha1Hash(this IMemoryWriter writer, Sha1Hash hash)
```

AST · строки 204–209

```
206 Объявляет — Span<byte> span = writer.GetSpan(Sha1Hash.NumBytes);
207 Вызывает writer.Advance(Sha1Hash.NumBytes)
208 Вызывает hash.CopyTo(span)
```

<a id="sym-11746"></a>

## Read

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 218 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 218–218

```
218 Результат выражения — Sha1Hash.Parse(reader.GetUtf8String())
```

<a id="sym-11747"></a>

## Write

Source/Programs/Shared/EpicGames.Core/Sha1Hash.cs, строка 221 · method

```
Write(Utf8JsonWriter writer, Sha1Hash value, JsonSerializerOptions options)
```

AST · строки 221–221

```
221 Результат выражения — writer.WriteStringValue(value.ToUtf8String().Span)
```

<a id="sym-11748"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/SingleInstanceMutex.cs, строка 29 · method

```
Dispose()
```

AST · строки 29–33

```
31 Вызывает Dispose(true)
32 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-11749"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/SingleInstanceMutex.cs, строка 39 · method

```
Dispose(bool disposing)
```

AST · строки 39–52

```
41 Если disposing
43   Вызывает RunActionOnScheduler(() => { _globalMutex?.ReleaseMutex(); return true; })
48   Вызывает _globalMutex?.Dispose()
49   Записывает в _globalMutex значение null
50   Вызывает _scheduler.Dispose()
```

<a id="sym-11750"></a>

## RunActionOnScheduler

Source/Programs/Shared/EpicGames.Core/SingleInstanceMutex.cs, строка 54 · method

```
RunActionOnScheduler(Func<bool> action, CancellationToken cancellationToken = default)
```

AST · строки 54–57

```
56 Возвращает Task.Factory.StartNew(action, cancellationToken, TaskCreationOptions.None, _scheduler)
```

<a id="sym-11751"></a>

## GetMutex

Source/Programs/Shared/EpicGames.Core/SingleInstanceMutex.cs, строка 59 · method

```
GetMutex(string mutexName, bool wait, CancellationToken cancellationToken = default)
```

AST · строки 59–102

```
62 Записывает в _globalMutex значение new Mutex(true, mutexName, out bool createdMutex)
65 Если !createdMutex
67   Если wait
69     Защищённый блок — try
72       Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
74         Объявляет — WaitHandle[] handles = [cancellationToken.WaitHandle, _globalMutex];
75         Если WaitHandle.WaitAny(handles) == 0
77           Вызывает cancellationToken.ThrowIfCancellationRequested()
81       Иначе
82         Цикл с условием — while (!_globalMutex.WaitOne(100))
84           Если cancellationToken.IsCancellationRequested
86             Вызывает cancellationToken.ThrowIfCancellationRequested()
91       Обработчик исключения — catch (AbandonedMutexException)
96   Иначе
97     Возвращает false
101 Возвращает true
```

<a id="sym-11752"></a>

## Acquire

Source/Programs/Shared/EpicGames.Core/SingleInstanceMutex.cs, строка 109 · method

```
Acquire(string name)
```

AST · строки 109–114

```
111 Операция — #pragma warning disable CA2000 // Don't need to dispose of tasks.
112 Возвращает AcquireAsync(name).GetAwaiter().GetResult()
113 Операция — #pragma warning restore CA2000
```

<a id="sym-11753"></a>

## AcquireAsync

Source/Programs/Shared/EpicGames.Core/SingleInstanceMutex.cs, строка 122 · method

```
AcquireAsync(string name, CancellationToken cancellationToken = default)
```

AST · строки 122–137

```
124 Объявляет — SingleInstanceMutex mutex = new();
125 Защищённый блок — try
127   Операция — await mutex.RunActionOnScheduler(() => mutex.GetMutex(name, true, cancellationToken), cancellationToken).ConfigureAwait(false)
129   Обработчик исключения — catch
132     Вызывает mutex._globalMutex?.Dispose()
133     Вызывает mutex._scheduler.Dispose()
134     Выбрасывает исключение — throw;
136 Возвращает mutex
```

<a id="sym-11754"></a>

## TryAcquire

Source/Programs/Shared/EpicGames.Core/SingleInstanceMutex.cs, строка 145 · method

```
TryAcquire(string name, [NotNullWhen(true)] out IDisposable? mutex)
```

AST · строки 145–169

```
147 Объявляет — SingleInstanceMutex tempMutex = new();
148 Защищённый блок — try
150   Объявляет — bool didAcquire = tempMutex.RunActionOnScheduler(() => tempMutex.GetMutex(name, false)).GetAwaiter().GetResult();
151   Если !didAcquire
153     Записывает в mutex значение null
154     Вызывает tempMutex._globalMutex?.Dispose()
155     Вызывает tempMutex._scheduler.Dispose()
156     Возвращает false
159   Записывает в mutex значение tempMutex
160   Возвращает true
162   Обработчик исключения — catch
164     Записывает в mutex значение null
165     Вызывает tempMutex._globalMutex?.Dispose()
166     Вызывает tempMutex._scheduler.Dispose()
167     Возвращает false
```

<a id="sym-11755"></a>

## SingleThreadTaskScheduler

Source/Programs/Shared/EpicGames.Core/SingleThreadTaskScheduler.cs, строка 21 · method

```
SingleThreadTaskScheduler()
```

Границы Ctags · строки 21–30

```
23 Записывает в _cancellationTokenSource значение new CancellationTokenSource()
24 Записывает в _thread значение new Thread(ThreadEntryPoint) { // The thread should not stop the application from exiting, so set it as background. IsBackground = true }
29 Вызывает _thread.Start()
```

<a id="sym-11756"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/SingleThreadTaskScheduler.cs, строка 36 · method

```
Dispose()
```

AST · строки 36–42

```
38 Вызывает _cancellationTokenSource.Cancel()
39 Вызывает _cancellationTokenSource.Dispose()
40 Вызывает _tasks.Dispose()
41 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-11757"></a>

## GetScheduledTasks

Source/Programs/Shared/EpicGames.Core/SingleThreadTaskScheduler.cs, строка 45 · method

```
GetScheduledTasks()
```

AST · строки 45–48

```
47 Возвращает [.. _tasks]
```

<a id="sym-11758"></a>

## QueueTask

Source/Programs/Shared/EpicGames.Core/SingleThreadTaskScheduler.cs, строка 51 · method

```
QueueTask(Task task)
```

AST · строки 51–54

```
53 Вызывает _tasks.Add(task)
```

<a id="sym-11759"></a>

## TryExecuteTaskInline

Source/Programs/Shared/EpicGames.Core/SingleThreadTaskScheduler.cs, строка 57 · method

```
TryExecuteTaskInline(Task task, bool taskWasPreviouslyQueued)
```

AST · строки 57–65

```
59 Если Thread.CurrentThread == _thread
61   Возвращает TryExecuteTask(task)
64 Возвращает false
```

<a id="sym-11760"></a>

## ThreadEntryPoint

Source/Programs/Shared/EpicGames.Core/SingleThreadTaskScheduler.cs, строка 67 · method

```
ThreadEntryPoint()
```

AST · строки 67–85

```
69 Цикл с условием — while (!_cancellationTokenSource.IsCancellationRequested)
71   Защищённый блок — try
73     Объявляет — Task task = _tasks.Take(_cancellationTokenSource.Token);
74     Вызывает TryExecuteTask(task)
76     Обработчик исключения — catch (OperationCanceledException)
80     Обработчик исключения — catch (ObjectDisposedException)
```

<a id="sym-11761"></a>

## ReceiveMessageAsync

Source/Programs/Shared/EpicGames.Core/SocketExtensions.cs, строка 23 · method

```
ReceiveMessageAsync(this Socket socket, Memory<byte> buffer, SocketFlags socketFlags, CancellationToken cancellationToken)
```

AST · строки 23–29

```
25 Если !await TryReceiveMessageAsync(socket, buffer, socketFlags, cancellationToken)
27   Выбрасывает исключение — throw new EndOfStreamException();
```

<a id="sym-11762"></a>

## TryReceiveMessageAsync

Source/Programs/Shared/EpicGames.Core/SocketExtensions.cs, строка 38 · method

```
TryReceiveMessageAsync(this Socket socket, Memory<byte> buffer, SocketFlags socketFlags, CancellationToken cancellationToken)
```

AST · строки 38–50

```
40 Цикл — for (int offset = 0; offset < buffer.Length;)
42   Объявляет — int read = await socket.ReceiveAsync(buffer.Slice(offset), socketFlags, cancellationToken);
43   Если read == 0
45     Возвращает false
47   Обновляет offset операцией += с read
49 Возвращает true
```

<a id="sym-11763"></a>

## SendMessageAsync

Source/Programs/Shared/EpicGames.Core/SocketExtensions.cs, строка 60 · method

```
SendMessageAsync(this Socket socket, ReadOnlyMemory<byte> buffer, SocketFlags socketFlags, CancellationToken cancellationToken)
```

AST · строки 60–67

```
62 Цикл с условием — while (buffer.Length > 0)
64   Объявляет — int written = await socket.SendAsync(buffer, socketFlags, cancellationToken);
65   Записывает в buffer значение buffer.Slice(written)
```

<a id="sym-11764"></a>

## StackStringBuilder

Source/Programs/Shared/EpicGames.Core/StackStringBuilder.cs, строка 25 · method

```
StackStringBuilder(Span<char> initialBuffer)
```

Границы Ctags · строки 25–28

```
27 Записывает в _chars значение initialBuffer
```

<a id="sym-11765"></a>

## Resize

Source/Programs/Shared/EpicGames.Core/StackStringBuilder.cs, строка 45 · method

```
Resize(int newSize)
```

AST · строки 45–48

```
47 Записывает в _pos значение newSize
```

<a id="sym-11766"></a>

## Append

Source/Programs/Shared/EpicGames.Core/StackStringBuilder.cs, строка 54 · method

```
Append(char c)
```

AST · строки 54–63

```
56 Объявляет — int pos = _pos;
57 Если (uint)pos >= (uint)_chars.Length
59   Вызывает Grow(1)
61 Записывает в _chars[pos] значение c
62 Записывает в _pos значение pos + 1
```

<a id="sym-11767"></a>

## Append

Source/Programs/Shared/EpicGames.Core/StackStringBuilder.cs, строка 69 · method

```
Append(ReadOnlySpan<char> s)
```

AST · строки 69–78

```
71 Объявляет — int newPos = _pos + s.Length;
72 Если newPos > _chars.Length
74   Вызывает Grow(s.Length)
76 Вызывает s.CopyTo(_chars.Slice(_pos))
77 Записывает в _pos значение newPos
```

<a id="sym-11768"></a>

## Replace

Source/Programs/Shared/EpicGames.Core/StackStringBuilder.cs, строка 85 · method

```
Replace(char from, char to)
```

AST · строки 85–88

```
87 Вызывает _chars.Slice(0, _pos).Replace(from, to)
```

<a id="sym-11769"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/StackStringBuilder.cs, строка 94 · method

```
ToString()
```

AST · строки 94–97

```
96 Возвращает new string(_chars.Slice(0, _pos))
```

<a id="sym-11770"></a>

## AsSpan

Source/Programs/Shared/EpicGames.Core/StackStringBuilder.cs, строка 103 · method

```
AsSpan()
```

AST · строки 103–103

```
103 Результат выражения — _chars.Slice(0, _pos)
```

<a id="sym-11771"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/StackStringBuilder.cs, строка 108 · method

```
Dispose()
```

AST · строки 108–116

```
110 Объявляет — char[]? toReturn = _arrayToReturnToPool;
111 Записывает в this значение default
112 Если toReturn is not null
114   Вызывает ArrayPool<char>.Shared.Return(toReturn)
```

<a id="sym-11772"></a>

## Grow

Source/Programs/Shared/EpicGames.Core/StackStringBuilder.cs, строка 118 · method

```
Grow(int requiredAdditionalCapacity)
```

AST · строки 118–125

```
120 Объявляет — int newSize = Math.Max(_pos + requiredAdditionalCapacity, _chars.Length * 2);
121 Объявляет — char[] poolArray = ArrayPool<char>.Shared.Rent(newSize);
122 Вызывает _chars.Slice(0, _pos).CopyTo(poolArray)
123 Записывает в _chars значение poolArray
124 Записывает в _arrayToReturnToPool значение poolArray
```

<a id="sym-11773"></a>

## ReadGreedyAsync

Source/Programs/Shared/EpicGames.Core/StreamUtils.cs, строка 22 · method

```
ReadGreedyAsync(this Stream stream, Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 22–35

```
24 Объявляет — int length = 0;
25 Цикл с условием — while (length < buffer.Length)
27   Объявляет — int readLength = await stream.ReadAsync(buffer.Slice(length), cancellationToken);
28   Если readLength == 0
30     Выходит из ближайшего цикла или switch — break;
32   Обновляет length операцией += с readLength
34 Возвращает length
```

<a id="sym-11774"></a>

## ReadFixedLengthBytes

Source/Programs/Shared/EpicGames.Core/StreamUtils.cs, строка 42 · method

```
ReadFixedLengthBytes(this Stream stream, Span<byte> buffer)
```

AST · строки 42–53

```
44 Цикл — for (int offset = 0; offset < buffer.Length;)
46   Объявляет — int readLength = stream.Read(buffer.Slice(offset));
47   Если readLength == 0
49     Выбрасывает исключение — throw new EndOfStreamException($"Unexpected end of stream while trying to read {buffer.Length} bytes.");
51   Обновляет offset операцией += с readLength
```

<a id="sym-11775"></a>

## ReadFixedLengthBytesAsync

Source/Programs/Shared/EpicGames.Core/StreamUtils.cs, строка 61 · method

```
ReadFixedLengthBytesAsync(this Stream stream, Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 61–72

```
63 Цикл — for (int offset = 0; offset < buffer.Length;)
65   Объявляет — int readLength = await stream.ReadAsync(buffer.Slice(offset), cancellationToken);
66   Если readLength == 0
68     Выбрасывает исключение — throw new EndOfStreamException($"Unexpected end of stream while trying to read {buffer.Length} bytes.");
70   Обновляет offset операцией += с readLength
```

<a id="sym-11776"></a>

## ReadAllBytesAsync

Source/Programs/Shared/EpicGames.Core/StreamUtils.cs, строка 80 · method

```
ReadAllBytesAsync(this Stream stream, CancellationToken cancellationToken = default)
```

AST · строки 80–85

```
82 Объявляет — using MemoryStream memoryStream = new();
83 Операция — await stream.CopyToAsync(memoryStream, cancellationToken)
84 Возвращает memoryStream.ToArray()
```

<a id="sym-11777"></a>

## ReadAllBytesAsync

Source/Programs/Shared/EpicGames.Core/StreamUtils.cs, строка 97 · method

```
ReadAllBytesAsync(this Stream stream, long fileSizeHint, int minBufferSize, int maxBufferSize, Func<ReadOnlyMemory<byte>, Task> callback, CancellationToken cancellationToken = default)
```

AST · строки 97–106

```
99 Объявляет — int bufferLength = minBufferSize;
100 Если fileSizeHint > minBufferSize
102   Записывает в bufferLength значение (int)(fileSizeHint <= maxBufferSize ? fileSizeHint : maxBufferSize)
105 Операция — await ReadAllBytesAsync(stream, bufferLength, callback, cancellationToken)
```

<a id="sym-11778"></a>

## ReadAllBytesAsync

Source/Programs/Shared/EpicGames.Core/StreamUtils.cs, строка 116 · method

```
ReadAllBytesAsync(this Stream stream, int bufferLength, Func<ReadOnlyMemory<byte>, Task> callback, CancellationToken cancellationToken = default)
```

AST · строки 116–146

```
118 Объявляет — using IMemoryOwner<byte> owner = MemoryPool<byte>.Shared.Rent(bufferLength * 2);
119 Объявляет — Memory<byte> buffer = owner.Memory;
121 Объявляет — int readBufferOffset = 0;
122 Объявляет — Memory<byte> appendBuffer = Memory<byte>.Empty;
123 Цикл — for (; ; )
126   Объявляет — Memory<byte> readBuffer = buffer[readBufferOffset..(readBufferOffset + bufferLength)];
127   Объявляет — Task<int> readTask = Task.Run(async () => await stream.ReadAsync(readBuffer, cancellationToken), cancellationToken);
130   Если appendBuffer.Length > 0
132     Операция — await callback(appendBuffer[0..appendBuffer.Length])
136   Объявляет — int numBytes = await readTask;
137   Если numBytes == 0
139     Выходит из ближайшего цикла или switch — break;
143   Записывает в appendBuffer значение readBuffer[0..numBytes]
144   Обновляет readBufferOffset операцией ^= с bufferLength
```

<a id="sym-11779"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 55 · method

```
Dispose(bool disposing)
```

AST · строки 55–63

```
57 Вызывает base.Dispose(disposing)
59 Если disposing
61   Вызывает _inner.Dispose()
```

<a id="sym-11780"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 66 · method

```
DisposeAsync()
```

AST · строки 66–73

```
68 Операция — await base.DisposeAsync()
70 Операция — await _inner.DisposeAsync()
72 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-11781"></a>

## BeginRead

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 76 · method

```
BeginRead(byte[] buffer, int offset, int count, AsyncCallback? callback, object? state)
```

AST · строки 76–76

```
76 Результат выражения — _inner.BeginRead(buffer, offset, count, callback, state)
```

<a id="sym-11782"></a>

## BeginWrite

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 79 · method

```
BeginWrite(byte[] buffer, int offset, int count, AsyncCallback? callback, object? state)
```

AST · строки 79–79

```
79 Результат выражения — _inner.BeginWrite(buffer, offset, count, callback, state)
```

<a id="sym-11783"></a>

## Close

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 82 · method

```
Close()
```

AST · строки 82–82

```
82 Результат выражения — _inner.Close()
```

<a id="sym-11784"></a>

## CopyTo

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 85 · method

```
CopyTo(Stream destination, int bufferSize)
```

AST · строки 85–85

```
85 Результат выражения — _inner.CopyTo(destination, bufferSize)
```

<a id="sym-11785"></a>

## CopyToAsync

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 88 · method

```
CopyToAsync(Stream destination, int bufferSize, CancellationToken cancellationToken)
```

AST · строки 88–88

```
88 Результат выражения — _inner.CopyToAsync(destination, bufferSize, cancellationToken)
```

<a id="sym-11786"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 97 · method

```
Flush()
```

AST · строки 97–97

```
97 Результат выражения — _inner.Flush()
```

<a id="sym-11787"></a>

## Read

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 103 · method

```
Read(byte[] buffer, int offset, int count)
```

AST · строки 103–103

```
103 Результат выражения — _inner.Read(buffer, offset, count)
```

<a id="sym-11788"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 109 · method

```
ReadAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken)
```

AST · строки 109–109

```
109 Результат выражения — _inner.ReadAsync(buffer, offset, count, cancellationToken)
```

<a id="sym-11789"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 112 · method

```
ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 112–112

```
112 Результат выражения — _inner.ReadAsync(buffer, cancellationToken)
```

<a id="sym-11790"></a>

## ReadByte

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 115 · method

```
ReadByte()
```

AST · строки 115–115

```
115 Результат выражения — _inner.ReadByte()
```

<a id="sym-11791"></a>

## Seek

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 118 · method

```
Seek(long offset, SeekOrigin origin)
```

AST · строки 118–118

```
118 Результат выражения — _inner.Seek(offset, origin)
```

<a id="sym-11792"></a>

## SetLength

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 121 · method

```
SetLength(long value)
```

AST · строки 121–121

```
121 Результат выражения — _inner.SetLength(value)
```

<a id="sym-11793"></a>

## Write

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 124 · method

```
Write(byte[] buffer, int offset, int count)
```

AST · строки 124–124

```
124 Результат выражения — _inner.Write(buffer, offset, count)
```

<a id="sym-11794"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 130 · method

```
WriteAsync(byte[] buffer, int offset, int count, CancellationToken cancellationToken)
```

AST · строки 130–130

```
130 Результат выражения — _inner.WriteAsync(buffer, offset, count, cancellationToken)
```

<a id="sym-11795"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 133 · method

```
WriteAsync(ReadOnlyMemory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 133–133

```
133 Результат выражения — _inner.WriteAsync(buffer, cancellationToken)
```

<a id="sym-11796"></a>

## StreamResourceOwner

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 148 · method

```
StreamResourceOwner(Stream inner, IDisposable resource)
```

Границы Ctags · строки 148–152

```
151 Записывает в _resource значение resource
```

<a id="sym-11797"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 155 · method

```
Dispose(bool disposing)
```

AST · строки 155–163

```
157 Если disposing
159   Вызывает DisposeResource()
162 Вызывает base.Dispose(disposing)
```

<a id="sym-11798"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 166 · method

```
DisposeAsync()
```

AST · строки 166–171

```
168 Вызывает DisposeResource()
170 Операция — await base.DisposeAsync()
```

<a id="sym-11799"></a>

## DisposeResource

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 173 · method

```
DisposeResource()
```

AST · строки 173–177

```
175 Вызывает _resource?.Dispose()
176 Записывает в _resource значение null
```

<a id="sym-11800"></a>

## WrapOwnership

Source/Programs/Shared/EpicGames.Core/StreamWrapper.cs, строка 186 · method

```
WrapOwnership(this Stream stream, IDisposable resource)
```

AST · строки 186–186

```
186 Результат выражения — new StreamResourceOwner(stream, resource)
```

<a id="sym-11801"></a>

## StringComparerUE

Source/Programs/Shared/EpicGames.Core/StringComparerUE.cs, строка 32 · method

```
StringComparerUE(StringComparison comparisonType)
```

Границы Ctags · строки 32–35

```
34 Записывает в ComparisonType значение comparisonType
```

<a id="sym-11802"></a>

## Equals

Source/Programs/Shared/EpicGames.Core/StringComparerUE.cs, строка 38 · method

```
Equals(string? x, string? y)
```

AST · строки 38–41

```
40 Возвращает String.Equals(x, y, ComparisonType)
```

<a id="sym-11803"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/StringComparerUE.cs, строка 44 · method

```
GetHashCode(string obj)
```

AST · строки 44–47

```
46 Возвращает String.GetHashCode(obj, ComparisonType)
```

<a id="sym-11804"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/StringComparerUE.cs, строка 50 · method

```
Compare(string? x, string? y)
```

AST · строки 50–69

```
52 Если ComparisonType == StringComparison.OrdinalIgnoreCase
54   Если x == null
56     Возвращает y == null ? 0 : -1
58   Иначе
58     Если y == null
60       Возвращает 1
63   Возвращает StringUtils.CompareIgnoreCaseUe(x.AsSpan(), y.AsSpan())
66 Иначе
67   Возвращает String.Compare(x, y, ComparisonType)
```

<a id="sym-11805"></a>

## CreateHexDigitsTable

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 34 · method

```
CreateHexDigitsTable()
```

AST · строки 34–54

```
36 Объявляет — sbyte[] hexDigits = new sbyte[256];
37 Цикл — for (int idx = 0; idx < 256; idx++)
39   Записывает в hexDigits[idx] значение -1
41 Цикл — for (int idx = '0'; idx <= '9'; idx++)
43   Записывает в hexDigits[idx] значение (sbyte)(idx - '0')
45 Цикл — for (int idx = 'a'; idx <= 'f'; idx++)
47   Записывает в hexDigits[idx] значение (sbyte)(10 + idx - 'a')
49 Цикл — for (int idx = 'A'; idx <= 'F'; idx++)
51   Записывает в hexDigits[idx] значение (sbyte)(10 + idx - 'A')
53 Возвращает hexDigits
```

<a id="sym-11806"></a>

## Indent

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 62 · method

```
Indent(string text, string indent)
```

AST · строки 62–70

```
64 Объявляет — string result = "";
65 Если text.Length > 0
67   Записывает в result значение indent + text.Replace("\n", "\n" + indent, StringComparison.Ordinal)
69 Возвращает result
```

<a id="sym-11807"></a>

## ExpandProperties

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 78 · method

```
ExpandProperties(string text, Dictionary<string, string> properties)
```

AST · строки 78–85

```
80 Возвращает ExpandProperties(text, name => { properties.TryGetValue(name, out string? value); return value; })
```

<a id="sym-11808"></a>

## ExpandProperties

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 93 · method

```
ExpandProperties(string text, Func<string, string?> getPropertyValue)
```

AST · строки 93–125

```
95 Объявляет — string result = text;
96 Цикл — for (int idx = result.IndexOf("$(", StringComparison.Ordinal); idx != -1; idx = result.IndexOf("$(", idx, StringComparison.Ordinal))
99   Объявляет — int endIdx = result.IndexOf(')', idx + 2);
100   Если endIdx == -1
102     Выходит из ближайшего цикла или switch — break;
106   Объявляет — string name = result.Substring(idx + 2, endIdx - (idx + 2));
109   Объявляет — string? value = getPropertyValue(name);
110   Если value == null
113     Записывает в idx значение endIdx
116   Иначе
118     Записывает в result значение result.Substring(0, idx) + value + result.Substring(endIdx + 1)
121     Обновляет idx операцией += с value.Length
124 Возвращает result
```

<a id="sym-11809"></a>

## WordWrap

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 128 · method

```
WordWrap(string text, int maxWidth)
```

AST · строки 128–131

```
130 Возвращает WordWrap(text, 0, 0, maxWidth)
```

<a id="sym-11810"></a>

## WordWrap

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 141 · method

```
WordWrap(string text, int initialIndent, int hangingIndent, int maxWidth)
```

AST · строки 141–165

```
143 Объявляет — StringBuilder builder = new();
145 Объявляет — int minIdx = 0;
146 Цикл — for (int lineIdx = 0; minIdx < text.Length; lineIdx++)
148   Объявляет — int indent = (lineIdx == 0) ? initialIndent : hangingIndent;
149   Объявляет — int maxWidthForLine = maxWidth - indent;
150   Объявляет — int maxIdx = GetWordWrapLineEnd(text, minIdx, maxWidthForLine);
152   Объявляет — int printMaxIdx = maxIdx;
153   Цикл с условием — while (printMaxIdx > minIdx && Char.IsWhiteSpace(text[printMaxIdx - 1]))
155     Операция — printMaxIdx--
158   Вызывает builder.Clear()
159   Вызывает builder.Append(' ', indent)
160   Вызывает builder.Append(text, minIdx, printMaxIdx - minIdx)
161   Передаёт управление итератору — yield return builder.ToString();
163   Записывает в minIdx значение maxIdx
```

<a id="sym-11811"></a>

## GetWordWrapLineEnd

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 170 · method

```
GetWordWrapLineEnd(string text, int minIdx, int maxWidth)
```

AST · строки 170–216

```
172 Записывает в maxWidth значение Math.Min(maxWidth, text.Length - minIdx)
174 Объявляет — int maxIdx = text.IndexOf('\n', minIdx, maxWidth);
175 Если maxIdx == -1
177   Записывает в maxIdx значение minIdx + maxWidth
180 Иначе
181   Возвращает maxIdx + 1
184 Если maxIdx == text.Length
186   Возвращает maxIdx
188 Иначе
188   Если Char.IsWhiteSpace(text[maxIdx])
190     Цикл — for (; ; maxIdx++)
192       Если maxIdx == text.Length
194         Возвращает maxIdx
196       Если text[maxIdx] != ' '
198         Возвращает maxIdx
203   Иначе
204     Цикл — for (int tryMaxIdx = maxIdx; ; tryMaxIdx--)
206       Если tryMaxIdx == minIdx
208         Возвращает maxIdx
210       Если text[tryMaxIdx - 1] == ' '
212         Возвращает tryMaxIdx
```

<a id="sym-11812"></a>

## AppendLine

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 224 · method

```
AppendLine(this StringBuilder builder, string format, params object[] args)
```

AST · строки 224–228

```
226 Вызывает builder.AppendFormat(format, args)
227 Вызывает builder.AppendLine()
```

<a id="sym-11813"></a>

## FormatList

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 236 · method

```
FormatList(IReadOnlyList<string> arguments, string conjunction = "and")
```

AST · строки 236–256

```
238 Объявляет — StringBuilder result = new();
239 Если arguments.Count > 0
241   Вызывает result.Append(arguments[0])
242   Цикл — for (int idx = 1; idx < arguments.Count; idx++)
244     Если idx == arguments.Count - 1
246       Вызывает result.AppendFormat(" {0} ", conjunction)
249     Иначе
250       Вызывает result.Append(", ")
252     Вызывает result.Append(arguments[idx])
255 Возвращает result.ToString()
```

<a id="sym-11814"></a>

## FormatList

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 264 · method

```
FormatList(IEnumerable<string> arguments, string conjunction = "and")
```

AST · строки 264–267

```
266 Возвращает FormatList([.. arguments], conjunction)
```

<a id="sym-11815"></a>

## FormatList

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 275 · method

```
FormatList(string[] items, int maxCount)
```

AST · строки 275–293

```
277 Если items.Length == 0
279   Возвращает "unknown"
281 Иначе
281   Если items.Length == 1
283     Возвращает items[0]
285   Иначе
285     Если items.Length <= maxCount
287       Возвращает $"{String.Join(", ", items.Take(items.Length - 1))} and {items.Last()}"
290     Иначе
291       Возвращает $"{String.Join(", ", items.Take(maxCount - 1))} and {items.Length - (maxCount - 1)} others"
```

<a id="sym-11816"></a>

## CreateObjectList

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 301 · method

```
CreateObjectList(this IEnumerable<T> objects, string prefix)
```

AST · строки 301–304

```
303 Возвращает objects.Aggregate(new StringBuilder(prefix), (sb, obj) => sb.AppendFormat($"\n    {obj}")).ToString()
```

<a id="sym-11817"></a>

## GetHexDigit

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 311 · method

```
GetHexDigit(byte character)
```

AST · строки 311–314

```
313 Возвращает s_hexDigits[character]
```

<a id="sym-11818"></a>

## GetHexDigit

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 321 · method

```
GetHexDigit(char character)
```

AST · строки 321–324

```
323 Возвращает s_hexDigits[Math.Min((uint)character, 127)]
```

<a id="sym-11819"></a>

## ParseHexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 330 · method

```
ParseHexString(string text)
```

AST · строки 330–330

```
330 Результат выражения — ParseHexString(text.AsSpan())
```

<a id="sym-11820"></a>

## ParseHexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 336 · method

```
ParseHexString(ReadOnlySpan<char> text)
```

AST · строки 336–344

```
338 Объявляет — byte[]? bytes;
339 Если !TryParseHexString(text, out bytes)
341   Выбрасывает исключение — throw new FormatException(String.Format("Invalid hex string: '{0}'", text.ToString()));
343 Возвращает bytes
```

<a id="sym-11821"></a>

## ParseHexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 350 · method

```
ParseHexString(ReadOnlySpan<byte> text)
```

AST · строки 350–358

```
352 Объявляет — byte[]? bytes;
353 Если !TryParseHexString(text, out bytes)
355   Выбрасывает исключение — throw new FormatException($"Invalid hex string: '{Encoding.UTF8.GetString(text)}'");
357 Возвращает bytes
```

<a id="sym-11822"></a>

## TryParseHexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 366 · method

```
TryParseHexString(ReadOnlySpan<char> text, [NotNullWhen(true)] out byte[]? outBytes)
```

AST · строки 366–379

```
368 Объявляет — byte[] bytes = new byte[text.Length / 2];
369 Если TryParseHexString(text, bytes)
371   Записывает в outBytes значение bytes
372   Возвращает true
375 Иначе
376   Записывает в outBytes значение null
377   Возвращает false
```

<a id="sym-11823"></a>

## TryParseHexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 387 · method

```
TryParseHexString(ReadOnlySpan<char> text, Span<byte> bytes)
```

AST · строки 387–405

```
389 Если (text.Length & 1) != 0
391   Возвращает false
394 Цикл — for (int idx = 0; idx < text.Length; idx += 2)
396   Объявляет — int value = (GetHexDigit(text[idx]) << 4) | GetHexDigit(text[idx + 1]);
397   Если value < 0
399     Возвращает false
401   Записывает в bytes[idx / 2] значение (byte)value
404 Возвращает true
```

<a id="sym-11824"></a>

## TryParseHexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 413 · method

```
TryParseHexString(ReadOnlySpan<byte> text, [NotNullWhen(true)] out byte[]? outBytes)
```

AST · строки 413–426

```
415 Объявляет — byte[] bytes = new byte[text.Length / 2];
416 Если TryParseHexString(text, bytes)
418   Записывает в outBytes значение bytes
419   Возвращает true
422 Иначе
423   Записывает в outBytes значение null
424   Возвращает false
```

<a id="sym-11825"></a>

## TryParseHexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 434 · method

```
TryParseHexString(ReadOnlySpan<byte> text, Span<byte> bytes)
```

AST · строки 434–452

```
436 Если (text.Length & 1) != 0
438   Возвращает false
441 Цикл — for (int idx = 0; idx < text.Length; idx += 2)
443   Объявляет — int value = ParseHexByte(text, idx);
444   Если value < 0
446     Возвращает false
448   Записывает в bytes[idx / 2] значение (byte)value
451 Возвращает true
```

<a id="sym-11826"></a>

## ParseHexByte

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 460 · method

```
ParseHexByte(ReadOnlySpan<byte> text, int idx)
```

AST · строки 460–463

```
462 Возвращает ((int)s_hexDigits[text[idx]] << 4) | ((int)s_hexDigits[text[idx + 1]])
```

<a id="sym-11827"></a>

## FormatHexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 470 · method

```
FormatHexString(byte[] bytes)
```

AST · строки 470–473

```
472 Возвращает FormatHexString(bytes.AsSpan())
```

<a id="sym-11828"></a>

## FormatHexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 480 · method

```
FormatHexString(ReadOnlySpan<byte> bytes)
```

AST · строки 480–491

```
482 Объявляет — const string HexDigits = "0123456789abcdef";
484 Объявляет — char[] characters = new char[bytes.Length * 2];
485 Цикл — for (int idx = 0; idx < bytes.Length; idx++)
487   Записывает в characters[idx * 2 + 0] значение HexDigits[bytes[idx] >> 4]
488   Записывает в characters[idx * 2 + 1] значение HexDigits[bytes[idx] & 15]
490 Возвращает new string(characters)
```

<a id="sym-11829"></a>

## FormatUtf8HexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 498 · method

```
FormatUtf8HexString(ReadOnlySpan<byte> bytes)
```

AST · строки 498–507

```
500 Объявляет — byte[] characters = new byte[bytes.Length * 2];
501 Цикл — for (int idx = 0; idx < bytes.Length; idx++)
503   Записывает в characters[idx * 2 + 0] значение s_hexDigitToUtf8Byte[bytes[idx] >> 4]
504   Записывает в characters[idx * 2 + 1] значение s_hexDigitToUtf8Byte[bytes[idx] & 15]
506 Возвращает new Utf8String(characters)
```

<a id="sym-11830"></a>

## FormatUtf8HexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 514 · method

```
FormatUtf8HexString(ReadOnlySpan<byte> bytes, Span<byte> characters)
```

AST · строки 514–521

```
516 Цикл — for (int idx = 0; idx < bytes.Length; idx++)
518   Записывает в characters[idx * 2 + 0] значение s_hexDigitToUtf8Byte[bytes[idx] >> 4]
519   Записывает в characters[idx * 2 + 1] значение s_hexDigitToUtf8Byte[bytes[idx] & 15]
```

<a id="sym-11831"></a>

## FormatLittleEndianUtf8HexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 528 · method

```
FormatLittleEndianUtf8HexString(uint value, Span<byte> characters)
```

AST · строки 528–541

```
530 Записывает в characters[0] значение s_hexDigitToUtf8Byte[(value >> 4) & 15]
531 Записывает в characters[1] значение s_hexDigitToUtf8Byte[value & 15]
533 Записывает в characters[2] значение s_hexDigitToUtf8Byte[(value >> 12) & 15]
534 Записывает в characters[3] значение s_hexDigitToUtf8Byte[(value >> 8) & 15]
536 Записывает в characters[4] значение s_hexDigitToUtf8Byte[(value >> 20) & 15]
537 Записывает в characters[5] значение s_hexDigitToUtf8Byte[(value >> 16) & 15]
539 Записывает в characters[6] значение s_hexDigitToUtf8Byte[(value >> 28) & 15]
540 Записывает в characters[7] значение s_hexDigitToUtf8Byte[(value >> 24) & 15]
```

<a id="sym-11832"></a>

## FormatUtf8HexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 548 · method

```
FormatUtf8HexString(uint value)
```

AST · строки 548–553

```
550 Объявляет — byte[] buffer = new byte[8];
551 Вызывает FormatUtf8HexString(value, buffer)
552 Возвращает new Utf8String(buffer)
```

<a id="sym-11833"></a>

## FormatUtf8HexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 560 · method

```
FormatUtf8HexString(uint value, Span<byte> characters)
```

AST · строки 560–570

```
562 Записывает в characters[0] значение s_hexDigitToUtf8Byte[(value >> 28) & 15]
563 Записывает в characters[1] значение s_hexDigitToUtf8Byte[(value >> 24) & 15]
564 Записывает в characters[2] значение s_hexDigitToUtf8Byte[(value >> 20) & 15]
565 Записывает в characters[3] значение s_hexDigitToUtf8Byte[(value >> 16) & 15]
566 Записывает в characters[4] значение s_hexDigitToUtf8Byte[(value >> 12) & 15]
567 Записывает в characters[5] значение s_hexDigitToUtf8Byte[(value >> 8) & 15]
568 Записывает в characters[6] значение s_hexDigitToUtf8Byte[(value >> 4) & 15]
569 Записывает в characters[7] значение s_hexDigitToUtf8Byte[value & 15]
```

<a id="sym-11834"></a>

## FormatUtf8HexString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 577 · method

```
FormatUtf8HexString(ulong value, Span<byte> characters)
```

AST · строки 577–581

```
579 Вызывает FormatUtf8HexString((uint)(value >> 32), characters)
580 Вызывает FormatUtf8HexString((uint)value, characters.Slice(8))
```

<a id="sym-11835"></a>

## QuoteArgument

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 588 · method

```
QuoteArgument(this string str)
```

AST · строки 588–598

```
590 Если str.Contains(' ', StringComparison.Ordinal)
592   Возвращает $"\"{str}\""
595 Иначе
596   Возвращает str
```

<a id="sym-11836"></a>

## StripQuoteArgument

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 605 · method

```
StripQuoteArgument(this string str)
```

AST · строки 605–615

```
607 Если str.StartsWith('\"') && str.EndsWith('\"')
609   Возвращает str.Substring(1, str.Length - 2)
612 Иначе
613   Возвращает str
```

<a id="sym-11837"></a>

## FormatBytesString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 623 · method

```
FormatBytesString(long bytes, int decimalPlaces = 2)
```

AST · строки 623–633

```
625 Если bytes == 0
627   Возвращает $"0 {s_byteSizes[0]}"
629 Объявляет — long bytesAbs = Math.Abs(bytes);
630 Объявляет — int power = Convert.ToInt32(Math.Floor(Math.Log(bytesAbs, 1024)));
631 Объявляет — double value = Math.Round(bytesAbs / Math.Pow(1024, power), decimalPlaces);
632 Возвращает $"{(Math.Sign(bytes) * value)} {s_byteSizes[power]}"
```

<a id="sym-11838"></a>

## FormatBytesString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 641 · method

```
FormatBytesString(ulong bytes, int decimalPlaces = 2)
```

AST · строки 641–651

```
643 Если bytes == 0
645   Возвращает $"0 {s_byteSizes[0]}"
648 Объявляет — int power = Convert.ToInt32(Math.Floor(Math.Log(bytes, 1024)));
649 Объявляет — double value = Math.Round(bytes / Math.Pow(1024, power), decimalPlaces);
650 Возвращает $"{value} {s_byteSizes[power]}"
```

<a id="sym-11839"></a>

## ParseBytesString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 658 · method

```
ParseBytesString(string bytesString)
```

AST · строки 658–679

```
660 Записывает в bytesString значение bytesString.Trim()
662 Объявляет — int power = s_byteSizes.FindIndex(s => (s != s_byteSizes[0]) && bytesString.EndsWith(s, StringComparison.InvariantCultureIgnoreCase));
663 Если power == -1 && bytesString.EndsWith(s_byteSizes[0], StringComparison.Ordinal)
665   Записывает в power значение 0
667 Если power != -1
669   Записывает в bytesString значение bytesString.Substring(0, bytesString.Length - s_byteSizes[power].Length)
672 Объявляет — double value = Double.Parse(bytesString);
673 Если power > 0
675   Обновляет value операцией *= с Math.Pow(1024, power)
678 Возвращает (long)Math.Round(value)
```

<a id="sym-11840"></a>

## TryParseBytesString

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 687 · method

```
TryParseBytesString(string bytesString, out long? bytes)
```

AST · строки 687–700

```
689 Защищённый блок — try
691   Записывает в bytes значение ParseBytesString(bytesString)
692   Возвращает true
694   Обработчик исключения — catch (Exception)
698 Записывает в bytes значение null
699 Возвращает false
```

<a id="sym-11841"></a>

## ParseEscapeCodes

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 706 · method

```
ParseEscapeCodes(string line)
```

AST · строки 706–745

```
708 Объявляет — char escapeChar = '\u001b';
710 Объявляет — int index = line.IndexOf(escapeChar, StringComparison.Ordinal);
711 Если index != -1
713   Объявляет — int lastIndex = 0;
715   Объявляет — StringBuilder result = new();
716   Цикл — for (; ; )
718     Вызывает result.Append(line, lastIndex, index - lastIndex)
720     Цикл с условием — while (index < line.Length)
722       Объявляет — char character = line[index];
723       Если (character >= 'a' && character <= 'z') || (character >= 'A' && character <= 'Z')
725         Операция — index++
726         Выходит из ближайшего цикла или switch — break;
728       Операция — index++
731     Записывает в lastIndex значение index
733     Записывает в index значение line.IndexOf(escapeChar, index)
734     Если index == -1
736       Выходит из ближайшего цикла или switch — break;
739   Вызывает result.Append(line, lastIndex, line.Length - lastIndex)
741   Записывает в line значение result.ToString()
744 Возвращает line
```

<a id="sym-11842"></a>

## Truncate

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 753 · method

```
Truncate(string text, int maxLength)
```

AST · строки 753–760

```
755 Если text.Length > maxLength
757   Записывает в text значение text.Substring(0, maxLength - 3) + "..."
759 Возвращает text
```

<a id="sym-11843"></a>

## CompareIgnoreCaseUe

Source/Programs/Shared/EpicGames.Core/StringUtils.cs, строка 768 · method

```
CompareIgnoreCaseUe(ReadOnlySpan<char> x, ReadOnlySpan<char> y)
```

AST · строки 768–810

```
770 Объявляет — int length = x.Length < y.Length ? x.Length : y.Length;
772 Цикл — for (int index = 0; index < length; ++index)
774   Объявляет — char xc = x[index];
775   Объявляет — char yc = y[index];
776   Если xc == yc
778     Переходит к следующей итерации — continue;
780   Иначе
780     Если ((xc | yc) & 0xffffff80) == 0
782       Если xc >= 'A' && xc <= 'Z'
784         Обновляет xc операцией += с (char)32
786       Если yc >= 'A' && yc <= 'Z'
788         Обновляет yc операцией += с (char)32
790       Объявляет — int diff = xc - yc;
791       Если diff != 0
793         Возвращает diff
797     Иначе
798       Возвращает xc - yc
802 Если x.Length == length
804   Возвращает y.Length == length ? 0 : /* X[Length] */ -y[length]
807 Иначе
808   Возвращает x[length] /* - Y[Length] */
```

<a id="sym-11844"></a>

## StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 32 · method

```
StringView(StringView text)
```

Границы Ctags · строки 32–35

```
34 Записывает в Memory значение text.Memory
```

<a id="sym-11845"></a>

## StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 42 · method

```
StringView(StringView text, int index)
```

Границы Ctags · строки 42–45

```
44 Записывает в Memory значение text.Memory.Slice(index)
```

<a id="sym-11846"></a>

## StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 53 · method

```
StringView(StringView text, int index, int count)
```

Границы Ctags · строки 53–56

```
55 Записывает в Memory значение text.Memory.Slice(index, count)
```

<a id="sym-11847"></a>

## StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 62 · method

```
StringView(ReadOnlyMemory<char> memory)
```

Границы Ctags · строки 62–65

```
64 Записывает в Memory значение memory
```

<a id="sym-11848"></a>

## StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 72 · method

```
StringView(ReadOnlyMemory<char> memory, int index)
```

Границы Ctags · строки 72–75

```
74 Записывает в Memory значение memory.Slice(index)
```

<a id="sym-11849"></a>

## StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 83 · method

```
StringView(ReadOnlyMemory<char> memory, int index, int count)
```

Границы Ctags · строки 83–86

```
85 Записывает в Memory значение memory.Slice(index, count)
```

<a id="sym-11850"></a>

## StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 92 · method

```
StringView(string text)
```

Границы Ctags · строки 92–95

```
94 Записывает в Memory значение text.AsMemory()
```

<a id="sym-11851"></a>

## StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 102 · method

```
StringView(string text, int index)
```

Границы Ctags · строки 102–105

```
104 Записывает в Memory значение text.AsMemory(index)
```

<a id="sym-11852"></a>

## StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 113 · method

```
StringView(string text, int index, int count)
```

Границы Ctags · строки 113–116

```
115 Записывает в Memory значение text.AsMemory(index, count)
```

<a id="sym-11853"></a>

## operator ==

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 124 · method

```
operator ==(StringView x, StringView y)
```

Границы Ctags · строки 124–127

```
126 Возвращает x.Equals(y)
```

<a id="sym-11854"></a>

## operator !=

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 135 · method

```
operator !=(StringView x, StringView y)
```

Границы Ctags · строки 135–138

```
137 Возвращает !x.Equals(y)
```

<a id="sym-11855"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 147 · method

```
GetHashCode()
```

AST · строки 147–150

```
149 Возвращает String.GetHashCode(Memory.Span, StringComparison.Ordinal)
```

<a id="sym-11856"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 153 · method

```
GetHashCode(StringComparison comparisonType)
```

AST · строки 153–156

```
155 Возвращает String.GetHashCode(Memory.Span, comparisonType)
```

<a id="sym-11857"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 159 · method

```
ToString()
```

AST · строки 159–162

```
161 Возвращает new string(Memory.Span)
```

<a id="sym-11858"></a>

## Equals

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 165 · method

```
Equals(StringView other)
```

AST · строки 165–168

```
167 Возвращает Equals(other, StringComparison.CurrentCulture)
```

<a id="sym-11859"></a>

## operator StringView

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 180 · method

```
operator StringView(string text)
```

Комментарий исходника

```
<summary>
Implicit conversion operator from a regular string
</summary>
<param name="text">The string to construct from</param>
```

<a id="sym-11860"></a>

## StringViewComparer

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 207 · method

```
StringViewComparer(StringComparison comparisonType)
```

Границы Ctags · строки 207–210

```
209 Записывает в ComparisonType значение comparisonType
```

<a id="sym-11861"></a>

## Equals

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 213 · method

```
Equals(StringView x, StringView y)
```

AST · строки 213–216

```
215 Возвращает x.Span.Equals(y.Span, ComparisonType)
```

<a id="sym-11862"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 219 · method

```
GetHashCode(StringView obj)
```

AST · строки 219–222

```
221 Возвращает String.GetHashCode(obj.Span, ComparisonType)
```

<a id="sym-11863"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 225 · method

```
Compare(StringView x, StringView y)
```

AST · строки 225–228

```
227 Возвращает x.Span.CompareTo(y.Span, ComparisonType)
```

<a id="sym-11864"></a>

## StringViewComparerUe

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 255 · method

```
StringViewComparerUe(StringComparison comparisonType)
```

Границы Ctags · строки 255–258

```
257 Записывает в ComparisonType значение comparisonType
```

<a id="sym-11865"></a>

## Equals

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 261 · method

```
Equals(StringView x, StringView y)
```

AST · строки 261–264

```
263 Возвращает x.Span.Equals(y.Span, ComparisonType)
```

<a id="sym-11866"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 267 · method

```
GetHashCode(StringView obj)
```

AST · строки 267–270

```
269 Возвращает String.GetHashCode(obj.Span, ComparisonType)
```

<a id="sym-11867"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/StringView.cs, строка 273 · method

```
Compare(StringView x, StringView y)
```

AST · строки 273–283

```
275 Если ComparisonType == StringComparison.OrdinalIgnoreCase
277   Возвращает StringUtils.CompareIgnoreCaseUe(x.Span, y.Span)
280 Иначе
281   Возвращает x.Span.CompareTo(y.Span, ComparisonType)
```

<a id="sym-11868"></a>

## GetLogicalProcessorInformationEx

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 34 · method

```
GetLogicalProcessorInformationEx(LogicalProcessorRelationship relationshipType, IntPtr buffer, ref uint returnedLength)
```

Явное объявление · строки 34–34

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11869"></a>

## sysctlbyname

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 39 · method

```
sysctlbyname(string name, out int oldp, ref ulong oldlenp, IntPtr newp, ulong newlen)
```

Явное объявление · строки 39–39

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11870"></a>

## sysctlbyname

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 43 · method

```
sysctlbyname(string name, out ulong oldp, ref ulong oldlenp, IntPtr newp, ulong newlen)
```

Явное объявление · строки 43–43

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11871"></a>

## GetLogicalProcessorCount

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 49 · method

```
GetLogicalProcessorCount()
```

AST · строки 49–106

```
52 Если OperatingSystem.IsWindows()
54   Объявляет — const int ERROR_INSUFFICIENT_BUFFER = 122;
57   Объявляет — uint returnLength = 0;
58   Если !GetLogicalProcessorInformationEx(LogicalProcessorRelationship.RelationGroup, IntPtr.Zero, ref returnLength) && Marshal.GetLastWin32Error() == ERROR_INSUFFICIENT_BUFFER
61     Объявляет — IntPtr ptr = Marshal.AllocHGlobal((int)returnLength);
62     Защищённый блок — try
64       Если GetLogicalProcessorInformationEx(LogicalProcessorRelationship.RelationGroup, ptr, ref returnLength)
66         Объявляет — int count = 0;
67         Цикл — for (int pos = 0; pos < returnLength;)
69           Объявляет — LogicalProcessorRelationship type = (LogicalProcessorRelationship)Marshal.ReadInt16(ptr, pos);
70           Если type == LogicalProcessorRelationship.RelationGroup
73             Объявляет — int groupRelationshipPos = pos + 8;
74             Объявляет — int activeGroupCount = Marshal.ReadInt16(ptr, groupRelationshipPos + 2);
77             Объявляет — int groupInfoPos = groupRelationshipPos + 24;
78             Цикл — for (int groupIdx = 0; groupIdx < activeGroupCount; groupIdx++)
80               Обновляет count операцией += с Marshal.ReadByte(ptr, groupInfoPos + 1)
81               Обновляет groupInfoPos операцией += с 40 + IntPtr.Size
84           Обновляет pos операцией += с Marshal.ReadInt32(ptr, pos + 4)
86         Возвращает count
89     finally
91       Вызывает Marshal.FreeHGlobal(ptr)
95 Иначе
95   Если OperatingSystem.IsLinux()
100     Объявляет — string output = RunProcessAndReturnStdOut("lscpu", "-p='SOCKET,CPU'");
101     Объявляет — List<string> cpus = [.. output.Split("\n", StringSplitOptions.None).Where(x => !x.StartsWith('#'))];
103     Возвращает cpus.Count
105 Возвращает Environment.ProcessorCount
```

<a id="sym-11872"></a>

## GetPhysicalProcessorCount

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 112 · method

```
GetPhysicalProcessorCount()
```

AST · строки 112–174

```
114 Если OperatingSystem.IsWindows()
116   Объявляет — const int ERROR_INSUFFICIENT_BUFFER = 122;
119   Объявляет — uint returnLength = 0;
120   Если !GetLogicalProcessorInformationEx(LogicalProcessorRelationship.RelationProcessorCore, IntPtr.Zero, ref returnLength) && Marshal.GetLastWin32Error() == ERROR_INSUFFICIENT_BUFFER
124     Объявляет — IntPtr ptr = Marshal.AllocHGlobal((int)returnLength);
125     Защищённый блок — try
127       Если GetLogicalProcessorInformationEx(LogicalProcessorRelationship.RelationProcessorCore, ptr, ref returnLength)
132         Объявляет — int count = 0;
133         Цикл — for (int pos = 0; pos < returnLength;)
135           Объявляет — LogicalProcessorRelationship type = (LogicalProcessorRelationship)Marshal.ReadInt16(ptr, pos);
137           Если type == LogicalProcessorRelationship.RelationProcessorCore
139             Операция — count++
142           Обновляет pos операцией += с Marshal.ReadInt32(ptr, pos + 4)
145         Возвращает count
148     finally
150       Вызывает Marshal.FreeHGlobal(ptr)
154 Иначе
154   Если OperatingSystem.IsMacOS()
156     Объявляет — ulong size = 4;
157     Если 0 == sysctlbyname("hw.physicalcpu", out int value, ref size, IntPtr.Zero, 0)
159       Возвращает value
162   Иначе
162     Если OperatingSystem.IsLinux()
167       Объявляет — string output = RunProcessAndReturnStdOut("lscpu", "-p='SOCKET,CORE'");
168       Объявляет — HashSet<string> cpus = [.. output.Split("\n", StringSplitOptions.None).Where(x => !x.StartsWith('#'))];
170       Возвращает cpus.Count
173 Возвращает -1
```

<a id="sym-11873"></a>

## IsAsymmetricalProcessor

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 180 · method

```
IsAsymmetricalProcessor()
```

AST · строки 180–191

```
182 Объявляет — int logicalCores = GetLogicalProcessorCount();
183 Объявляет — int physicalCores = GetPhysicalProcessorCount();
185 Если physicalCores <= 0 || physicalCores == logicalCores
187   Возвращает false
190 Возвращает logicalCores != physicalCores * 2
```

<a id="sym-11874"></a>

## GetAvailableMemoryBytes

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 202 · method

```
GetAvailableMemoryBytes()
```

AST · строки 202–207

```
204 Объявляет — GCMemoryInfo memoryInfo = GC.GetGCMemoryInfo();
206 Возвращает memoryInfo.TotalAvailableMemoryBytes != 0 ? memoryInfo.TotalAvailableMemoryBytes : -1
```

<a id="sym-11875"></a>

## GlobalMemoryStatusEx

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 227 · method

```
GlobalMemoryStatusEx(ref MemoryStatusEx lpBuffer)
```

Явное объявление · строки 227–227

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11876"></a>

## host_statistics64

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 294 · method

```
host_statistics64(IntPtr hostPriv, int flavor, out VmStatistics64 hostInfo64Out, ref uint hostInfoCount)
```

Явное объявление · строки 294–294

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11877"></a>

## mach_host_self

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 299 · method

```
mach_host_self()
```

Явное объявление · строки 299–299

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11878"></a>

## GetTotalSystemMemoryBytes

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 306 · method

```
GetTotalSystemMemoryBytes()
```

AST · строки 306–310

```
308 Объявляет — GCMemoryInfo memoryInfo = GC.GetGCMemoryInfo();
309 Возвращает memoryInfo.TotalAvailableMemoryBytes
```

<a id="sym-11879"></a>

## GetFreeMemoryBytes

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 317 · method

```
GetFreeMemoryBytes()
```

AST · строки 317–356

```
319 Объявляет — long freeMemoryBytes = -1;
321 Объявляет — GCMemoryInfo memoryInfo = GC.GetGCMemoryInfo();
323 Если memoryInfo.TotalAvailableMemoryBytes != 0
325   Записывает в freeMemoryBytes значение memoryInfo.TotalAvailableMemoryBytes - memoryInfo.MemoryLoadBytes
331 Если OperatingSystem.IsMacOS()
334   Объявляет — const int HOST_VM_INFO64 = 4;
336   Объявляет — int hostVmInfo64Count = Marshal.SizeOf(typeof(VmStatistics64)) / 4;
338   Объявляет — VmStatistics64 vmStats;
339   Объявляет — uint structSize = (uint)hostVmInfo64Count;
340   Объявляет — IntPtr host = mach_host_self();
341   Если host_statistics64(host, HOST_VM_INFO64, out vmStats, ref structSize) != 0
344     Возвращает freeMemoryBytes
347   Объявляет — ulong outSize = 4;
348   Если 0 != sysctlbyname("hw.pagesize", out int pageSize, ref outSize, IntPtr.Zero, 0)
350     Записывает в pageSize значение 4096
353   Обновляет freeMemoryBytes операцией += с (long)pageSize * (long)vmStats._externalPageCount
355 Возвращает freeMemoryBytes
```

<a id="sym-11880"></a>

## GetCurrentCommittedMemoryBytes

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 365 · method

```
GetCurrentCommittedMemoryBytes()
```

AST · строки 365–401

```
367 Если OperatingSystem.IsWindows()
369   Объявляет — MemoryStatusEx status = new() { _dwLength = (uint)Marshal.SizeOf<MemoryStatusEx>() };
370   Если GlobalMemoryStatusEx(ref status)
372     Возвращает (long)(status._ullTotalPageFile - status._ullAvailPageFile)
375 Иначе
375   Если OperatingSystem.IsLinux()
377     Объявляет — long kb = ReadProcMemInfoKilobytes("Committed_AS");
378     Если kb >= 0
380       Возвращает kb * 1024L
383   Иначе
383     Если OperatingSystem.IsMacOS()
385       Объявляет — const int HOST_VM_INFO64 = 4;
386       Объявляет — int hostVmInfo64Count = Marshal.SizeOf(typeof(VmStatistics64)) / 4;
387       Объявляет — uint structSize = (uint)hostVmInfo64Count;
388       Объявляет — IntPtr host = mach_host_self();
389       Если host_statistics64(host, HOST_VM_INFO64, out VmStatistics64 vmStats, ref structSize) == 0
391         Объявляет — ulong outSize = 4;
392         Если 0 != sysctlbyname("hw.pagesize", out int pageSize, ref outSize, IntPtr.Zero, 0)
394           Записывает в pageSize значение 4096
396         Объявляет — long committed = (long)pageSize * ((long)vmStats._wireCount + vmStats._activeCount + vmStats._inactiveCount + vmStats._compressorPageCount);
397         Возвращает committed
400 Возвращает -1
```

<a id="sym-11881"></a>

## GetMaxCommittedMemoryBytes

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 410 · method

```
GetMaxCommittedMemoryBytes()
```

AST · строки 410–437

```
412 Если OperatingSystem.IsWindows()
414   Объявляет — MemoryStatusEx status = new() { _dwLength = (uint)Marshal.SizeOf<MemoryStatusEx>() };
415   Если GlobalMemoryStatusEx(ref status)
417     Возвращает (long)status._ullTotalPageFile
420 Иначе
420   Если OperatingSystem.IsLinux()
422     Объявляет — long kb = ReadProcMemInfoKilobytes("CommitLimit");
423     Если kb >= 0
425       Возвращает kb * 1024L
428   Иначе
428     Если OperatingSystem.IsMacOS()
430       Объявляет — ulong outSize = sizeof(ulong);
431       Если 0 == sysctlbyname("hw.memsize", out ulong memSize, ref outSize, IntPtr.Zero, 0)
433         Возвращает (long)memSize
436 Возвращает -1
```

<a id="sym-11882"></a>

## ReadProcMemInfoKilobytes

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 441 · method

```
ReadProcMemInfoKilobytes(string key)
```

AST · строки 441–461

```
443 Объявляет — string prefix = key + ":";
444 Перебор — foreach (string line in File.ReadLines("/proc/meminfo"))
446   Если line.StartsWith(prefix, StringComparison.Ordinal)
448     Объявляет — ReadOnlySpan<char> span = line.AsSpan(prefix.Length).Trim();
450     Если span.EndsWith(" kB", StringComparison.OrdinalIgnoreCase)
452       Записывает в span значение span[..^3]
454     Если long.TryParse(span, out long value)
456       Возвращает value
460 Возвращает -1
```

<a id="sym-11883"></a>

## PdhOpenQueryW

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 469 · method

```
PdhOpenQueryW([MarshalAs(UnmanagedType.LPWStr)] string? szDataSource, UIntPtr dwUserData, out IntPtr phQuery)
```

Явное объявление · строки 469–469

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11884"></a>

## PdhAddCounter

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 473 · method

```
PdhAddCounter(IntPtr hQuery, string szFullCounterPath, IntPtr dwUserData, out IntPtr phCounter)
```

Явное объявление · строки 473–473

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11885"></a>

## PdhCollectQueryData

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 477 · method

```
PdhCollectQueryData(IntPtr phQuery)
```

Явное объявление · строки 477–477

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11886"></a>

## PdhGetFormattedCounterValue

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 488 · method

```
PdhGetFormattedCounterValue(IntPtr phCounter, uint dwFormat, IntPtr lpdwType, out PdhFmtCounterValue pValue)
```

Явное объявление · строки 488–488

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-11887"></a>

## GetTotalCpuUtilization

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 499 · method

```
GetTotalCpuUtilization(out float utilization)
```

AST · строки 499–543

```
501 Записывает в utilization значение 0.0f
502 Если OperatingSystem.IsWindows()
504   Объявляет — const uint ERROR_SUCCESS = 0;
505   Если !s_cpuInitialized
507     Если PdhOpenQueryW(null, UIntPtr.Zero, out s_cpuQuery) == ERROR_SUCCESS
509       Если PdhAddCounter(s_cpuQuery, "\\Processor(_Total)\\% Processor Time", IntPtr.Zero, out s_cpuTotal) != ERROR_SUCCESS
511         Возвращает false
514       Если PdhCollectQueryData(s_cpuQuery) != ERROR_SUCCESS
516         Возвращает false
519       Записывает в s_cpuInitialized значение true
523   Если s_cpuInitialized
525     Объявляет — const uint PDH_FMT_DOUBLE = 0x00000200;
527     Если PdhCollectQueryData(s_cpuQuery) != ERROR_SUCCESS
529       Возвращает false
532     Если PdhGetFormattedCounterValue(s_cpuTotal, PDH_FMT_DOUBLE, IntPtr.Zero, out PdhFmtCounterValue counterVal) != ERROR_SUCCESS
534       Возвращает false
537     Записывает в utilization значение (float)counterVal._doubleValue
538     Возвращает true
542 Возвращает false
```

<a id="sym-11888"></a>

## RunProcessAndReturnStdOut

Source/Programs/Shared/EpicGames.Core/SystemUtils.cs, строка 549 · method

```
RunProcessAndReturnStdOut(string command, string args)
```

AST · строки 549–580

```
556 Записывает в args значение args.Replace('\'', '\"') ?? String.Empty
558 Объявляет — ProcessStartInfo startInfo = new(command, args) { UseShellExecute = false, RedirectStandardOutput = true, RedirectStandardError = true, CreateNoWindow = true, StandardOutputEncoding = Encoding.UTF8, };
566 Объявляет — using Process localProcess = Process.Start(startInfo)!;
567 Объявляет — string output = localProcess.StandardOutput.ReadToEnd().Trim();
568 Объявляет — string error = localProcess.StandardError.ReadToEnd().Trim();
569 Вызывает localProcess.WaitForExit()
571 Если error.Length > 0
573   Если output.Length > 0
575     Обновляет output операцией += с Environment.NewLine
577   Обновляет output операцией += с error
579 Возвращает output
```

<a id="sym-11889"></a>

## DataRouterEvent

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 90 · method

```
DataRouterEvent(string inAppId, string inAppVersion, string inAppEnvironment, string inUploadType, string inUserId, string inSessionId, DateTime? inTimeStamp = null)
```

Границы Ctags · строки 90–99

```
92 Записывает в AppId значение inAppId
93 Записывает в AppVersion значение inAppVersion
94 Записывает в AppEnvironment значение inAppEnvironment
95 Записывает в UploadType значение inUploadType
96 Записывает в UserId значение inUserId
97 Записывает в SessionId значение inSessionId
98 Записывает в TimeStamp значение inTimeStamp ?? DateTime.UtcNow
```

<a id="sym-11890"></a>

## GetUrlParameters

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 106 · method

```
GetUrlParameters()
```

AST · строки 106–113

```
108 Объявляет — string urlParameters = $"AppID={AppId}&AppVersion={AppVersion}&AppEnvironment={AppEnvironment}&UploadType={UploadType}";
109 Обновляет urlParameters операцией += с !String.IsNullOrEmpty(UserId) ? $"&UserID={UserId}" : String.Empty
110 Обновляет urlParameters операцией += с !String.IsNullOrEmpty(SessionId) ? $"&SessionID={SessionId}" : String.Empty
112 Возвращает urlParameters
```

<a id="sym-11891"></a>

## OverrideAppId

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 120 · method

```
OverrideAppId(string appId)
```

AST · строки 120–123

```
122 Записывает в AppId значение appId
```

<a id="sym-11892"></a>

## Read

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 169 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 169–172

```
171 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-11893"></a>

## Write

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 180 · method

```
Write(Utf8JsonWriter writer, SerializedDataRouterPost value, JsonSerializerOptions options)
```

AST · строки 180–190

```
182 Вызывает writer.WriteStartObject()
183 Вызывает writer.WriteStartArray("Events")
184 Перебор — foreach (string serializedEvent in value.EventsSerialized)
186   Вызывает writer.WriteRawValue(serializedEvent)
188 Вызывает writer.WriteEndArray()
189 Вызывает writer.WriteEndObject()
```

<a id="sym-11894"></a>

## Read

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 206 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 206–209

```
208 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-11895"></a>

## Write

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 217 · method

```
Write(Utf8JsonWriter writer, DateTime value, JsonSerializerOptions options)
```

AST · строки 217–233

```
219 Объявляет — TimeSpan offset = DateTime.UtcNow - value;
221 Если offset.Ticks <= 0
223   Записывает в offset значение TimeSpan.Zero
225 Иначе
225   Если offset.TotalDays > 1.0
227     Записывает в offset значение new TimeSpan(23, 59, 59)
230 Объявляет — string offsetString = offset.ToString(@"hh\:mm\:ss\.fff");
232 Вызывает writer.WriteStringValue($"+{offsetString}")
```

<a id="sym-11896"></a>

## Read

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 249 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 249–252

```
251 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-11897"></a>

## Write

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 260 · method

```
Write(Utf8JsonWriter writer, DateTime value, JsonSerializerOptions options)
```

AST · строки 260–264

```
262 Объявляет — TimeSpan diff = value.ToUniversalTime() - DateTime.UnixEpoch;
263 Вызывает writer.WriteNumberValue(diff.TotalSeconds)
```

<a id="sym-11898"></a>

## Read

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 280 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 280–283

```
282 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-11899"></a>

## Write

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 291 · method

```
Write(Utf8JsonWriter writer, TimeSpan value, JsonSerializerOptions options)
```

AST · строки 291–294

```
293 Вызывает writer.WriteNumberValue(value.TotalSeconds)
```

<a id="sym-11900"></a>

## SetHttpClientHeaders

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 386 · method

```
SetHttpClientHeaders()
```

AST · строки 386–403

```
388 Если HttpClient.DefaultRequestHeaders.UserAgent.Count == 0
390   Объявляет — Assembly? entryAssembly = Assembly.GetEntryAssembly();
391   Если entryAssembly != null
393     Объявляет — string productName = String.IsNullOrEmpty(entryAssembly.GetName().Name) ? GetType().Name : entryAssembly.GetName().Name!;
394     Объявляет — string productVersion = entryAssembly.GetName().Version == null ? "1.0.0.0" : entryAssembly.GetName().Version!.ToString();
395     Объявляет — ProductInfoHeaderValue userAgent = new(productName, productVersion);
396     Вызывает HttpClient.DefaultRequestHeaders.UserAgent.Add(userAgent)
399   Иначе
400     Вызывает HttpClient.DefaultRequestHeaders.UserAgent.Add(new ProductInfoHeaderValue(GetType().Name, "1.0.0.0"))
```

<a id="sym-11901"></a>

## DataRouterTelemetryService

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 410 · method

```
DataRouterTelemetryService(HttpClient inHttpClient, Uri inBaseAddress)
```

Границы Ctags · строки 410–429

```
412 Область использования — using (ILoggerFactory loggerFactory = LoggerFactory.Create(builder => { builder .ClearProviders() .AddConsole(); }))
419   Записывает в Logger значение loggerFactory.CreateLogger<DataRouterTelemetryService>()
422 Записывает в HttpClient значение inHttpClient
423 Записывает в BaseAddress значение inBaseAddress
424 Вызывает SetHttpClientHeaders()
425 Объявляет — Task<HttpResponseMessage> initializeConnectionFireAndForget = HeadRequestAsync();
427 Записывает в _autoFlushTimer.Interval значение AutoFlushIntervalMilliseconds
428 Обновляет _autoFlushTimer.Elapsed операцией += с AutoFlushEventsAsync
```

<a id="sym-11902"></a>

## RecordEvent

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 448 · method

```
RecordEvent(DataRouterEvent eventData)
```

AST · строки 448–451

```
450 Вызывает EventsQueue.Enqueue(eventData)
```

<a id="sym-11903"></a>

## FlushEvents

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 454 · method

```
FlushEvents()
```

AST · строки 454–463

```
456 Объявляет — bool isAutoFlushEnabled = _autoFlushTimer.Enabled;
457 Записывает в _autoFlushTimer.Enabled значение false
459 Объявляет — Task flushTask = Task.Run(async () => await FlushEventsAsync());
460 Вызывает flushTask.Wait(millisecondsTimeout: _autoFlushIntervalMilliseconds)
462 Записывает в _autoFlushTimer.Enabled значение isAutoFlushEnabled
```

<a id="sym-11904"></a>

## CreateBatchedSerializedDataRouterPosts

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 471 · method

```
CreateBatchedSerializedDataRouterPosts(DataRouterPost inPost, string postURI, out List<SerializedDataRouterPost> outPostsList)
```

AST · строки 471–512

```
473 Записывает в outPostsList значение []
475 Объявляет — SerializedDataRouterPost currentBatch = new();
477 Объявляет — int currentBatchSize = DataRouterPostEmptyJsonLength;
480 Перебор — foreach (object @event in inPost.Events)
482   Объявляет — string serializedEvent = JsonSerializer.Serialize(@event);
484   Объявляет — int sizeOfEvent = serializedEvent.Length;
487   Если sizeOfEvent > MaxEventSize
489     Вызывает Logger.LogError("Unable to send DataRouter event with uri '{PostURI}' because event size was over the max of {MaxEventSize} bytes.", postURI, MaxEventSize)
490     Переходит к следующей итерации — continue;
493   Иначе
493     Если currentBatchSize + sizeOfEvent > MaxEventSize
495       Вызывает outPostsList.Add(currentBatch)
497       Записывает в currentBatchSize значение DataRouterPostEmptyJsonLength
499       Записывает в currentBatch значение new SerializedDataRouterPost()
502     Иначе
503       Вызывает currentBatch.EventsSerialized.Add(serializedEvent)
505       Обновляет currentBatchSize операцией += с sizeOfEvent + 1
508 Если currentBatch.EventsSerialized.Count > 0
510   Вызывает outPostsList.Add(currentBatch)
```

<a id="sym-11905"></a>

## PostRequestAsync

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 520 · method

```
PostRequestAsync(string postDataKey, string jsonBody)
```

AST · строки 520–525

```
522 Объявляет — using HttpRequestMessage postRequest = new(HttpMethod.Post, $"{BaseAddress}?{postDataKey}");
523 Записывает в postRequest.Content значение new StringContent(jsonBody, System.Text.Encoding.UTF8, "application/json")
524 Возвращает await HttpClient.SendAsync(postRequest)
```

<a id="sym-11906"></a>

## HeadRequestAsync

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 531 · method

```
HeadRequestAsync()
```

AST · строки 531–535

```
533 Объявляет — using HttpRequestMessage headRequest = new(HttpMethod.Head, $"{BaseAddress}");
534 Возвращает await Task.Run(async () => await HttpClient.SendAsync(headRequest))
```

<a id="sym-11907"></a>

## FlushEventsAsync

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 541 · method

```
FlushEventsAsync()
```

AST · строки 541–611

```
543 Объявляет — ConcurrentDictionary<string, DataRouterPost> posts = new();
544 Объявляет — DataRouterEvent? eventData;
545 Цикл с условием — while (EventsQueue.TryDequeue(out eventData))
547   Объявляет — string requestUri = eventData.GetUrlParameters();
548   Если !posts.ContainsKey(requestUri)
550     Если !posts.TryAdd(requestUri, new DataRouterPost())
552       Вызывает Logger.LogWarning("Failed to Flush RequestUri: {RequestUri}", requestUri)
556   Вызывает posts[requestUri].Events.Add((DataRouterEvent)eventData)
559 Если IsDryRun
561   Перебор — foreach (KeyValuePair<string, DataRouterPost> postData in posts)
563     Вызывает Logger.LogInformation("curl -H 'Content-Type: application/json' \\\n-H 'User-Agent:{UserAgent}' \\\n-X POST \\\n -d '{Data}' \\\n{Key}", HttpClient.DefaultRequestHeaders.UserAgent, JsonSerializer.Serialize(postData.Value, new JsonSerializerOptions { WriteIndented = true }), postData.Key)
566   Завершает вызов без значения
569 Объявляет — JsonSerializerOptions serializeOptions = new() { WriteIndented = false, Converters = { new SerializedDataRouterPostConverter() } };
578 Объявляет — List<Task<HttpResponseMessage>> postRequests = [];
579 Перебор — foreach (KeyValuePair<string, DataRouterPost> postData in posts)
582   Вызывает CreateBatchedSerializedDataRouterPosts(postData.Value, postData.Key, out List<SerializedDataRouterPost> serializedPosts)
584   Перебор — foreach (SerializedDataRouterPost serializedPost in serializedPosts)
586     Объявляет — string jsonBody = JsonSerializer.Serialize(serializedPost, serializeOptions);
588     Вызывает postRequests.Add(PostRequestAsync(postData.Key, jsonBody))
592 Защищённый блок — try
594   Объявляет — HttpResponseMessage[] responses = await Task.WhenAll(postRequests);
595   Перебор — foreach (HttpResponseMessage? postResponse in responses)
597     Вызывает Logger.LogDebug("{RequestUri} finished with status {StatusCode}", postResponse.RequestMessage?.RequestUri, postResponse.StatusCode)
600   Обработчик исключения — catch (HttpRequestException ex)
602     Вызывает Logger.LogError("{Exception}", ex.Message)
604   Обработчик исключения — catch (TaskCanceledException /*ex*/)
607   Обработчик исключения — catch (Exception ex)
609     Вызывает Logger.LogError("{Exception}", ex.ToString())
```

<a id="sym-11908"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 614 · method

```
Dispose()
```

AST · строки 614–618

```
616 Вызывает Dispose(true)
617 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-11909"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Telemetry/DataRouterTelemetryService.cs, строка 624 · method

```
Dispose(bool disposing)
```

AST · строки 624–636

```
626 Записывает в _autoFlushTimer.Enabled значение false
629 Вызывает FlushEvents()
631 Вызывает _autoFlushTimer.Dispose()
633 Если disposing
```

<a id="sym-11910"></a>

## GetRetryPolicy

Source/Programs/Shared/EpicGames.Core/Telemetry/DefaultTelemetryHttpClient.cs, строка 21 · method

```
GetRetryPolicy()
```

AST · строки 21–30

```
23 Возвращает HttpPolicyExtensions // 408, 5XX responses .HandleTransientHttpError() // 504 should have been covered by HandleTransientHttpError but adding here to be safe .OrResult(msg => msg.StatusCode == System.Net.HttpStatusCode.NotFound || msg.StatusCode == System.Net.HttpStatusCode.GatewayTimeout) .WaitAndRetryAsync(3, retryAttempt => TimeSpan.FromSeconds(Math.Pow(2, retryAttempt)))
```

<a id="sym-11911"></a>

## GetClient

Source/Programs/Shared/EpicGames.Core/Telemetry/DefaultTelemetryHttpClient.cs, строка 36 · method

```
GetClient()
```

AST · строки 36–49

```
39 Объявляет — HttpMessageHandler socketHandler = HttpMessageHandlers.CreateDefaultHandler();
41 Операция — #pragma warning disable CA2000 // Dispose objects before losing scope
42 Объявляет — PolicyHttpMessageHandler pollyHandler = new(GetRetryPolicy()) { InnerHandler = socketHandler, };
46 Операция — #pragma warning restore CA2000 // Dispose objects before losing scope
48 Возвращает new HttpClient(pollyHandler)
```

<a id="sym-11912"></a>

## SimpleJsonTelemetry

Source/Programs/Shared/EpicGames.Core/Telemetry/SimpleJsonTelemetry.cs, строка 22 · method

```
SimpleJsonTelemetry(string server)
```

Границы Ctags · строки 22–28

```
24 Записывает в _httpClient значение new() { BaseAddress = new Uri(server), }
```

<a id="sym-11913"></a>

## ~SimpleJsonTelemetry

Source/Programs/Shared/EpicGames.Core/Telemetry/SimpleJsonTelemetry.cs, строка 33 · method

```
~SimpleJsonTelemetry()
```

Границы Ctags · строки 33–36

```
35 Вызывает Dispose(disposing: false)
```

<a id="sym-11914"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Telemetry/SimpleJsonTelemetry.cs, строка 64 · method

```
Dispose()
```

AST · строки 64–68

```
66 Вызывает Dispose(disposing: true)
67 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-11915"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/Telemetry/SimpleJsonTelemetry.cs, строка 74 · method

```
Dispose(bool disposing)
```

AST · строки 74–85

```
76 Если !_disposed
78   Если disposing
80     Вызывает _httpClient.Dispose()
83   Записывает в _disposed значение true
```

<a id="sym-11916"></a>

## RecordEvent

Source/Programs/Shared/EpicGames.Core/Telemetry/TelemetryService.cs, строка 21 · method

```
RecordEvent(T eventData)
```

Комментарий исходника

```
<summary>
Record an event to be processed
</summary>
<param name="eventData">The event to record</param>
```

<a id="sym-11917"></a>

## FlushEvents

Source/Programs/Shared/EpicGames.Core/Telemetry/TelemetryService.cs, строка 26 · method

```
FlushEvents()
```

Комментарий исходника

```
<summary>
Function to flush pending events
</summary>
```

<a id="sym-11918"></a>

## ThreadPoolWorkQueue

Source/Programs/Shared/EpicGames.Core/ThreadPoolWorkQueue.cs, строка 40 · method

```
ThreadPoolWorkQueue()
```

Границы Ctags · строки 40–42

```
41 Пустое тело функции.
```

<a id="sym-11919"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/ThreadPoolWorkQueue.cs, строка 47 · method

```
Dispose()
```

AST · строки 47–65

```
49 Если _emptyEvent != null
53   Вызывает SetEventState()
54   Вызывает _emptyEvent.WaitOne()
57   Под блокировкой — lock (_lockObject)
59     Вызывает _emptyEvent.Dispose()
60     Записывает в _emptyEvent значение null
63   Вызывает RethrowExceptions()
```

<a id="sym-11920"></a>

## Enqueue

Source/Programs/Shared/EpicGames.Core/ThreadPoolWorkQueue.cs, строка 76 · method

```
Enqueue(Action actionToExecute)
```

AST · строки 76–88

```
78 Если Interlocked.Increment(ref _numOutstandingJobs) == 1
80   Вызывает SetEventState()
83 Ветка препроцессора — #if SINGLE_THREAD
84   Вызывает Execute(ActionToExecute)
85   Ветка препроцессора — #else
86     Вызывает ThreadPool.QueueUserWorkItem(Execute, actionToExecute)
```

<a id="sym-11921"></a>

## GetEmptyEvent

Source/Programs/Shared/EpicGames.Core/ThreadPoolWorkQueue.cs, строка 116 · method

```
GetEmptyEvent()
```

AST · строки 116–120

```
118 Объявляет — ManualResetEvent? emptyEvent = _emptyEvent ?? throw new ObjectDisposedException(typeof(ThreadPoolWorkQueue).Name);
119 Возвращает emptyEvent
```

<a id="sym-11922"></a>

## Wait

Source/Programs/Shared/EpicGames.Core/ThreadPoolWorkQueue.cs, строка 125 · method

```
Wait()
```

AST · строки 125–129

```
127 Вызывает GetEmptyEvent().WaitOne()
128 Вызывает RethrowExceptions()
```

<a id="sym-11923"></a>

## Wait

Source/Programs/Shared/EpicGames.Core/ThreadPoolWorkQueue.cs, строка 136 · method

```
Wait(int millisecondsTimeout)
```

AST · строки 136–139

```
138 Возвращает Wait(TimeSpan.FromMilliseconds(millisecondsTimeout))
```

<a id="sym-11924"></a>

## Wait

Source/Programs/Shared/EpicGames.Core/ThreadPoolWorkQueue.cs, строка 146 · method

```
Wait(TimeSpan timeout)
```

AST · строки 146–154

```
148 Объявляет — bool bResult = GetEmptyEvent().WaitOne(timeout);
149 Если bResult
151   Вызывает RethrowExceptions()
153 Возвращает bResult
```

<a id="sym-11925"></a>

## RethrowExceptions

Source/Programs/Shared/EpicGames.Core/ThreadPoolWorkQueue.cs, строка 159 · method

```
RethrowExceptions()
```

AST · строки 159–165

```
161 Если !_exceptions.IsEmpty
163   Выбрасывает исключение — throw new AggregateException(_exceptions.AsEnumerable());
```

<a id="sym-11926"></a>

## SetEventState

Source/Programs/Shared/EpicGames.Core/ThreadPoolWorkQueue.cs, строка 172 · method

```
SetEventState()
```

AST · строки 172–188

```
174 Под блокировкой — lock (_lockObject)
176   Если _emptyEvent != null
178     Если Interlocked.CompareExchange(ref _numOutstandingJobs, 0, 0) > 0
180       Вызывает _emptyEvent.Reset()
183     Иначе
184       Вызывает _emptyEvent.Set()
```

<a id="sym-11927"></a>

## AddMetadata

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 24 · method

```
AddMetadata(string name, string value)
```

Комментарий исходника

```
<summary>
Adds additional metadata to this scope
</summary>
<param name="name">Name of the key</param>
<param name="value">Value for this metadata</param>
```

<a id="sym-11928"></a>

## Create

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 39 · method

```
Create(string operation, string? resource, string? service)
```

Комментарий исходника

```
<summary>
Create a new trace span
</summary>
<param name="operation">Name of the operation</param>
<param name="resource">Resource that the operation is being performed on</param>
<param name="service">Name of the service</param>
<returns>New span instance</returns>
```

<a id="sym-11929"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 44 · method

```
Flush()
```

Комментарий исходника

```
<summary>
Flush all the current trace data
</summary>
```

<a id="sym-11930"></a>

## TraceSpanImpl

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 61 · method

```
TraceSpanImpl(string name, string? resource, string? service)
```

Границы Ctags · строки 61–67

```
63 Записывает в Name значение name
64 Записывает в Resource значение resource
65 Записывает в Service значение service
66 Записывает в StartTime значение DateTimeOffset.Now
```

<a id="sym-11931"></a>

## AddMetadata

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 69 · method

```
AddMetadata(string name, string value)
```

AST · строки 69–72

```
71 Записывает в Metadata[name] значение value
```

<a id="sym-11932"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 74 · method

```
Dispose()
```

AST · строки 74–80

```
76 Если FinishTime == null
78   Записывает в FinishTime значение DateTimeOffset.Now
```

<a id="sym-11933"></a>

## JsonTraceSink

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 97 · method

```
JsonTraceSink(DirectoryReference telemetryDir)
```

Границы Ctags · строки 97–100

```
99 Записывает в _telemetryDir значение telemetryDir
```

<a id="sym-11934"></a>

## Create

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 105 · method

```
Create(string name, string? resource = null, string? service = null)
```

AST · строки 105–110

```
107 Объявляет — TraceSpanImpl span = new(name, resource, service);
108 Вызывает _spans.Add(span)
109 Возвращает span
```

<a id="sym-11935"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 115 · method

```
Flush()
```

AST · строки 115–129

```
121 Защищённый блок — try
123   Вызывает FlushImpl()
125   Обработчик исключения — catch (NullReferenceException ex)
127     Вызывает Log.Logger.LogInformation(ex, "Caught NullReferenceException when flushing JsonTraceSink: {Exception}", ex)
```

<a id="sym-11936"></a>

## FlushImpl

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 131 · method

```
FlushImpl()
```

AST · строки 131–173

```
133 Объявляет — FileReference file;
134 Область использования — using (Process process = Process.GetCurrentProcess())
136   Вызывает DirectoryReference.CreateDirectory(_telemetryDir)
138   Объявляет — string fileName = String.Format("{0}.{1}.{2}.json", Path.GetFileName(Assembly.GetEntryAssembly()!.Location), process.Id, process.StartTime.Ticks);
139   Записывает в file значение FileReference.Combine(_telemetryDir, fileName)
142 Объявляет — using FileStream stream = new(file.FullName, FileMode.Create, FileAccess.Write, FileShare.Read);
143 Объявляет — using Utf8JsonWriter writer = new(stream, new JsonWriterOptions { Indented = true });
144 Вызывает writer.WriteStartObject()
145 Вызывает writer.WriteStartArray("Spans")
146 Перебор — foreach (TraceSpanImpl span in _spans)
148   Если span.FinishTime != null
150     Вызывает writer.WriteStartObject()
151     Вызывает writer.WriteString("Name", span.Name)
152     Если span.Resource != null
154       Вызывает writer.WriteString("Resource", span.Resource)
156     Если span.Service != null
158       Вызывает writer.WriteString("Service", span.Service)
160     Вызывает writer.WriteString("StartTime", span.StartTime.ToString("o", CultureInfo.InvariantCulture))
161     Вызывает writer.WriteString("FinishTime", span.FinishTime.Value.ToString("o", CultureInfo.InvariantCulture))
162     Вызывает writer.WriteStartObject("Metadata")
163     Перебор — foreach (KeyValuePair<string, string> pair in span.Metadata)
165       Вызывает writer.WriteString(pair.Key, pair.Value)
167     Вызывает writer.WriteEndObject()
168     Вызывает writer.WriteEndObject()
171 Вызывает writer.WriteEndArray()
172 Вызывает writer.WriteEndObject()
```

<a id="sym-11937"></a>

## CombinedTraceSpan

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 185 · method

```
CombinedTraceSpan(ITraceSpan[] spans)
```

Границы Ctags · строки 185–188

```
187 Записывает в _spans значение spans
```

<a id="sym-11938"></a>

## AddMetadata

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 190 · method

```
AddMetadata(string name, string value)
```

AST · строки 190–196

```
192 Перебор — foreach (ITraceSpan span in _spans)
194   Вызывает span.AddMetadata(name, value)
```

<a id="sym-11939"></a>

## Dispose

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 198 · method

```
Dispose()
```

AST · строки 198–204

```
200 Перебор — foreach (ITraceSpan span in _spans)
202   Вызывает span.Dispose()
```

<a id="sym-11940"></a>

## GetDefaultSinks

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 216 · method

```
GetDefaultSinks()
```

AST · строки 216–227

```
218 Объявляет — List<ITraceSink> sinks = [];
220 Объявляет — string? telemetryDir = Environment.GetEnvironmentVariable("UE_TELEMETRY_DIR");
221 Если telemetryDir != null
223   Вызывает sinks.Add(new JsonTraceSink(new DirectoryReference(telemetryDir)))
226 Возвращает sinks
```

<a id="sym-11941"></a>

## AddSink

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 233 · method

```
AddSink(ITraceSink sink)
```

AST · строки 233–236

```
235 Вызывает s_sinks.Add(sink)
```

<a id="sym-11942"></a>

## RemoveSink

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 242 · method

```
RemoveSink(ITraceSink sink)
```

AST · строки 242–245

```
244 Вызывает s_sinks.Remove(sink)
```

<a id="sym-11943"></a>

## Create

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 250 · method

```
Create(string operation, string? resource = null, string? service = null)
```

AST · строки 250–264

```
252 Если s_sinks.Count == 0
254   Возвращает new CombinedTraceSpan([])
256 Иначе
256   Если s_sinks.Count == 1
258     Возвращает s_sinks[0].Create(operation, resource, service)
261   Иначе
262     Возвращает new CombinedTraceSpan([.. s_sinks.ConvertAll(x => x.Create(operation, resource, service))])
```

<a id="sym-11944"></a>

## Flush

Source/Programs/Shared/EpicGames.Core/TraceSpan.cs, строка 269 · method

```
Flush()
```

AST · строки 269–275

```
271 Перебор — foreach (ITraceSink sink in s_sinks)
273   Вызывает sink.Flush()
```

<a id="sym-11945"></a>

## UHTTargetSettings

Source/Programs/Shared/EpicGames.Core/UHTTypes.cs, строка 142 · method

```
UHTTargetSettings()
```

Границы Ctags · строки 142–144

```
143 Пустое тело функции.
```

<a id="sym-11946"></a>

## UHTTargetSettings

Source/Programs/Shared/EpicGames.Core/UHTTypes.cs, строка 147 · method

```
UHTTargetSettings(BinaryArchiveReader reader)
```

Границы Ctags · строки 147–152

```
149 Записывает в CompiledInObjectFormat значение Enum.Parse<UhtCompiledInObjectFormat>(reader.ReadString()!)
150 Записывает в GenerateEnumMaxValues значение reader.ReadBool()
151 Записывает в ValidateModuleDependencies значение reader.ReadBool()
```

<a id="sym-11947"></a>

## Write

Source/Programs/Shared/EpicGames.Core/UHTTypes.cs, строка 154 · method

```
Write(BinaryArchiveWriter writer)
```

AST · строки 154–159

```
156 Вызывает writer.WriteString(CompiledInObjectFormat.ToString())
157 Вызывает writer.WriteBool(GenerateEnumMaxValues)
158 Вызывает writer.WriteBool(ValidateModuleDependencies)
```

<a id="sym-11948"></a>

## Write

Source/Programs/Shared/EpicGames.Core/UHTTypes.cs, строка 161 · method

```
Write(IMemoryWriter writer)
```

AST · строки 161–166

```
163 Вызывает writer.WriteString(CompiledInObjectFormat.ToString())
164 Вызывает writer.WriteBoolean(GenerateEnumMaxValues)
165 Вызывает writer.WriteBoolean(ValidateModuleDependencies)
```

<a id="sym-11949"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/UHTTypes.cs, строка 235 · method

```
ToString()
```

AST · строки 235–238

```
237 Возвращает Name
```

<a id="sym-11950"></a>

## TryGetDefine

Source/Programs/Shared/EpicGames.Core/UHTTypes.cs, строка 240 · method

```
TryGetDefine(string name, out string? value)
```

AST · строки 240–261

```
242 Записывает в value значение null
243 Объявляет — int length = name.Length;
244 Перебор — foreach (string define in PublicDefines)
246   Если !define.StartsWith(name, StringComparison.Ordinal)
248     Переходит к следующей итерации — continue;
250   Если define.Length > length
252     Если define[length] != '='
254       Переходит к следующей итерации — continue;
256     Записывает в value значение define.Substring(length + 1, define.Length - length - 1)
258   Возвращает true
260 Возвращает false
```

<a id="sym-11951"></a>

## TryGetDefine

Source/Programs/Shared/EpicGames.Core/UHTTypes.cs, строка 263 · method

```
TryGetDefine(string name, out int value)
```

AST · строки 263–272

```
265 Объявляет — string? stringValue;
266 Если TryGetDefine(name, out stringValue)
268   Возвращает Int32.TryParse(stringValue, out value)
270 Записывает в value значение 0
271 Возвращает false
```

<a id="sym-11952"></a>

## Succeeded

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 101 · method

```
Succeeded(this CompilationResult Result)
```

AST · строки 101–104

```
103 Возвращает Result == CompilationResult.Succeeded || Result == CompilationResult.UpToDate
```

<a id="sym-11953"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 315 · method

```
HasAnyFlags(this EClassFlags InFlags, EClassFlags TestFlags)
```

AST · строки 315–318

```
317 Возвращает (InFlags & TestFlags) != 0
```

<a id="sym-11954"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 320 · method

```
HasAllFlags(this EClassFlags InFlags, EClassFlags TestFlags)
```

AST · строки 320–323

```
322 Возвращает (InFlags & TestFlags) == TestFlags
```

<a id="sym-11955"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 325 · method

```
HasExactFlags(this EClassFlags InFlags, EClassFlags TestFlags, EClassFlags MatchFlags)
```

AST · строки 325–328

```
327 Возвращает (InFlags & TestFlags) == MatchFlags
```

<a id="sym-11956"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 414 · method

```
HasAnyFlags(this EClassCastFlags InFlags, EClassCastFlags TestFlags)
```

AST · строки 414–417

```
416 Возвращает (InFlags & TestFlags) != 0
```

<a id="sym-11957"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 419 · method

```
HasAllFlags(this EClassCastFlags InFlags, EClassCastFlags TestFlags)
```

AST · строки 419–422

```
421 Возвращает (InFlags & TestFlags) == TestFlags
```

<a id="sym-11958"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 424 · method

```
HasExactFlags(this EClassCastFlags InFlags, EClassCastFlags TestFlags, EClassCastFlags MatchFlags)
```

AST · строки 424–427

```
426 Возвращает (InFlags & TestFlags) == MatchFlags
```

<a id="sym-11959"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 449 · method

```
HasAnyFlags(this EEnumFlags InFlags, EEnumFlags TestFlags)
```

AST · строки 449–452

```
451 Возвращает (InFlags & TestFlags) != 0
```

<a id="sym-11960"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 454 · method

```
HasAllFlags(this EEnumFlags InFlags, EEnumFlags TestFlags)
```

AST · строки 454–457

```
456 Возвращает (InFlags & TestFlags) == TestFlags
```

<a id="sym-11961"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 459 · method

```
HasExactFlags(this EEnumFlags InFlags, EEnumFlags TestFlags, EEnumFlags MatchFlags)
```

AST · строки 459–462

```
461 Возвращает (InFlags & TestFlags) == MatchFlags
```

<a id="sym-11962"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 643 · method

```
HasAnyFlags(this EFunctionFlags InFlags, EFunctionFlags TestFlags)
```

AST · строки 643–646

```
645 Возвращает (InFlags & TestFlags) != 0
```

<a id="sym-11963"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 648 · method

```
HasAllFlags(this EFunctionFlags InFlags, EFunctionFlags TestFlags)
```

AST · строки 648–651

```
650 Возвращает (InFlags & TestFlags) == TestFlags
```

<a id="sym-11964"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 653 · method

```
HasExactFlags(this EFunctionFlags InFlags, EFunctionFlags TestFlags, EFunctionFlags MatchFlags)
```

AST · строки 653–656

```
655 Возвращает (InFlags & TestFlags) == MatchFlags
```

<a id="sym-11965"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 757 · method

```
HasAnyFlags(this EInternalObjectFlags InFlags, EInternalObjectFlags TestFlags)
```

AST · строки 757–760

```
759 Возвращает (InFlags & TestFlags) != 0
```

<a id="sym-11966"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 762 · method

```
HasAllFlags(this EInternalObjectFlags InFlags, EInternalObjectFlags TestFlags)
```

AST · строки 762–765

```
764 Возвращает (InFlags & TestFlags) == TestFlags
```

<a id="sym-11967"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 767 · method

```
HasExactFlags(this EInternalObjectFlags InFlags, EInternalObjectFlags TestFlags, EInternalObjectFlags MatchFlags)
```

AST · строки 767–770

```
769 Возвращает (InFlags & TestFlags) == MatchFlags
```

<a id="sym-11968"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 935 · method

```
HasAnyFlags(this EPackageFlags InFlags, EPackageFlags TestFlags)
```

AST · строки 935–938

```
937 Возвращает (InFlags & TestFlags) != 0
```

<a id="sym-11969"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 940 · method

```
HasAllFlags(this EPackageFlags InFlags, EPackageFlags TestFlags)
```

AST · строки 940–943

```
942 Возвращает (InFlags & TestFlags) == TestFlags
```

<a id="sym-11970"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 945 · method

```
HasExactFlags(this EPackageFlags InFlags, EPackageFlags TestFlags, EPackageFlags MatchFlags)
```

AST · строки 945–948

```
947 Возвращает (InFlags & TestFlags) == MatchFlags
```

<a id="sym-11971"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 1364 · method

```
HasAnyFlags(this EPropertyFlags InFlags, EPropertyFlags TestFlags)
```

AST · строки 1364–1367

```
1366 Возвращает (InFlags & TestFlags) != 0
```

<a id="sym-11972"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 1369 · method

```
HasAllFlags(this EPropertyFlags InFlags, EPropertyFlags TestFlags)
```

AST · строки 1369–1372

```
1371 Возвращает (InFlags & TestFlags) == TestFlags
```

<a id="sym-11973"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 1374 · method

```
HasExactFlags(this EPropertyFlags InFlags, EPropertyFlags TestFlags, EPropertyFlags MatchFlags)
```

AST · строки 1374–1377

```
1376 Возвращает (InFlags & TestFlags) == MatchFlags
```

<a id="sym-11974"></a>

## ToStringList

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 1379 · method

```
ToStringList(this EPropertyFlags InFlags, bool bIncludePrefix = true)
```

AST · строки 1379–1404

```
1381 Объявляет — List<string> LocalBitNames = BitNames.Value;
1382 Объявляет — ulong IntFlags = (ulong)InFlags;
1383 Объявляет — List<string> Out = [];
1384 Цикл — for (int Bit = 0; Bit < 64; ++Bit)
1386   Объявляет — ulong Mask = (ulong)1 << Bit;
1387   Если Mask > IntFlags
1389     Выходит из ближайшего цикла или switch — break;
1391   Если (Mask & IntFlags) != 0
1393     Если bIncludePrefix
1395       Вызывает Out.Add(LocalBitNames[Bit])
1398     Иначе
1399       Вызывает Out.Add(LocalBitNames[Bit].Substring(4))
1403 Возвращает Out
```

<a id="sym-11975"></a>

## HasAnyFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 1546 · method

```
HasAnyFlags(this EStructFlags InFlags, EStructFlags TestFlags)
```

AST · строки 1546–1549

```
1548 Возвращает (InFlags & TestFlags) != 0
```

<a id="sym-11976"></a>

## HasAllFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 1551 · method

```
HasAllFlags(this EStructFlags InFlags, EStructFlags TestFlags)
```

AST · строки 1551–1554

```
1553 Возвращает (InFlags & TestFlags) == TestFlags
```

<a id="sym-11977"></a>

## HasExactFlags

Source/Programs/Shared/EpicGames.Core/UnrealEngineTypes.cs, строка 1556 · method

```
HasExactFlags(this EStructFlags InFlags, EStructFlags TestFlags, EStructFlags MatchFlags)
```

AST · строки 1556–1559

```
1558 Возвращает (InFlags & TestFlags) == MatchFlags
```

<a id="sym-11978"></a>

## IsAdministrator

Source/Programs/Shared/EpicGames.Core/UserSecurityUtils.cs, строка 17 · method

```
IsAdministrator()
```

AST · строки 17–34

```
19 Если !OperatingSystem.IsWindows()
21   Возвращает false
24 Защищённый блок — try
26   Объявляет — using WindowsIdentity identity = WindowsIdentity.GetCurrent();
27   Объявляет — WindowsPrincipal principal = new(identity);
28   Возвращает principal.IsInRole(WindowsBuiltInRole.Administrator)
30   Обработчик исключения — catch
32     Возвращает false
```

<a id="sym-11979"></a>

## Utf8String

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 50 · method

```
Utf8String(string text)
```

Границы Ctags · строки 50–53

```
52 Записывает в Memory значение Encoding.UTF8.GetBytes(text)
```

<a id="sym-11980"></a>

## Utf8String

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 59 · method

```
Utf8String(ReadOnlySpan<char> text)
```

Границы Ctags · строки 59–65

```
61 Объявляет — int length = Encoding.UTF8.GetByteCount(text);
62 Объявляет — byte[] buffer = new byte[length];
63 Вызывает Encoding.UTF8.GetBytes(text, buffer)
64 Записывает в Memory значение buffer
```

<a id="sym-11981"></a>

## Utf8String

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 71 · method

```
Utf8String(ReadOnlyMemory<byte> memory)
```

Границы Ctags · строки 71–74

```
73 Записывает в Memory значение memory
```

<a id="sym-11982"></a>

## Utf8String

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 82 · method

```
Utf8String(byte[] buffer, int offset, int length)
```

Границы Ctags · строки 82–85

```
84 Записывает в Memory значение new ReadOnlyMemory<byte>(buffer, offset, length)
```

<a id="sym-11983"></a>

## Clone

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 91 · method

```
Clone()
```

AST · строки 91–101

```
93 Если Memory.Length == 0
95   Возвращает default
98 Объявляет — byte[] newBuffer = new byte[Memory.Length];
99 Вызывает Memory.CopyTo(newBuffer)
100 Возвращает new Utf8String(newBuffer)
```

<a id="sym-11984"></a>

## operator ==

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 109 · method

```
operator ==(Utf8String a, Utf8String b)
```

Границы Ctags · строки 109–112

```
111 Возвращает a.Equals(b)
```

<a id="sym-11985"></a>

## operator !=

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 120 · method

```
operator !=(Utf8String a, Utf8String b)
```

Границы Ctags · строки 120–123

```
122 Возвращает !a.Equals(b)
```

<a id="sym-11986"></a>

## operator <

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 132 · method

```
operator <(Utf8String left, Utf8String right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-11987"></a>

## operator >=

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 141 · method

```
operator >=(Utf8String left, Utf8String right)
```

Комментарий исходника

```
<inheritdoc/>
```

<a id="sym-11988"></a>

## Contains

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 147 · method

```
Contains(Utf8String str, Utf8StringComparer comparer)
```

AST · строки 147–147

```
147 Результат выражения — IndexOf(str, comparer) != -1
```

<a id="sym-11989"></a>

## IndexOf

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 150 · method

```
IndexOf(byte character)
```

AST · строки 150–153

```
152 Возвращает Span.IndexOf(character)
```

<a id="sym-11990"></a>

## IndexOf

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 156 · method

```
IndexOf(char character)
```

AST · строки 156–166

```
158 Если character < 0x80
160   Возвращает Span.IndexOf((byte)character)
163 Иначе
164   Возвращает Span.IndexOf(Encoding.UTF8.GetBytes([character]))
```

<a id="sym-11991"></a>

## IndexOf

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 169 · method

```
IndexOf(char character, int index)
```

AST · строки 169–169

```
169 Результат выражения — IndexOf(character, index, Length - index)
```

<a id="sym-11992"></a>

## IndexOf

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 172 · method

```
IndexOf(char character, int index, int count)
```

AST · строки 172–184

```
174 Объявляет — int result;
175 Если character < 0x80
177   Записывает в result значение Span.Slice(index, count).IndexOf((byte)character)
180 Иначе
181   Записывает в result значение Span.Slice(index, count).IndexOf(Encoding.UTF8.GetBytes([character]))
183 Возвращает (result == -1) ? -1 : result + index
```

<a id="sym-11993"></a>

## IndexOf

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 187 · method

```
IndexOf(Utf8String str)
```

AST · строки 187–190

```
189 Возвращает Span.IndexOf(str.Span)
```

<a id="sym-11994"></a>

## IndexOf

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 193 · method

```
IndexOf(Utf8String str, Utf8StringComparer comparer)
```

AST · строки 193–203

```
195 Цикл — for (int idx = 0; idx < Length - str.Length; idx++)
197   Если comparer.Equals(str.Slice(idx, str.Length), str)
199     Возвращает idx
202 Возвращает -1
```

<a id="sym-11995"></a>

## LastIndexOf

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 206 · method

```
LastIndexOf(byte character)
```

AST · строки 206–209

```
208 Возвращает Span.LastIndexOf(character)
```

<a id="sym-11996"></a>

## LastIndexOf

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 212 · method

```
LastIndexOf(char character)
```

AST · строки 212–222

```
214 Если character < 0x80
216   Возвращает Span.LastIndexOf((byte)character)
219 Иначе
220   Возвращает Span.LastIndexOf(Encoding.UTF8.GetBytes([character]))
```

<a id="sym-11997"></a>

## StartsWith

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 229 · method

```
StartsWith(Utf8String other)
```

AST · строки 229–232

```
231 Возвращает Span.StartsWith(other.Span)
```

<a id="sym-11998"></a>

## StartsWith

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 240 · method

```
StartsWith(Utf8String other, Utf8StringComparer comparer)
```

AST · строки 240–243

```
242 Возвращает Length >= other.Length && comparer.Equals(Slice(0, other.Length), other)
```

<a id="sym-11999"></a>

## EndsWith

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 250 · method

```
EndsWith(Utf8String other)
```

AST · строки 250–253

```
252 Возвращает Span.EndsWith(other.Span)
```

<a id="sym-12000"></a>

## EndsWith

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 261 · method

```
EndsWith(Utf8String other, Utf8StringComparer comparer)
```

AST · строки 261–264

```
263 Возвращает Length >= other.Length && comparer.Equals(Slice(Length - other.Length), other)
```

