# Записи 12001–13000

[По модулям](README.md) · [Предыдущий том](symbols-0012.md) · [Следующий том](symbols-0014.md)

<a id="sym-12001"></a>

## Slice

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 267 · method

```
Slice(int start)
```

AST · строки 267–267

```
267 Результат выражения — Substring(start)
```

<a id="sym-12002"></a>

## Slice

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 270 · method

```
Slice(int start, int count)
```

AST · строки 270–270

```
270 Результат выражения — Substring(start, count)
```

<a id="sym-12003"></a>

## Substring

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 273 · method

```
Substring(int start)
```

AST · строки 273–276

```
275 Возвращает new Utf8String(Memory.Slice(start))
```

<a id="sym-12004"></a>

## Substring

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 279 · method

```
Substring(int start, int count)
```

AST · строки 279–282

```
281 Возвращает new Utf8String(Memory.Slice(start, count))
```

<a id="sym-12005"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 299 · method

```
GetHashCode()
```

AST · строки 299–299

```
299 Результат выражения — Utf8StringComparer.Ordinal.GetHashCode(Span)
```

<a id="sym-12006"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 305 · method

```
ToString()
```

AST · строки 305–308

```
307 Возвращает Encoding.UTF8.GetString(Span)
```

<a id="sym-12007"></a>

## ParseUnsignedInt

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 315 · method

```
ParseUnsignedInt(Utf8String text)
```

AST · строки 315–334

```
317 Объявляет — ReadOnlySpan<byte> bytes = text.Span;
318 Если bytes.Length == 0
320   Выбрасывает исключение — throw new Exception("Cannot parse empty string as an integer");
323 Объявляет — uint value = 0;
324 Цикл — for (int idx = 0; idx < bytes.Length; idx++)
326   Объявляет — uint digit = (uint)(bytes[idx] - '0');
327   Если digit > 9
329     Выбрасывает исключение — throw new Exception($"Cannot parse '{text}' as an integer");
331   Записывает в value значение (value * 10) + digit
333 Возвращает value
```

<a id="sym-12008"></a>

## operator +

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 342 · method

```
operator +(Utf8String a, Utf8String b)
```

Границы Ctags · строки 342–357

```
344 Если a.Length == 0
346   Возвращает b
348 Если b.Length == 0
350   Возвращает a
353 Объявляет — byte[] buffer = new byte[a.Length + b.Length];
354 Вызывает a.Span.CopyTo(buffer)
355 Вызывает b.Span.CopyTo(buffer.AsSpan(a.Length))
356 Возвращает new Utf8String(buffer)
```

<a id="sym-12009"></a>

## Equals

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 377 · method

```
Equals(ReadOnlySpan<byte> strA, ReadOnlySpan<byte> strB)
```

AST · строки 377–380

```
379 Возвращает strA.SequenceEqual(strB)
```

<a id="sym-12010"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 383 · method

```
GetHashCode(ReadOnlySpan<byte> str)
```

AST · строки 383–391

```
385 Объявляет — int hash = 5381;
386 Цикл — for (int idx = 0; idx < str.Length; idx++)
388   Обновляет hash операцией += с (hash << 5) + str[idx]
390 Возвращает hash
```

<a id="sym-12011"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 394 · method

```
Compare(ReadOnlySpan<byte> strA, ReadOnlySpan<byte> strB)
```

AST · строки 394–397

```
396 Возвращает strA.SequenceCompareTo(strB)
```

<a id="sym-12012"></a>

## Equals

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 406 · method

```
Equals(ReadOnlySpan<byte> strA, ReadOnlySpan<byte> strB)
```

AST · строки 406–422

```
408 Если strA.Length != strB.Length
410   Возвращает false
413 Цикл — for (int idx = 0; idx < strA.Length; idx++)
415   Если strA[idx] != strB[idx] && ToUpper(strA[idx]) != ToUpper(strB[idx])
417     Возвращает false
421 Возвращает true
```

<a id="sym-12013"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 425 · method

```
GetHashCode(ReadOnlySpan<byte> str)
```

AST · строки 425–433

```
427 Объявляет — HashCode hashCode = new();
428 Цикл — for (int idx = 0; idx < str.Length; idx++)
430   Вызывает hashCode.Add(ToUpper(str[idx]))
432 Возвращает hashCode.ToHashCode()
```

<a id="sym-12014"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 436 · method

```
Compare(ReadOnlySpan<byte> spanA, ReadOnlySpan<byte> spanB)
```

AST · строки 436–452

```
438 Объявляет — int length = Math.Min(spanA.Length, spanB.Length);
439 Цикл — for (int idx = 0; idx < length; idx++)
441   Если spanA[idx] != spanB[idx]
443     Объявляет — int upperA = ToUpper(spanA[idx]);
444     Объявляет — int upperB = ToUpper(spanB[idx]);
445     Если upperA != upperB
447       Возвращает upperA - upperB
451 Возвращает spanA.Length - spanB.Length
```

<a id="sym-12015"></a>

## ToUpper

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 459 · method

```
ToUpper(byte character)
```

AST · строки 459–462

```
461 Возвращает (character >= 'a' && character <= 'z') ? (byte)(character - 'a' + 'A') : character
```

<a id="sym-12016"></a>

## Equals

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 476 · method

```
Equals(Utf8String strA, Utf8String strB)
```

AST · строки 476–476

```
476 Результат выражения — Equals(strA.Span, strB.Span)
```

<a id="sym-12017"></a>

## Equals

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 479 · method

```
Equals(ReadOnlySpan<byte> strA, ReadOnlySpan<byte> strB)
```

Явное объявление · строки 479–479

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12018"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 485 · method

```
GetHashCode(ReadOnlySpan<byte> str)
```

Явное объявление · строки 485–485

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12019"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 488 · method

```
Compare(Utf8String strA, Utf8String strB)
```

AST · строки 488–488

```
488 Результат выражения — Compare(strA.Span, strB.Span)
```

<a id="sym-12020"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 491 · method

```
Compare(ReadOnlySpan<byte> strA, ReadOnlySpan<byte> strB)
```

Явное объявление · строки 491–491

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12021"></a>

## ReadUtf8String

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 503 · method

```
ReadUtf8String(this IMemoryReader reader)
```

AST · строки 503–506

```
505 Возвращает ReadUtf8StringWithoutCopy(reader).Clone()
```

<a id="sym-12022"></a>

## ReadUtf8StringWithoutCopy

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 512 · method

```
ReadUtf8StringWithoutCopy(this IMemoryReader reader)
```

AST · строки 512–515

```
514 Возвращает new Utf8String(reader.ReadVariableLengthBytes())
```

<a id="sym-12023"></a>

## WriteUtf8String

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 522 · method

```
WriteUtf8String(this IMemoryWriter writer, Utf8String str)
```

AST · строки 522–525

```
524 Вызывает writer.WriteVariableLengthBytes(str.Span)
```

<a id="sym-12024"></a>

## ReadNullTerminatedUtf8String

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 531 · method

```
ReadNullTerminatedUtf8String(this IMemoryReader reader)
```

AST · строки 531–548

```
533 Объявляет — int minSize = 1;
534 Цикл — for (; ; )
536   Объявляет — ReadOnlyMemory<byte> memory = reader.GetMemory(minSize);
538   Объявляет — int length = memory.Span.IndexOf((byte)0);
539   Если length != -1
541     Объявляет — Utf8String str = new(memory.Slice(0, length));
542     Вызывает reader.Advance(length + 1)
543     Возвращает str
546   Записывает в minSize значение memory.Length + 1
```

<a id="sym-12025"></a>

## WriteNullTerminatedUtf8String

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 555 · method

```
WriteNullTerminatedUtf8String(this IMemoryWriter writer, Utf8String str)
```

AST · строки 555–561

```
557 Объявляет — Span<byte> span = writer.GetSpan(str.Length + 1);
558 Вызывает str.Span.CopyTo(span)
559 Записывает в span[str.Length] значение 0
560 Вызывает writer.Advance(str.Length + 1)
```

<a id="sym-12026"></a>

## GetNullTerminatedSize

Source/Programs/Shared/EpicGames.Core/Utf8String.cs, строка 568 · method

```
GetNullTerminatedSize(this Utf8String str)
```

AST · строки 568–571

```
570 Возвращает str.Length + 1
```

<a id="sym-12027"></a>

## Utf8StringBuilder

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 51 · method

```
Utf8StringBuilder()
```

Границы Ctags · строки 51–54

```
53 Пустое тело функции.
```

<a id="sym-12028"></a>

## Utf8StringBuilder

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 59 · method

```
Utf8StringBuilder(int initialSize)
```

Границы Ctags · строки 59–62

```
61 Пустое тело функции.
```

<a id="sym-12029"></a>

## Utf8StringBuilder

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 67 · method

```
Utf8StringBuilder(ArrayMemoryWriter writer)
```

Границы Ctags · строки 67–70

```
69 Записывает в _writer значение writer
```

<a id="sym-12030"></a>

## Append

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 76 · method

```
Append(byte ch)
```

AST · строки 76–79

```
78 Вызывает _writer.WriteUInt8(ch)
```

<a id="sym-12031"></a>

## Append

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 85 · method

```
Append(char ch)
```

AST · строки 85–95

```
87 Если ch < 127
89   Вызывает Append((byte)ch)
92 Иначе
93   Вызывает Append([ch])
```

<a id="sym-12032"></a>

## Append

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 101 · method

```
Append(Utf8String text)
```

AST · строки 101–104

```
103 Вызывает _writer.WriteFixedLengthBytes(text.Span)
```

<a id="sym-12033"></a>

## Append

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 110 · method

```
Append(int value)
```

AST · строки 110–110

```
110 Результат выражения — Append((long)value)
```

<a id="sym-12034"></a>

## Append

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 116 · method

```
Append(uint value)
```

AST · строки 116–116

```
116 Результат выражения — Append((ulong)value)
```

<a id="sym-12035"></a>

## Append

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 122 · method

```
Append(long value)
```

AST · строки 122–133

```
124 Если value < 0
126   Вызывает _writer.WriteUInt8((byte)'-')
127   Вызывает Append((ulong)-value)
130 Иначе
131   Вызывает Append((ulong)value)
```

<a id="sym-12036"></a>

## Append

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 139 · method

```
Append(ulong value)
```

AST · строки 139–157

```
141 Объявляет — Span<byte> span = _writer.GetSpan(32);
143 Объявляет — int length = 0;
144 Цикл — for (ulong remaining = value; ; remaining /= 10)
146   Объявляет — ulong digit = remaining % 10U;
147   Записывает в span[length++] значение (byte)('0' + digit)
149   Если remaining == digit
151     Выходит из ближайшего цикла или switch — break;
155 Вызывает span.Slice(0, length).Reverse()
156 Вызывает _writer.Advance(length)
```

<a id="sym-12037"></a>

## Append

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 163 · method

```
Append(ReadOnlySpan<char> text)
```

AST · строки 163–167

```
165 Объявляет — Span<byte> span = _writer.GetSpanAndAdvance(Encoding.UTF8.GetByteCount(text));
166 Вызывает Encoding.UTF8.GetBytes(text, span)
```

<a id="sym-12038"></a>

## ToUtf8String

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 173 · method

```
ToUtf8String()
```

AST · строки 173–176

```
175 Возвращает new Utf8String(_writer.WrittenMemory)
```

<a id="sym-12039"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/Utf8StringBuilder.cs, строка 179 · method

```
ToString()
```

AST · строки 179–179

```
179 Результат выражения — ToUtf8String().ToString()
```

<a id="sym-12040"></a>

## Read

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 28 · method

```
Read(ReadOnlySpan<byte> buffer, out int bytesRead)
```

AST · строки 28–28

```
28 Результат выражения — ReadUnsigned(buffer, out bytesRead)
```

<a id="sym-12041"></a>

## ReadSigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 43 · method

```
ReadSigned(ReadOnlySpan<byte> buffer, out int bytesRead)
```

AST · строки 43–47

```
45 Объявляет — ulong unsignedValue = ReadUnsigned(buffer, out bytesRead);
46 Возвращает DecodeSigned(unsignedValue)
```

<a id="sym-12042"></a>

## ReadUnsigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 62 · method

```
ReadUnsigned(ReadOnlySpan<byte> buffer, out int bytesRead)
```

AST · строки 62–66

```
64 Записывает в bytesRead значение (int)Measure(buffer)
65 Возвращает ReadUnsignedKnownSize(buffer, bytesRead)
```

<a id="sym-12043"></a>

## ReadUnsignedKnownSize

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 74 · method

```
ReadUnsignedKnownSize(ReadOnlySpan<byte> buffer, int numBytes)
```

AST · строки 74–83

```
76 Объявляет — ulong value = (ulong)(buffer[0] & (0xff >> numBytes));
77 Цикл — for (int i = 1; i < numBytes; i++)
79   Обновляет value операцией <<= с 8
80   Обновляет value операцией |= с buffer[i]
82 Возвращает value
```

<a id="sym-12044"></a>

## Measure

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 90 · method

```
Measure(ReadOnlySpan<byte> buffer)
```

AST · строки 90–95

```
92 Объявляет — byte b = buffer[0];
93 Записывает в b значение (byte)~b
94 Возвращает BitOperations.LeadingZeroCount(b) - 23
```

<a id="sym-12045"></a>

## Measure

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 102 · method

```
Measure(byte b)
```

AST · строки 102–106

```
104 Записывает в b значение (byte)~b
105 Возвращает BitOperations.LeadingZeroCount(b) - 23
```

<a id="sym-12046"></a>

## Measure

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 114 · method

```
Measure(uint value)
```

AST · строки 114–114

```
114 Результат выражения — MeasureUnsigned(value)
```

<a id="sym-12047"></a>

## Measure

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 122 · method

```
Measure(ulong value)
```

AST · строки 122–122

```
122 Результат выражения — MeasureUnsigned(value)
```

<a id="sym-12048"></a>

## MeasureSigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 129 · method

```
MeasureSigned(long value)
```

AST · строки 129–132

```
131 Возвращает MeasureUnsigned(EncodeSigned(value))
```

<a id="sym-12049"></a>

## MeasureUnsigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 139 · method

```
MeasureUnsigned(int value)
```

AST · строки 139–142

```
141 Возвращает MeasureUnsigned((ulong)(long)value)
```

<a id="sym-12050"></a>

## MeasureUnsigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 149 · method

```
MeasureUnsigned(uint value)
```

AST · строки 149–152

```
151 Возвращает BitOperations.Log2(value) / 7 + 1
```

<a id="sym-12051"></a>

## MeasureUnsigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 159 · method

```
MeasureUnsigned(ulong value)
```

AST · строки 159–162

```
161 Возвращает Math.Min(BitOperations.Log2(value) / 7 + 1, 9)
```

<a id="sym-12052"></a>

## Write

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 171 · method

```
Write(Span<byte> buffer, long value)
```

AST · строки 171–171

```
171 Результат выражения — WriteUnsigned(buffer, (ulong)value)
```

<a id="sym-12053"></a>

## Write

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 180 · method

```
Write(Span<byte> buffer, ulong value)
```

AST · строки 180–180

```
180 Результат выражения — WriteUnsigned(buffer, value)
```

<a id="sym-12054"></a>

## WriteSigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 188 · method

```
WriteSigned(Span<byte> buffer, long value)
```

AST · строки 188–192

```
190 Объявляет — ulong unsignedValue = EncodeSigned(value);
191 Возвращает WriteUnsigned(buffer, unsignedValue)
```

<a id="sym-12055"></a>

## WriteUnsigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 200 · method

```
WriteUnsigned(Span<byte> buffer, int value)
```

AST · строки 200–200

```
200 Результат выражения — WriteUnsigned(buffer, (ulong)value)
```

<a id="sym-12056"></a>

## WriteUnsigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 208 · method

```
WriteUnsigned(Span<byte> buffer, long value)
```

AST · строки 208–208

```
208 Результат выражения — WriteUnsigned(buffer, (ulong)value)
```

<a id="sym-12057"></a>

## WriteUnsigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 216 · method

```
WriteUnsigned(Span<byte> buffer, ulong value)
```

AST · строки 216–227

```
218 Объявляет — int byteCount = MeasureUnsigned(value);
220 Цикл — for (int idx = 1; idx < byteCount; idx++)
222   Записывает в buffer[byteCount - idx] значение (byte)value
223   Обновляет value операцией >>= с 8
225 Записывает в buffer[0] значение (byte)((0xff << (9 - (int)byteCount)) | (byte)value)
226 Возвращает byteCount
```

<a id="sym-12058"></a>

## DecodeSigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 234 · method

```
DecodeSigned(ulong value)
```

AST · строки 234–237

```
236 Возвращает -(long)(value & 1) ^ (long)(value >> 1)
```

<a id="sym-12059"></a>

## EncodeSigned

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 244 · method

```
EncodeSigned(long value)
```

AST · строки 244–247

```
246 Возвращает (ulong)((value >> 63) ^ (value << 1))
```

<a id="sym-12060"></a>

## ReadSignedVarInt

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 260 · method

```
ReadSignedVarInt(this IMemoryReader reader)
```

AST · строки 260–264

```
262 Объявляет — ulong value = ReadUnsignedVarInt(reader);
263 Возвращает VarInt.DecodeSigned(value)
```

<a id="sym-12061"></a>

## ReadUnsignedVarInt

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 271 · method

```
ReadUnsignedVarInt(this IMemoryReader reader)
```

AST · строки 271–277

```
273 Объявляет — int length = VarInt.Measure(reader.GetSpan(1));
274 Объявляет — ReadOnlySpan<byte> span = reader.GetSpan(length);
275 Вызывает reader.Advance(length)
276 Возвращает VarInt.ReadUnsignedKnownSize(span, length)
```

<a id="sym-12062"></a>

## WriteSignedVarInt

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 284 · method

```
WriteSignedVarInt(this IMemoryWriter writer, int value)
```

AST · строки 284–287

```
286 Вызывает WriteUnsignedVarInt(writer, VarInt.EncodeSigned(value))
```

<a id="sym-12063"></a>

## WriteSignedVarInt

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 294 · method

```
WriteSignedVarInt(this IMemoryWriter writer, long value)
```

AST · строки 294–297

```
296 Вызывает WriteUnsignedVarInt(writer, VarInt.EncodeSigned(value))
```

<a id="sym-12064"></a>

## WriteUnsignedVarInt

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 304 · method

```
WriteUnsignedVarInt(this IMemoryWriter writer, int value)
```

AST · строки 304–304

```
304 Результат выражения — WriteUnsignedVarInt(writer, (ulong)value)
```

<a id="sym-12065"></a>

## WriteUnsignedVarInt

Source/Programs/Shared/EpicGames.Core/VarInt.cs, строка 311 · method

```
WriteUnsignedVarInt(this IMemoryWriter writer, ulong value)
```

AST · строки 311–316

```
313 Объявляет — int length = VarInt.MeasureUnsigned(value);
314 Вызывает VarInt.WriteUnsigned(writer.GetSpan(length), value)
315 Вызывает writer.Advance(length)
```

<a id="sym-12066"></a>

## VersionNumber

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 35 · method

```
VersionNumber(params int[] components)
```

Границы Ctags · строки 35–42

```
37 Если components.Length == 0
39   Выбрасывает исключение — throw new InvalidOperationException("Version number must have at least one component");
41 Записывает в _components значение components
```

<a id="sym-12067"></a>

## GetComponent

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 49 · method

```
GetComponent(int idx)
```

AST · строки 49–52

```
51 Возвращает _components[idx]
```

<a id="sym-12068"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 69 · method

```
GetHashCode()
```

AST · строки 69–77

```
71 Объявляет — int result = 5831;
72 Цикл — for (int idx = 0; idx < _components.Length; idx++)
74   Записывает в result значение (result * 33) + _components[idx]
76 Возвращает result
```

<a id="sym-12069"></a>

## operator <

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 107 · method

```
operator <(VersionNumber lhs, VersionNumber rhs)
```

Границы Ctags · строки 107–110

```
109 Возвращает Compare(lhs, rhs) < 0
```

<a id="sym-12070"></a>

## operator <=

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 118 · method

```
operator <=(VersionNumber lhs, VersionNumber rhs)
```

Границы Ctags · строки 118–121

```
120 Возвращает Compare(lhs, rhs) <= 0
```

<a id="sym-12071"></a>

## operator >

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 129 · method

```
operator >(VersionNumber lhs, VersionNumber rhs)
```

Границы Ctags · строки 129–132

```
131 Возвращает Compare(lhs, rhs) > 0
```

<a id="sym-12072"></a>

## operator >=

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 140 · method

```
operator >=(VersionNumber lhs, VersionNumber rhs)
```

Границы Ctags · строки 140–143

```
142 Возвращает Compare(lhs, rhs) >= 0
```

<a id="sym-12073"></a>

## Compare

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 161 · method

```
Compare(VersionNumber lhs, VersionNumber rhs)
```

AST · строки 161–188

```
163 Цикл — for (int idx = 0; ; idx++)
165   Если idx == lhs._components.Length
167     Если idx == rhs._components.Length
169       Возвращает 0
172     Иначе
173       Возвращает -1
177   Иначе
178     Если idx == rhs._components.Length
180       Возвращает +1
182     Иначе
182       Если lhs._components[idx] != rhs._components[idx]
184         Возвращает lhs._components[idx] - rhs._components[idx]
```

<a id="sym-12074"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 195 · method

```
Parse(string text)
```

AST · строки 195–203

```
197 Объявляет — List<int> components = [];
198 Перебор — foreach (string textElement in text.Split(s_delimiters))
200   Вызывает components.Add(Int32.Parse(textElement))
202 Возвращает new VersionNumber([.. components])
```

<a id="sym-12075"></a>

## TryParse

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 211 · method

```
TryParse(string text, [NotNullWhen(true)] out VersionNumber? outNumber)
```

AST · строки 211–227

```
213 Объявляет — List<int> components = [];
214 Перебор — foreach (string textElement in text.Split(s_delimiters))
216   Объявляет — int component;
217   Если !Int32.TryParse(textElement, out component)
219     Записывает в outNumber значение null
220     Возвращает false
222   Вызывает components.Add(component)
225 Записывает в outNumber значение new VersionNumber([.. components])
226 Возвращает true
```

<a id="sym-12076"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 233 · method

```
ToString()
```

AST · строки 233–246

```
235 Объявляет — StringBuilder result = new();
236 Если _components.Length > 0
238   Вызывает result.Append(_components[0])
239   Цикл — for (int idx = 1; idx < _components.Length; idx++)
241     Вызывает result.Append('.')
242     Вызывает result.Append(_components[idx])
245 Возвращает result.ToString()
```

<a id="sym-12077"></a>

## Read

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 251 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 251–255

```
253 Объявляет — string? versionNumber = reader.GetString();
254 Возвращает versionNumber is null ? null : VersionNumber.Parse(versionNumber)
```

<a id="sym-12078"></a>

## ReadAsPropertyName

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 257 · method

```
ReadAsPropertyName(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 257–264

```
259 Если reader.TokenType != JsonTokenType.PropertyName
261   Выбрасывает исключение — throw new JsonException("VersionNumber keys must be represented as JSON strings");
263 Возвращает VersionNumber.Parse(reader.GetString()!)
```

<a id="sym-12079"></a>

## Write

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 266 · method

```
Write(Utf8JsonWriter writer, VersionNumber value, JsonSerializerOptions options)
```

AST · строки 266–269

```
268 Вызывает writer.WriteStringValue(value.ToString())
```

<a id="sym-12080"></a>

## WriteAsPropertyName

Source/Programs/Shared/EpicGames.Core/VersionNumber.cs, строка 271 · method

```
WriteAsPropertyName(Utf8JsonWriter writer, [DisallowNull] VersionNumber value, JsonSerializerOptions options)
```

AST · строки 271–274

```
273 Вызывает writer.WritePropertyName(value.ToString())
```

<a id="sym-12081"></a>

## VersionNumberRange

Source/Programs/Shared/EpicGames.Core/VersionNumberRange.cs, строка 27 · method

```
VersionNumberRange(VersionNumber min, VersionNumber max)
```

Границы Ctags · строки 27–31

```
29 Записывает в Min значение min
30 Записывает в Max значение max
```

<a id="sym-12082"></a>

## Contains

Source/Programs/Shared/EpicGames.Core/VersionNumberRange.cs, строка 38 · method

```
Contains(VersionNumber version)
```

AST · строки 38–41

```
40 Возвращает version >= Min && version <= Max
```

<a id="sym-12083"></a>

## Parse

Source/Programs/Shared/EpicGames.Core/VersionNumberRange.cs, строка 49 · method

```
Parse(string minText, string maxText)
```

AST · строки 49–52

```
51 Возвращает new VersionNumberRange(VersionNumber.Parse(minText), VersionNumber.Parse(maxText))
```

<a id="sym-12084"></a>

## ToString

Source/Programs/Shared/EpicGames.Core/VersionNumberRange.cs, строка 55 · method

```
ToString()
```

AST · строки 55–58

```
57 Возвращает String.Format("{0}-{1}", Min, Max)
```

<a id="sym-12085"></a>

## Win32ExceptionWithCode

Source/Programs/Shared/EpicGames.Core/Win32ExceptionWithCode.cs, строка 17 · method

```
Win32ExceptionWithCode(int code)
```

Границы Ctags · строки 17–20

```
19 Пустое тело функции.
```

<a id="sym-12086"></a>

## Win32ExceptionWithCode

Source/Programs/Shared/EpicGames.Core/Win32ExceptionWithCode.cs, строка 26 · method

```
Win32ExceptionWithCode(string message)
```

Границы Ctags · строки 26–29

```
28 Пустое тело функции.
```

<a id="sym-12087"></a>

## Win32ExceptionWithCode

Source/Programs/Shared/EpicGames.Core/Win32ExceptionWithCode.cs, строка 36 · method

```
Win32ExceptionWithCode(int code, string message)
```

Границы Ctags · строки 36–39

```
38 Пустое тело функции.
```

<a id="sym-12088"></a>

## Add

Source/Programs/Shared/EpicGames.Core/XmlDocReader.cs, строка 23 · method

```
Add(Assembly assembly, XmlDocument? xmlDoc)
```

AST · строки 23–26

```
25 Записывает в _cachedDocumentation[assembly] значение xmlDoc
```

<a id="sym-12089"></a>

## GetDescription

Source/Programs/Shared/EpicGames.Core/XmlDocReader.cs, строка 31 · method

```
GetDescription(Type type)
```

AST · строки 31–34

```
33 Возвращает GetSummaryFromXmlDoc(type, "T", null)
```

<a id="sym-12090"></a>

## GetDescription

Source/Programs/Shared/EpicGames.Core/XmlDocReader.cs, строка 39 · method

```
GetDescription(PropertyInfo propertyInfo)
```

AST · строки 39–42

```
41 Возвращает GetSummaryFromXmlDoc(propertyInfo.DeclaringType!, "P", propertyInfo.Name)
```

<a id="sym-12091"></a>

## GetDescription

Source/Programs/Shared/EpicGames.Core/XmlDocReader.cs, строка 47 · method

```
GetDescription(Type type, string field)
```

AST · строки 47–50

```
49 Возвращает GetSummaryFromXmlDoc(type, "F", field)
```

<a id="sym-12092"></a>

## GetSummaryFromXmlDoc

Source/Programs/Shared/EpicGames.Core/XmlDocReader.cs, строка 59 · method

```
GetSummaryFromXmlDoc(Type type, string qualifier, string? member)
```

AST · строки 59–101

```
61 Объявляет — XmlDocument? xmlDoc;
62 Если !TryReadXmlDoc(type.Assembly, out xmlDoc)
64   Возвращает null
67 Объявляет — string? fullName = type.FullName;
68 Если member != null
70   Записывает в fullName значение $"{fullName}.{member}"
73 Объявляет — XmlNode? node = xmlDoc.SelectSingleNode($"//member[@name='{qualifier}:{fullName}']");
74 Если node == null
76   Возвращает null
79 Объявляет — XmlNode? summaryNode = node.SelectSingleNode("summary");
80 Если summaryNode == null
82   Если node.SelectSingleNode("inheritdoc") != null
84     Перебор — foreach (Type baseType in FindBaseTypes(type))
86       Объявляет — string? summary = GetSummaryFromXmlDoc(baseType, qualifier, member);
87       Если summary != null
89         Возвращает summary
93   Возвращает null
96 Объявляет — string text = summaryNode.InnerText.Trim().Replace("\r\n", "\n", StringComparison.Ordinal);
97 Записывает в text значение Regex.Replace(text, @"[\t ]*\n[\t ]*", "\n")
98 Записывает в text значение Regex.Replace(text, @"(?<!\n)\n(?!\n)", " ")
99 Записывает в text значение Regex.Replace(text, @"\n+", "\n")
100 Возвращает text
```

<a id="sym-12093"></a>

## FindBaseTypes

Source/Programs/Shared/EpicGames.Core/XmlDocReader.cs, строка 103 · method

```
FindBaseTypes(Type type)
```

AST · строки 103–114

```
105 Если type.BaseType != null
107   Передаёт управление итератору — yield return type.BaseType;
110 Перебор — foreach (Type interfaceType in type.GetInterfaces())
112   Передаёт управление итератору — yield return interfaceType;
```

<a id="sym-12094"></a>

## TryReadXmlDoc

Source/Programs/Shared/EpicGames.Core/XmlDocReader.cs, строка 116 · method

```
TryReadXmlDoc(Assembly assembly, [NotNullWhen(true)] out XmlDocument? xmlDoc)
```

AST · строки 116–140

```
118 Объявляет — XmlDocument? documentation;
119 Если !_cachedDocumentation.TryGetValue(assembly, out documentation)
121   Объявляет — FileReference inputDocumentationFile = new FileReference(assembly.Location).ChangeExtension(".xml");
122   Если FileReference.Exists(inputDocumentationFile)
124     Записывает в documentation значение new XmlDocument()
125     Вызывает documentation.Load(inputDocumentationFile.FullName)
127   Вызывает _cachedDocumentation.TryAdd(assembly, documentation)
130 Если documentation != null
132   Записывает в xmlDoc значение documentation
133   Возвращает true
136 Иначе
137   Записывает в xmlDoc значение null
138   Возвращает false
```

<a id="sym-12095"></a>

## CreateEntryFromFile_CrossPlatform

Source/Programs/Shared/EpicGames.Core/ZipArchiveExtensions.cs, строка 24 · method

```
CreateEntryFromFile_CrossPlatform(this ZipArchive destination, string sourceFileName, string entryName, CompressionLevel compressionLevel)
```

AST · строки 24–44

```
26 Объявляет — ZipArchiveEntry entry = ZipFileExtensions.CreateEntryFromFile(destination, sourceFileName, entryName, compressionLevel);
27 Объявляет — int result = -1;
29 Если RuntimeInformation.IsOSPlatform(OSPlatform.Linux)
31   Записывает в result значение FileUtils.GetFileMode_Linux(sourceFileName)
33 Иначе
33   Если RuntimeInformation.IsOSPlatform(OSPlatform.OSX)
35     Записывает в result значение FileUtils.GetFileMode_Mac(sourceFileName)
38 Если result >= 0
40   Записывает в entry.ExternalAttributes значение (int)result << 16
43 Возвращает entry
```

<a id="sym-12096"></a>

## ExtractToFile_CrossPlatform

Source/Programs/Shared/EpicGames.Core/ZipArchiveExtensions.cs, строка 52 · method

```
ExtractToFile_CrossPlatform(this ZipArchiveEntry entry, string targetFileName, bool overwrite)
```

AST · строки 52–80

```
56 Область использования — using (FileStream outputStream = new(targetFileName, overwrite ? FileMode.Create : FileMode.CreateNew, FileAccess.Write))
58   Область использования — using (Stream inputStream = entry.Open())
60     Вызывает inputStream.CopyTo(outputStream)
64 Если RuntimeInformation.IsOSPlatform(OSPlatform.Linux)
66   Объявляет — int mode = entry.ExternalAttributes >> 16;
67   Если mode != 0
69     Вызывает FileUtils.SetFileMode_Linux(targetFileName, (ushort)mode)
72 Иначе
72   Если RuntimeInformation.IsOSPlatform(OSPlatform.OSX)
74     Объявляет — int mode = entry.ExternalAttributes >> 16;
75     Если mode != 0
77       Вызывает FileUtils.SetFileMode_Mac(targetFileName, (ushort)mode)
```

<a id="sym-12097"></a>

## AesTransportTests

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 30 · method

```
AesTransportTests()
```

Границы Ctags · строки 30–35

```
32 Записывает в _key значение AesTransport.CreateKey()
33 Записывает в _memoryTransport значение new MemoryComputeTransport()
34 Записывает в _aesTransport значение new AesTransport(_memoryTransport, _key)
```

<a id="sym-12098"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 37 · method

```
DisposeAsync()
```

AST · строки 37–41

```
39 Операция — await _memoryTransport.DisposeAsync()
40 Операция — await _aesTransport.DisposeAsync()
```

<a id="sym-12099"></a>

## SendAndReceive_VariousBufferSizesOverTcp_SuccessfullyTransferredAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 44 · method

```
SendAndReceive_VariousBufferSizesOverTcp_SuccessfullyTransferredAsync()
```

AST · строки 44–57

```
46 Объявляет — using CancellationTokenSource cts = new(ComputeSocketTests.TestTimoutMs);
47 Записывает в (Socket clientSocket, Socket serverSocket) значение await ComputeSocketTests.CreateSocketsAsync(cts.Token)
48 Объявляет — await using TcpTransport clientTransport = new(clientSocket);
49 Объявляет — await using TcpTransport serverTransport = new(serverSocket);
50 Объявляет — await using AesTransport encryptedClient = new(clientTransport, _key);
51 Объявляет — await using AesTransport encryptedServer = new(serverTransport, _key);
53 Перебор — foreach (int bufferSize in _bufferSizes)
55   Операция — await SendAndReceiveAsync(encryptedClient, encryptedServer, bufferSize, cts.Token)
```

<a id="sym-12100"></a>

## SendAndReceive_VariousBufferSizesInMemory_SuccessfullyTransferredAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 60 · method

```
SendAndReceive_VariousBufferSizesInMemory_SuccessfullyTransferredAsync()
```

AST · строки 60–71

```
62 Объявляет — using CancellationTokenSource cts = new(ComputeSocketTests.TestTimoutMs);
63 Объявляет — await using MemoryComputeTransport memTransport = new();
64 Объявляет — await using AesTransport encryptedClient = new(memTransport, _key);
65 Объявляет — await using AesTransport encryptedServer = new(memTransport, _key);
67 Перебор — foreach (int bufferSize in _bufferSizes)
69   Операция — await SendAndReceiveAsync(encryptedClient, encryptedServer, bufferSize, cts.Token)
```

<a id="sym-12101"></a>

## SendAndReceive_Torture_SuccessfullyTransferredAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 74 · method

```
SendAndReceive_Torture_SuccessfullyTransferredAsync()
```

AST · строки 74–96

```
76 Объявляет — using CancellationTokenSource cts = new(ComputeSocketTests.TestTimoutMs);
77 Объявляет — await using MemoryComputeTransport memTransport = new();
78 Объявляет — await using AesTransport clientAes = new(memTransport, _key);
79 Объявляет — await using AesTransport serverAes = new(memTransport, _key);
81 Перебор — foreach (int bufferSize in _bufferSizes)
83   Объявляет — List<int> evilChunkSizes = [1, 2, 3, bufferSize - 1, bufferSize, bufferSize + 1, bufferSize * 5];
84   Записывает в evilChunkSizes значение [.. evilChunkSizes .Where(size => size > 0) .Where(size => bufferSize < SmallBufferThreshold || size >= MinChunkSizeForLargeBuffers)]
88   Перебор — foreach (int sendChunk in evilChunkSizes)
90     Перебор — foreach (int recvChunk in evilChunkSizes)
92       Операция — await SendAndMultipleReceiveAsync(clientAes, serverAes, bufferSize, () => sendChunk, () => recvChunk, cts.Token)
```

<a id="sym-12102"></a>

## SendAndReceiveAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 98 · method

```
SendAndReceiveAsync(AesTransport client, AesTransport server, int bufferSize, CancellationToken cancellationToken)
```

AST · строки 98–117

```
101 Объявляет — byte[] sentData = new byte[bufferSize];
102 Вызывает _random.NextBytes(sentData)
103 Объявляет — byte[] serverReceivedData = new byte[sentData.Length];
104 Объявляет — byte[] clientReceivedData = new byte[sentData.Length];
107 Операция — await client.SendAsync(sentData, cancellationToken)
108 Операция — await server.SendAsync(sentData, cancellationToken)
109 Объявляет — int serverBytesRead = await server.RecvAsync(serverReceivedData, cancellationToken);
110 Объявляет — int clientBytesRead = await client.RecvAsync(clientReceivedData, cancellationToken);
113 Вызывает Assert.AreEqual(sentData.Length, serverBytesRead)
114 Вызывает Assert.AreEqual(sentData.Length, clientBytesRead)
115 Вызывает CollectionAssert.AreEqual(sentData, serverReceivedData)
116 Вызывает CollectionAssert.AreEqual(sentData, clientReceivedData)
```

<a id="sym-12103"></a>

## SendAndMultipleReceiveAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 119 · method

```
SendAndMultipleReceiveAsync(ComputeTransport client, ComputeTransport server, int bufferSize, Func<int> getSendChunkSize, Func<int> getRecvChunkSize, CancellationToken cancellationToken)
```

AST · строки 119–155

```
123 Объявляет — byte[] testData = new byte[bufferSize];
124 Вызывает _random.NextBytes(testData)
125 Объявляет — using MemoryStream received = new(testData.Length);
126 Объявляет — int bytesSent = 0;
129 Объявляет — Task sendTask = Task.Run(async () => { while (bytesSent < testData.Length) { int bytesLeft = testData.Length - bytesSent; int bytesToSend = Math.Min(getSendChunkSize(), bytesLeft); await client.SendAsync(testData.AsMemory(bytesSent, bytesToSend), cancellationToken); bytesSent += bytesToSend; } }, cancellationToken);
140 Объявляет — Task recvTask = Task.Run(async () => { while (received.Length < testData.Length) { byte[] chunk = new byte[getRecvChunkSize()]; int bytesRead = await server.RecvAsync(chunk, cancellationToken); await received.WriteAsync(chunk, 0, bytesRead, cancellationToken); } }, cancellationToken);
150 Операция — await Task.WhenAll(sendTask, recvTask)
153 Вызывает Assert.AreEqual(testData.Length, received.Length)
154 Вызывает CollectionAssert.AreEqual(testData, received.ToArray())
```

<a id="sym-12104"></a>

## Constructor_InvalidKeyLength_ThrowsArgumentExceptionAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 158 · method

```
Constructor_InvalidKeyLength_ThrowsArgumentExceptionAsync()
```

AST · строки 158–165

```
160 Операция — await Assert.ThrowsExactlyAsync<ArgumentException>(async () => { byte[] invalidKey = new byte[16]; await using AesTransport _ = new(_memoryTransport, invalidKey); })
```

<a id="sym-12105"></a>

## MarkComplete_PropagatedToInnerTransportAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 168 · method

```
MarkComplete_PropagatedToInnerTransportAsync()
```

AST · строки 168–175

```
171 Операция — await _aesTransport.MarkCompleteAsync(CancellationToken.None)
174 Вызывает Assert.IsTrue(_memoryTransport.IsCompleted)
```

<a id="sym-12106"></a>

## MemoryComputeTransport

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 184 · method

```
MemoryComputeTransport()
```

Границы Ctags · строки 184–188

```
186 Объявляет — PipeOptions options = new(pauseWriterThreshold: 10 * 1024 * 1024);
187 Записывает в _pipe значение new Pipe(options)
```

<a id="sym-12107"></a>

## RecvAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 191 · method

```
RecvAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 191–205

```
193 Объявляет — ReadResult result = await _pipe.Reader.ReadAsync(cancellationToken);
195 Если result.Buffer.IsEmpty && result.IsCompleted
197   Возвращает 0
200 Объявляет — int bytesToCopy = (int)Math.Min(buffer.Length, result.Buffer.Length);
201 Вызывает result.Buffer.Slice(0, bytesToCopy).CopyTo(buffer.Span)
202 Вызывает _pipe.Reader.AdvanceTo(result.Buffer.GetPosition(bytesToCopy))
204 Возвращает bytesToCopy
```

<a id="sym-12108"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 208 · method

```
SendAsync(ReadOnlySequence<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 208–218

```
210 Перебор — foreach (ReadOnlyMemory<byte> segment in buffer)
212   Объявляет — FlushResult result = await _pipe.Writer.WriteAsync(segment, cancellationToken);
213   Если result.IsCompleted
215     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-12109"></a>

## MarkCompleteAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 221 · method

```
MarkCompleteAsync(CancellationToken cancellationToken)
```

AST · строки 221–225

```
223 Записывает в IsCompleted значение true
224 Операция — await _pipe.Writer.CompleteAsync()
```

<a id="sym-12110"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/AesTransportTests.cs, строка 228 · method

```
DisposeAsync()
```

AST · строки 228–233

```
230 Операция — await _pipe.Writer.CompleteAsync()
231 Операция — await _pipe.Reader.CompleteAsync()
232 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-12111"></a>

## TestRobomergeTags

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 13 · method

```
TestRobomergeTags()
```

AST · строки 13–28

```
15 Объявляет — string input = """
				#ROBOMERGE-OWNER: foo
				#ROBOMERGE-SOURCE: sourceBranch
				#ROBOMERGE-AUTHOR: bar
				#ROBOMERGE-BOT: robo
				""";
22 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
24 Вызывает Assert.AreEqual("foo", result.RobomergeOwnerTag)
25 Вызывает Assert.AreEqual("sourceBranch", result.RobomergeSourceTag)
26 Вызывает Assert.AreEqual("bar", result.RobomergeAuthorTag)
27 Вызывает Assert.AreEqual("robo", result.RobomergeBotTag)
```

<a id="sym-12112"></a>

## TestJiraTag

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 31 · method

```
TestJiraTag()
```

AST · строки 31–38

```
33 Объявляет — string input = "#jira UE-12345 ";
35 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
37 Вызывает Assert.AreEqual("UE-12345", result.JiraTag)
```

<a id="sym-12113"></a>

## TestTestTag

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 41 · method

```
TestTestTag()
```

AST · строки 41–48

```
43 Объявляет — string input = "#tests SomeTestSuiteHere";
45 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
47 Вызывает Assert.AreEqual("SomeTestSuiteHere", result.TestTag)
```

<a id="sym-12114"></a>

## TestPresubmitTag

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 51 · method

```
TestPresubmitTag()
```

AST · строки 51–58

```
53 Объявляет — string input = "#preflight CL1234";
55 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
57 Вызывает Assert.AreEqual("CL1234", result.PresubmitTag)
```

<a id="sym-12115"></a>

## TestReviewTag

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 61 · method

```
TestReviewTag()
```

AST · строки 61–68

```
63 Объявляет — string input = "#rb test.user";
65 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
67 Вызывает Assert.AreEqual("test.user", result.ReviewTag)
```

<a id="sym-12116"></a>

## TestPreflightTag

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 71 · method

```
TestPreflightTag()
```

AST · строки 71–78

```
73 Объявляет — string input = "#preflight 6927ddf0734f9d0953fc3be5";
75 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
77 Вызывает Assert.AreEqual("6927ddf0734f9d0953fc3be5", result.PresubmitTag)
```

<a id="sym-12117"></a>

## TestVirtualizedTag

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 81 · method

```
TestVirtualizedTag()
```

AST · строки 81–94

```
83 Объявляет — string input = "#virtualized";
85 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
87 Вызывает Assert.AreEqual("true", result.VirtualizedTag)
89 Записывает в input значение "#nonvirtualized"
91 Записывает в result значение CommitDescriptionTagContainer.Create(input)
93 Вызывает Assert.AreEqual("false", result.VirtualizedTag)
```

<a id="sym-12118"></a>

## TestTagsAsSuffix

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 97 · method

```
TestTagsAsSuffix()
```

AST · строки 97–108

```
99 Объявляет — string input = """
				This line should not matter
				Neither should this
				#jira JIRA-999
				""";
105 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
107 Вызывает Assert.AreEqual("JIRA-999", result.JiraTag)
```

<a id="sym-12119"></a>

## TestMissingTagsAsNull

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 111 · method

```
TestMissingTagsAsNull()
```

AST · строки 111–125

```
113 Объявляет — string input = "#jira JIRA-777";
115 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
117 Вызывает Assert.AreEqual("JIRA-777", result.JiraTag)
118 Вызывает Assert.IsNull(result.RobomergeOwnerTag)
119 Вызывает Assert.IsNull(result.RobomergeSourceTag)
120 Вызывает Assert.IsNull(result.RobomergeBotTag)
121 Вызывает Assert.IsNull(result.RobomergeAuthorTag)
122 Вызывает Assert.IsNull(result.TestTag)
123 Вызывает Assert.IsNull(result.PresubmitTag)
124 Вызывает Assert.IsNull(result.ReviewTag)
```

<a id="sym-12120"></a>

## TestMultiTagsMixedOrder

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 128 · method

```
TestMultiTagsMixedOrder()
```

AST · строки 128–149

```
130 Объявляет — string input = """
				Random stuff\n
				#tests TestSuite
				More random stuff
				#ROBOMERGE-AUTHOR: botUser
				#rb test.user
				#jira J-123
				#preflight P123
				#ROBOMERGE-SOURCE: main
				""";
141 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
143 Вызывает Assert.AreEqual("TestSuite", result.TestTag)
144 Вызывает Assert.AreEqual("botUser", result.RobomergeAuthorTag)
145 Вызывает Assert.AreEqual("test.user", result.ReviewTag)
146 Вызывает Assert.AreEqual("J-123", result.JiraTag)
147 Вызывает Assert.AreEqual("P123", result.PresubmitTag)
148 Вызывает Assert.AreEqual("main", result.RobomergeSourceTag)
```

<a id="sym-12121"></a>

## TestTagsAsFrontload

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 152 · method

```
TestTagsAsFrontload()
```

AST · строки 152–176

```
154 Объявляет — string input = """
				#ROBOMERGE-OWNER: userA
				#ROBOMERGE-SOURCE: dev
				#ROBOMERGE-AUTHOR: userB
				#ROBOMERGE-BOT: rb
				#jira XYZ-1
				#preflight P1
				#tests T1
				#rb R1
				# This line simulates extra junk after all tags.
				""";
166 Объявляет — CommitDescriptionTagContainer result = CommitDescriptionTagContainer.Create(input);
168 Вызывает Assert.AreEqual("userA", result.RobomergeOwnerTag)
169 Вызывает Assert.AreEqual("dev", result.RobomergeSourceTag)
170 Вызывает Assert.AreEqual("userB", result.RobomergeAuthorTag)
171 Вызывает Assert.AreEqual("rb", result.RobomergeBotTag)
172 Вызывает Assert.AreEqual("XYZ-1", result.JiraTag)
173 Вызывает Assert.AreEqual("P1", result.PresubmitTag)
174 Вызывает Assert.AreEqual("T1", result.TestTag)
175 Вызывает Assert.AreEqual("R1", result.ReviewTag)
```

<a id="sym-12122"></a>

## TestPerformance

Source/Programs/Shared/EpicGames.Horde.Tests/Commits/CommitTagTests.cs, строка 184 · method

```
TestPerformance()
```

AST · строки 184–257

```
186 Объявляет — string baseLorem = "Lorem ipsum dolor sit amet, consectetur adipiscing elit.\n" + "Lorem ipsum dolor sit amet, consectetur adipiscing elit.\n" + "Sed viverra, justo sed ultrices consectetur, lorem erat posuere nibh,\n" + "a luctus turpis mi sed magna. Integer a nisl non tortor tincidunt\n" + "sollicitudin. Pellentesque habitant morbi tristique senectus et netus\n" + "et malesuada fames ac turpis egestas.\n" + "\n" + "Suspendisse potenti. Curabitur vel sapien ut erat tempor fermentum.\n" + "Maecenas hendrerit augue id nisi pulvinar, nec ultrices sem tincidunt.\n" + "Morbi vel malesuada erat. Vestibulum in ultricies tortor. Nunc tempor\n" + "arcu sed leo commodo, sed bibendum risus mattis. Donec non enim ipsum.\n" + "\n" + "Phasellus ac rhoncus lacus. Sed imperdiet, tortor ac accumsan finibus,\n" + "nibh nulla sodales tortor, vitae hendrerit lacus lorem non odio.\n" + "Vivamus tincidunt nibh non arcu tincidunt, sed feugiat tortor condimentum.\n" + "Aenean blandit magna a faucibus viverra. Duis ac eros sed nunc ullamcorper\n" + "ultrices quis nec erat.\n" + "\n" + "Nullam tempor, odio sit amet convallis finibus, sapien lorem ultrices orci,\n" + "eu interdum urna lorem eget massa. Sed aliquet faucibus quam, sed cursus\n" + "arcu viverra non. Nulla facilisi. In rutrum semper congue. Curabitur\n" + "vulputate libero vitae lacinia cursus.\n";
211 Объявляет — int targetSize = 256 * 1024;
213 Объявляет — System.Text.StringBuilder sb = new(targetSize);
215 Цикл с условием — while (sb.Length < targetSize)
217   Вызывает sb.Append(baseLorem)
220 Объявляет — string largeLorem = sb.ToString();
221 Объявляет — string input = largeLorem + """
				Multiline long content
				#ROBOMERGE-OWNER: userA
				#ROBOMERGE-SOURCE: dev
				#ROBOMERGE-AUTHOR: userB
				#ROBOMERGE-BOT: rb
				#jira XYZ-1
				#preflight P1
				#tests T1
				#rb R1
				# This line simulates extra junk after all tags.
				""";
235 Записывает в _ значение CommitDescriptionTagContainer.Create(input)
237 Объявляет — const int Iterations = 100000;
239 Объявляет — CommitDescriptionTagContainer? last = null;
240 Объявляет — Random rng = new();
242 Цикл — for (int i = 0; i < Iterations; i++)
245   Объявляет — string modifiedInput = input + rng.Next();
246   Записывает в last значение CommitDescriptionTagContainer.Create(modifiedInput)
249 Вызывает Assert.AreEqual("userA", last!.Value.RobomergeOwnerTag)
250 Вызывает Assert.AreEqual("dev", last!.Value.RobomergeSourceTag)
251 Вызывает Assert.AreEqual("userB", last!.Value.RobomergeAuthorTag)
252 Вызывает Assert.AreEqual("rb", last!.Value.RobomergeBotTag)
253 Вызывает Assert.AreEqual("XYZ-1", last!.Value.JiraTag)
254 Вызывает Assert.AreEqual("P1", last!.Value.PresubmitTag)
255 Вызывает Assert.AreEqual("T1", last!.Value.TestTag)
256 Вызывает Assert.AreEqual("R1", last!.Value.ReviewTag)
```

<a id="sym-12123"></a>

## TestSimpleBufferAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/BufferTests.cs, строка 24 · method

```
TestSimpleBufferAsync()
```

AST · строки 24–34

```
26 Объявляет — using PooledBuffer buffer = new(2, 1024);
27 Объявляет — using ComputeBufferWriter bufferWriter = buffer.CreateWriter();
28 Вызывает bufferWriter.AdvanceWritePosition(10)
30 Объявляет — using ComputeBufferReader bufferReader = buffer.CreateReader();
31 Операция — await bufferReader.WaitToReadAsync(9)
32 Вызывает bufferReader.AdvanceReadPosition(9)
33 Операция — await bufferReader.WaitToReadAsync(1)
```

<a id="sym-12124"></a>

## TestOverflowAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/BufferTests.cs, строка 37 · method

```
TestOverflowAsync()
```

AST · строки 37–81

```
39 Объявляет — using PooledBuffer buffer = new(2, 20);
40 Объявляет — using ComputeBufferReader bufferReader = buffer.CreateReader();
41 Объявляет — using ComputeBufferWriter bufferWriter = buffer.CreateWriter();
44 Вызывает Assert.AreEqual(20, bufferWriter.GetWriteBuffer().Length)
45 Вызывает bufferWriter.AdvanceWritePosition(10)
46 Вызывает Assert.AreEqual(10, bufferWriter.GetWriteBuffer().Length)
47 Вызывает bufferWriter.AdvanceWritePosition(10)
48 Вызывает Assert.AreEqual(0, bufferWriter.GetWriteBuffer().Length)
50 Объявляет — Task waitToWriteTask = bufferWriter.WaitToWriteAsync(1).AsTask();
51 Вызывает Assert.IsTrue(waitToWriteTask.IsCompleted)
54 Вызывает Assert.AreEqual(20, bufferWriter.GetWriteBuffer().Length)
55 Вызывает bufferWriter.AdvanceWritePosition(10)
56 Вызывает Assert.AreEqual(10, bufferWriter.GetWriteBuffer().Length)
57 Вызывает bufferWriter.AdvanceWritePosition(10)
58 Вызывает Assert.AreEqual(0, bufferWriter.GetWriteBuffer().Length)
60 Записывает в waitToWriteTask значение bufferWriter.WaitToWriteAsync(1).AsTask()
61 Вызывает Assert.IsFalse(waitToWriteTask.IsCompleted)
64 Вызывает Assert.AreEqual(20, bufferReader.GetReadBuffer().Length)
65 Вызывает bufferReader.AdvanceReadPosition(10)
66 Вызывает Assert.IsFalse(waitToWriteTask.IsCompleted)
68 Вызывает Assert.AreEqual(10, bufferReader.GetReadBuffer().Length)
69 Вызывает bufferReader.AdvanceReadPosition(10)
70 Вызывает Assert.AreEqual(0, bufferReader.GetReadBuffer().Length)
72 Объявляет — Task waitToReadTask = bufferReader.WaitToReadAsync(1).AsTask();
73 Вызывает Assert.IsTrue(waitToReadTask.IsCompleted)
75 Вызывает Assert.AreEqual(20, bufferReader.GetReadBuffer().Length)
76 Операция — await waitToWriteTask
79 Вызывает Assert.AreEqual(20, bufferReader.GetReadBuffer().Length)
80 Вызывает Assert.AreEqual(20, bufferWriter.GetWriteBuffer().Length)
```

<a id="sym-12125"></a>

## TestPooledBufferAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/BufferTests.cs, строка 84 · method

```
TestPooledBufferAsync()
```

AST · строки 84–87

```
86 Операция — await TestProducerConsumerAsync(length => new PooledBuffer(length), CancellationToken.None)
```

<a id="sym-12126"></a>

## TestSharedMemoryBufferAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/BufferTests.cs, строка 90 · method

```
TestSharedMemoryBufferAsync()
```

AST · строки 90–96

```
92 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
94   Операция — await TestProducerConsumerAsync(length => SharedMemoryBuffer.CreateNew(null, length), CancellationToken.None)
```

<a id="sym-12127"></a>

## TestProducerConsumerAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/BufferTests.cs, строка 98 · method

```
TestProducerConsumerAsync(Func<int, ComputeBuffer> createBuffer, CancellationToken cancellationToken)
```

AST · строки 98–128

```
100 Записывает в _ значение cancellationToken
102 Объявляет — const int Length = 8000;
104 Объявляет — Pipe sourceToTargetPipe = new();
105 Объявляет — Pipe targetToSourcePipe = new();
107 Объявляет — await using PipeTransport producerTransport = new(targetToSourcePipe.Reader, sourceToTargetPipe.Writer);
108 Объявляет — await using PipeTransport consumerTransport = new(sourceToTargetPipe.Reader, targetToSourcePipe.Writer);
109 Объявляет — await using RemoteComputeSocket producerSocket = new(producerTransport, ComputeProtocol.Latest, NullLogger.Instance);
110 Объявляет — await using RemoteComputeSocket consumerSocket = new(consumerTransport, ComputeProtocol.Latest, NullLogger.Instance);
112 Объявляет — using ComputeBuffer consumerBuffer = createBuffer(Length);
113 Вызывает consumerSocket.AttachRecvBuffer(ChannelId, consumerBuffer)
115 Объявляет — using ComputeBuffer producerBuffer = createBuffer(Length);
116 Вызывает producerSocket.AttachSendBuffer(ChannelId, producerBuffer)
118 Объявляет — byte[] input = RandomNumberGenerator.GetBytes(Length);
119 Объявляет — Task producerTask = RunProducerAsync(producerBuffer, input);
121 Объявляет — using ComputeBufferReader consumerBufferReader = consumerBuffer.CreateReader();
123 Объявляет — byte[] output = new byte[Length];
124 Операция — await RunConsumerAsync(consumerBufferReader, output)
126 Операция — await producerTask
127 Вызывает Assert.IsTrue(input.SequenceEqual(output))
```

<a id="sym-12128"></a>

## RunProducerAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/BufferTests.cs, строка 130 · method

```
RunProducerAsync(ComputeBuffer buffer, ReadOnlyMemory<byte> input)
```

AST · строки 130–144

```
132 Объявляет — using ComputeBufferWriter writer = buffer.CreateWriter();
134 Объявляет — int offset = 0;
135 Цикл с условием — while (offset < input.Length)
137   Объявляет — int length = Math.Min(input.Length - offset, 100);
138   Операция — await writer.WriteAsync(input.Slice(offset, length))
139   Операция — await Task.Delay(10)
140   Обновляет offset операцией += с length
143 Вызывает writer.MarkComplete()
```

<a id="sym-12129"></a>

## RunConsumerAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/BufferTests.cs, строка 146 · method

```
RunConsumerAsync(ComputeBufferReader reader, Memory<byte> output)
```

AST · строки 146–163

```
148 Объявляет — int offset = 0;
149 Цикл с условием — while (!reader.IsComplete)
151   Объявляет — ReadOnlyMemory<byte> memory = reader.GetReadBuffer();
152   Если memory.Length == 0
154     Операция — await reader.WaitToReadAsync(1, CancellationToken.None)
155     Переходит к следующей итерации — continue;
158   Объявляет — int length = Math.Min(memory.Length, 7);
159   Вызывает memory.Slice(0, length).CopyTo(output.Slice(offset))
160   Вызывает reader.AdvanceReadPosition(length)
161   Обновляет offset операцией += с length
```

<a id="sym-12130"></a>

## TestSendBufferCompleteAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/BufferTests.cs, строка 166 · method

```
TestSendBufferCompleteAsync()
```

AST · строки 166–197

```
168 Объявляет — Pipe recvPipe = new();
169 Объявляет — Pipe sendPipe = new();
170 Объявляет — await using PipeTransport localTransport = new(sendPipe.Reader, recvPipe.Writer);
171 Объявляет — await using PipeTransport remoteTransport = new(recvPipe.Reader, sendPipe.Writer);
172 Объявляет — await using RemoteComputeSocket localSocket = new(localTransport, ComputeProtocol.Latest, NullLogger.Instance);
173 Объявляет — await using RemoteComputeSocket remoteSocket = new(remoteTransport, ComputeProtocol.Latest, NullLogger.Instance);
175 Область использования — using (PooledBuffer remoteBuffer = new(1024))
177   Вызывает remoteSocket.AttachRecvBuffer(1, remoteBuffer)
179   Объявляет — using ComputeBufferReader reader = remoteBuffer.CreateReader();
182   Область использования — using (PooledBuffer localBuffer = new(1024))
184     Вызывает localSocket.AttachSendBuffer(1, localBuffer)
186     Объявляет — using ComputeBufferWriter localBufferWriter = localBuffer.CreateWriter();
187     Операция — await localBufferWriter.WriteAsync(new byte[] { 1, 2, 3 })
190   Вызывает Assert.IsTrue(await reader.WaitToReadAsync(3))
191   Вызывает Assert.IsTrue(reader.GetReadBuffer().Slice(0, 3).Span.SequenceEqual(new byte[] { 1, 2, 3 }))
192   Вызывает reader.AdvanceReadPosition(3)
194   Вызывает Assert.IsFalse(await reader.WaitToReadAsync(1))
195   Вызывает Assert.IsTrue(reader.IsComplete)
```

<a id="sym-12131"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 37 · method

```
Dispose()
```

AST · строки 37–47

```
39 Перебор — foreach (ComputeBufferWriter writer in RecvBufferWriters.Values)
41   Вызывает writer.Dispose()
43 Перебор — foreach (ComputeBufferReader reader in SendBufferReaders.Values)
45   Вызывает reader.Dispose()
```

<a id="sym-12132"></a>

## AttachRecvBuffer

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 49 · method

```
AttachRecvBuffer(int channelId, ComputeBuffer recvBuffer)
```

AST · строки 49–52

```
51 Вызывает RecvBufferWriters.Add(channelId, recvBuffer.CreateWriter())
```

<a id="sym-12133"></a>

## AttachSendBuffer

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 54 · method

```
AttachSendBuffer(int channelId, ComputeBuffer sendBuffer)
```

AST · строки 54–57

```
56 Вызывает SendBufferReaders.Add(channelId, sendBuffer.CreateReader())
```

<a id="sym-12134"></a>

## TestLogger

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 60 · method

```
TestLogger(string prefix)
```

Границы Ctags · строки 60–72

```
62 Вложенное определение — public IDisposable? BeginScope<TState>(TState state) where TState : notnull => null!;
64 Вложенное определение — public bool IsEnabled(LogLevel logLevel) => true;
66 Вложенное определение — public void Log<TState>(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

<a id="sym-12135"></a>

## TestAgentMessageLoopPipeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 75 · method

```
TestAgentMessageLoopPipeAsync()
```

AST · строки 75–85

```
77 Объявляет — Pipe recvPipe = new();
78 Объявляет — Pipe sendPipe = new();
79 Объявляет — await using PipeTransport localTransport = new(sendPipe.Reader, recvPipe.Writer);
80 Объявляет — await using PipeTransport agentTransport = new(recvPipe.Reader, sendPipe.Writer);
81 Объявляет — await using RemoteComputeSocket localSocket = new(localTransport, ComputeProtocol.Latest, new TestLogger("local"));
82 Объявляет — await using RemoteComputeSocket agentSocket = new(agentTransport, ComputeProtocol.Latest, new TestLogger("agent"));
84 Операция — await RunAgentTestsAsync(localSocket, agentSocket)
```

<a id="sym-12136"></a>

## TestAgentMessageLoopTcpAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 88 · method

```
TestAgentMessageLoopTcpAsync()
```

AST · строки 88–99

```
90 Объявляет — using CancellationTokenSource cts = new(TestTimoutMs);
91 Записывает в (Socket clientSocket, Socket serverSocket) значение await CreateSocketsAsync(cts.Token)
93 Объявляет — await using TcpTransport clientTransport = new(clientSocket);
94 Объявляет — await using TcpTransport serverTransport = new(serverSocket);
95 Объявляет — await using RemoteComputeSocket localSocket = new(clientTransport, ComputeProtocol.Latest, new TestLogger("local"));
96 Объявляет — await using RemoteComputeSocket agentSocket = new(serverTransport, ComputeProtocol.Latest, new TestLogger("agent"));
98 Операция — await RunAgentTestsAsync(localSocket, agentSocket, cts.Token)
```

<a id="sym-12137"></a>

## TestAgentMessageLoopTcpSslAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 104 · method

```
TestAgentMessageLoopTcpSslAsync(Encryption encryption)
```

AST · строки 104–121

```
106 Объявляет — using CancellationTokenSource cts = new(TestTimoutMs);
107 Записывает в (Socket clientSocket, Socket serverSocket) значение await CreateSocketsAsync(cts.Token)
109 Объявляет — byte[] certData = TcpSslTransport.GenerateCert(encryption);
110 Объявляет — await using TcpSslTransport clientTransport = new(clientSocket, certData, false);
111 Объявляет — await using TcpSslTransport serverTransport = new(serverSocket, certData, true);
113 Объявляет — Task t1 = clientTransport.AuthenticateAsync(cts.Token);
114 Объявляет — Task t2 = serverTransport.AuthenticateAsync(cts.Token);
115 Операция — await t2
116 Операция — await t1
118 Объявляет — await using RemoteComputeSocket localSocket = new(clientTransport, ComputeProtocol.Latest, new TestLogger("local"));
119 Объявляет — await using RemoteComputeSocket agentSocket = new(serverTransport, ComputeProtocol.Latest, new TestLogger("agent"));
120 Операция — await RunAgentTestsAsync(localSocket, agentSocket, cts.Token)
```

<a id="sym-12138"></a>

## TestAgentMessageLoopTcpAesAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 125 · method

```
TestAgentMessageLoopTcpAesAsync()
```

AST · строки 125–142

```
127 Объявляет — using CancellationTokenSource cts = new(TestTimoutMs);
128 Записывает в (Socket localSocket, Socket agentSocket) значение await CreateSocketsAsync(cts.Token)
130 Объявляет — byte[] key = AesTransport.CreateKey();
131 Объявляет — await using TcpTransport localTcp = new(localSocket);
132 Объявляет — await using TcpTransport agentTcp = new(agentSocket);
133 Объявляет — await using AesTransport localAes = new(localTcp, key);
134 Объявляет — await using AesTransport agentAes = new(agentTcp, key);
136 Объявляет — await using IdleTimeoutTransport localIdleTimeout = new(localAes, TimeSpan.FromSeconds(15));
137 Объявляет — await using IdleTimeoutTransport agentIdleTimeout = new(agentAes, TimeSpan.FromSeconds(15));
138 Объявляет — await using RemoteComputeSocket localComputeSocket = new(localIdleTimeout, ComputeProtocol.Latest, new TestLogger("local"));
139 Объявляет — await using RemoteComputeSocket agentComputeSocket = new(agentIdleTimeout, ComputeProtocol.Latest, new TestLogger("agent"));
141 Операция — await RunAgentTestsAsync(localComputeSocket, agentComputeSocket, cts.Token)
```

<a id="sym-12139"></a>

## CreateSocketsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 144 · method

```
CreateSocketsAsync(CancellationToken cancellationToken)
```

AST · строки 144–154

```
146 Объявляет — int port = GetAvailablePort();
147 Объявляет — using TcpListener listener = new(IPAddress.Loopback, port);
148 Вызывает listener.Start()
149 Объявляет — Socket clientSocket = new(SocketType.Stream, ProtocolType.Tcp);
150 Объявляет — Task clientConnectTask = clientSocket.ConnectAsync(IPAddress.Loopback, port, cancellationToken).AsTask();
151 Объявляет — Socket serverSocket = await listener.AcceptSocketAsync(cancellationToken);
152 Операция — await clientConnectTask
153 Возвращает (clientSocket, serverSocket)
```

<a id="sym-12140"></a>

## RunAgentTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 156 · method

```
RunAgentTestsAsync(RemoteComputeSocket localSocket, RemoteComputeSocket agentSocket, CancellationToken cancellationToken = default)
```

AST · строки 156–245

```
158 Объявляет — DirectoryReference tempDir = new("test-temp-" + DateTime.UtcNow.Ticks);
159 Область использования — await using (BackgroundTask agentTask = BackgroundTask.StartNew(ctx => RunAgentAsync(agentSocket, tempDir, ctx)))
161   Объявляет — const int PrimaryChannelId = 0;
162   Область использования — using (AgentMessageChannel channel = localSocket.CreateAgentMessageChannel(PrimaryChannelId, 4 * 1024 * 1024))
164     Операция — await channel.WaitForAttachAsync(cancellationToken)
166     Операция — await channel.PingAsync(cancellationToken)
167     Область использования — using (AgentMessage message = await channel.ReceiveAsync(cancellationToken))
169       Вызывает Assert.AreEqual(AgentMessageType.Ping, message.Type)
170       Вызывает Assert.IsTrue(message.Data.Span.SequenceEqual([]))
173     Операция — await channel.SendXorRequestAsync(new byte[] { 1, 2, 3 }, 44, cancellationToken)
174     Область использования — using (AgentMessage message = await channel.ReceiveAsync(cancellationToken))
176       Вызывает Assert.AreEqual(AgentMessageType.XorResponse, message.Type)
177       Вызывает Assert.IsTrue(message.Data.Span.SequenceEqual(new byte[] { 1 ^ 44, 2 ^ 44, 3 ^ 44 }))
180     Объявляет — const int SecondaryChannelId = 1;
181     Область использования — using (AgentMessageChannel channel2 = localSocket.CreateAgentMessageChannel(SecondaryChannelId, 4 * 1024 * 1024))
183       Операция — await channel.ForkAsync(SecondaryChannelId, 4 * 1024 * 1024, cancellationToken)
185       Операция — await channel2.WaitForAttachAsync(cancellationToken)
187       Операция — await channel2.SendXorRequestAsync(new byte[] { 1, 2, 3 }, 44, cancellationToken)
188       Область использования — using (AgentMessage message = await channel2.ReceiveAsync(cancellationToken))
190         Вызывает Assert.AreEqual(AgentMessageType.XorResponse, message.Type)
191         Вызывает Assert.IsTrue(message.Data.Span.SequenceEqual(new byte[] { 1 ^ 44, 2 ^ 44, 3 ^ 44 }))
194       Операция — await channel2.CloseAsync(cancellationToken)
197     Объявляет — BundleStorageNamespace storage = BundleStorageNamespace.CreateInMemory(NullLogger.Instance);
198     Область использования — await using (IBlobWriter blobWriter = storage.CreateBlobWriter(cancellationToken: cancellationToken))
200       Объявляет — FileReference file = FileReference.Combine(tempDir, "subdir/hello.txt");
201       Если FileReference.Exists(file)
203         Вызывает FileReference.Delete(file)
205       Вызывает Assert.IsFalse(FileReference.Exists(file))
207       Объявляет — byte[] data = Encoding.UTF8.GetBytes("Hello world");
209       Объявляет — using ChunkedDataWriter writer = new(blobWriter, new ChunkingOptions());
210       Объявляет — ChunkedData chunkedData = await writer.CreateAsync(data, cancellationToken);
212       Объявляет — DirectoryNode directory = new();
213       Вызывает directory.AddFile("hello.txt", FileEntryFlags.None, chunkedData)
215       Объявляет — IHashedBlobRef<DirectoryNode> directoryRef = await blobWriter.WriteBlobAsync(directory, cancellationToken: cancellationToken);
217       Объявляет — DirectoryNode root = new();
218       Вызывает root.AddDirectory(new DirectoryEntry("subdir", directory.Length, directoryRef))
220       Объявляет — IHashedBlobRef<DirectoryNode> handle = await blobWriter.WriteBlobAsync(root, cancellationToken: cancellationToken);
221       Операция — await blobWriter.FlushAsync(cancellationToken)
223       Операция — await channel.UploadFilesAsync("", handle.GetLocator(), storage.Backend, cancellationToken)
225       Вызывает Assert.IsTrue(FileReference.Exists(file))
226       Объявляет — byte[] readData = await FileReference.ReadAllBytesAsync(file, cancellationToken);
227       Вызывает Assert.IsTrue(readData.SequenceEqual(data))
229       Операция — await channel.DeleteFilesAsync(["subdir/hello.txt"], cancellationToken)
231       Операция — await channel.PingAsync(cancellationToken)
232       Область использования — using (AgentMessage message = await channel.ReceiveAsync(cancellationToken))
234         Вызывает Assert.AreEqual(AgentMessageType.Ping, message.Type)
235         Вызывает Assert.IsTrue(message.Data.Span.SequenceEqual([]))
238       Вызывает Assert.IsFalse(FileReference.Exists(file))
243 Операция — await localSocket.CloseAsync(CancellationToken.None)
244 Операция — await agentSocket.CloseAsync(CancellationToken.None)
```

<a id="sym-12141"></a>

## GetAvailablePort

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 248 · method

```
GetAvailablePort()
```

AST · строки 248–274

```
250 Под блокировкой — lock (s_usedPorts)
252   Цикл — for (int i = 0; i < 10; i++)
254     Объявляет — using TcpListener listener = new(IPAddress.Loopback, 0);
255     Защищённый блок — try
257       Вызывает listener.Start()
258       Объявляет — int port = ((IPEndPoint)listener.LocalEndpoint).Port;
259       Если !s_usedPorts.Add(port)
261         Переходит к следующей итерации — continue;
264       Возвращает port
266     finally
268       Вызывает listener.Stop()
272   Выбрасывает исключение — throw new InvalidOperationException("Unable to acquire a locally available IP port");
```

<a id="sym-12142"></a>

## RunAgentAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ComputeSocketTests.cs, строка 276 · method

```
RunAgentAsync(ComputeSocket socket, DirectoryReference tempDir, CancellationToken cancellationToken)
```

AST · строки 276–288

```
278 Защищённый блок — try
280   Объявляет — AgentMessageHandler handler = new(tempDir, null, true, null, null, NullLogger.Instance);
281   Операция — await handler.RunAsync(socket, cancellationToken)
283   Обработчик исключения — catch (Exception e)
285     Вызывает Console.WriteLine("Exception when running agent:\n" + e)
286     Выбрасывает исключение — throw;
```

<a id="sym-12143"></a>

## StubMessageHandler

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ExternalIpResolverTests.cs, строка 21 · method

```
StubMessageHandler(HttpStatusCode statusCode, string content)
```

Границы Ctags · строки 21–25

```
23 Записывает в _statusCode значение statusCode
24 Записывает в Content значение content
```

<a id="sym-12144"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ExternalIpResolverTests.cs, строка 27 · method

```
SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
```

AST · строки 27–30

```
29 Возвращает Task.FromResult(new HttpResponseMessage(_statusCode) { Content = new StringContent(Content) })
```

<a id="sym-12145"></a>

## BasicAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ExternalIpResolverTests.cs, строка 34 · method

```
BasicAsync()
```

AST · строки 34–39

```
36 Вызывает Assert.AreEqual(IPAddress.Parse("192.168.2.3"), await GetIpAsync("192.168.2.3"))
37 Операция — await Assert.ThrowsExactlyAsync<ExternalIpResolverException>(() => GetIpAsync("bad-ip"))
38 Операция — await Assert.ThrowsExactlyAsync<ExternalIpResolverException>(() => GetIpAsync("192.168.2.3", HttpStatusCode.NotFound))
```

<a id="sym-12146"></a>

## CacheIpAddressAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ExternalIpResolverTests.cs, строка 42 · method

```
CacheIpAddressAsync()
```

AST · строки 42–54

```
44 Объявляет — using StubMessageHandler stub = new(HttpStatusCode.OK, "100.200.1.1");
45 Объявляет — using HttpClient httpClient = new(stub);
46 Объявляет — ExternalIpResolver resolver = new(httpClient);
47 Объявляет — IPAddress ip = await resolver.GetExternalIpAddressAsync(CancellationToken.None);
48 Вызывает Assert.AreEqual(IPAddress.Parse("100.200.1.1"), ip)
51 Записывает в stub.Content значение "invalid-ip"
52 Записывает в ip значение await resolver.GetExternalIpAddressAsync(CancellationToken.None)
53 Вызывает Assert.AreEqual(IPAddress.Parse("100.200.1.1"), ip)
```

<a id="sym-12147"></a>

## IntegrationAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ExternalIpResolverTests.cs, строка 58 · method

```
IntegrationAsync()
```

AST · строки 58–64

```
60 Объявляет — using HttpClient httpClient = new();
61 Объявляет — ExternalIpResolver resolver = new(httpClient);
62 Объявляет — IPAddress externalIp = await resolver.GetExternalIpAddressAsync();
63 Вызывает Console.WriteLine("External IP: " + externalIp)
```

<a id="sym-12148"></a>

## GetIpAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/ExternalIpResolverTests.cs, строка 66 · method

```
GetIpAsync(string content, HttpStatusCode statusCode = HttpStatusCode.OK, CancellationToken cancellationToken = default)
```

AST · строки 66–72

```
68 Объявляет — using StubMessageHandler handler = new(statusCode, content);
69 Объявляет — using HttpClient httpClient = new(handler);
70 Объявляет — ExternalIpResolver resolver = new(httpClient);
71 Возвращает await resolver.GetExternalIpAddressAsync(cancellationToken)
```

<a id="sym-12149"></a>

## IdsAreReused

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/RequestIdAllocatorTests.cs, строка 13 · method

```
IdsAreReused()
```

AST · строки 13–21

```
15 Объявляет — RequestIdAllocator ria = new();
16 Объявляет — List<string> before = [ria.AllocateId(), ria.AllocateId(), ria.AllocateId()];
17 Вызывает ria.StartBatch()
18 Объявляет — List<string> after = [ria.AllocateId(), ria.AllocateId(), ria.AllocateId()];
20 Вызывает CollectionAssert.AreEquivalent(before, after)
```

<a id="sym-12150"></a>

## AcceptedIdsAreNotReused

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/RequestIdAllocatorTests.cs, строка 24 · method

```
AcceptedIdsAreNotReused()
```

AST · строки 24–35

```
26 Объявляет — RequestIdAllocator ria = new();
27 Объявляет — List<string> before = [ria.AllocateId(), ria.AllocateId(), ria.AllocateId()];
28 Вызывает ria.MarkAccepted(before[1])
30 Вызывает ria.StartBatch()
31 Объявляет — List<string> after = [ria.AllocateId(), ria.AllocateId(), ria.AllocateId()];
32 Вызывает Assert.IsTrue(after.Remove(before[0]))
33 Вызывает Assert.IsFalse(after.Remove(before[1]))
34 Вызывает Assert.IsTrue(after.Remove(before[2]))
```

<a id="sym-12151"></a>

## TestStreamTransportAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/TransportTests.cs, строка 19 · method

```
TestStreamTransportAsync()
```

AST · строки 19–45

```
21 Объявляет — byte[] input = new byte[256 * 1024];
22 Вызывает new Random(0).NextBytes(input)
24 Объявляет — byte[] payload;
26 Объявляет — using MemoryStream memoryStream = new();
27 Объявляет — await using StreamTransport streamTransport = new(memoryStream);
28 Операция — await streamTransport.SendAsync(input, CancellationToken.None)
29 Записывает в payload значение memoryStream.ToArray()
32 Объявляет — byte[] output = new byte[input.Length];
34 Объявляет — using MemoryStream memoryStream = new(payload);
35 Объявляет — await using StreamTransport streamTransport = new(memoryStream);
36 Операция — await CopyToAsync(streamTransport, output)
39 Цикл — for (int idx = 0; idx < input.Length; idx++)
41   Вызывает Assert.IsTrue(input[idx] == output[idx])
43 Вызывает Assert.IsTrue(input.SequenceEqual(output))
```

<a id="sym-12152"></a>

## TestAesTransportAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/TransportTests.cs, строка 48 · method

```
TestAesTransportAsync()
```

AST · строки 48–90

```
50 Объявляет — byte[] key = new byte[AesTransport.KeyLength];
51 Вызывает new Random(1).NextBytes(key)
53 Объявляет — byte[] input = RandomNumberGenerator.GetBytes(256 * 1024);
54 Вызывает new Random(0).NextBytes(input)
56 Объявляет — byte[] encrypted;
59 Объявляет — using MemoryStream memoryStream = new();
60 Область использования — await using (StreamTransport streamTransport = new(memoryStream))
62   Область использования — await using (AesTransport aesTransport = new(streamTransport, key))
64     Операция — await aesTransport.SendAsync(input, CancellationToken.None)
67 Записывает в encrypted значение memoryStream.ToArray()
70 Объявляет — byte[] output = new byte[input.Length];
72 Объявляет — using MemoryStream memoryStream = new(encrypted);
73 Область использования — await using (StreamTransport streamTransport = new(memoryStream))
75   Область использования — await using (AesTransport aesTransport = new(streamTransport, key))
77     Цикл — for (int offset = 0; offset < output.Length;)
79       Обновляет offset операцией += с await aesTransport.RecvAsync(output.AsMemory(offset), CancellationToken.None)
85 Цикл — for (int idx = 0; idx < input.Length; idx++)
87   Вызывает Assert.IsTrue(input[idx] == output[idx])
89 Вызывает Assert.IsTrue(input.SequenceEqual(output))
```

<a id="sym-12153"></a>

## CopyToAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/TransportTests.cs, строка 92 · method

```
CopyToAsync(ComputeTransport transport, Memory<byte> buffer)
```

AST · строки 92–100

```
94 Цикл — for (int offset = 0; offset < buffer.Length;)
96   Объявляет — int size = await transport.RecvAsync(buffer.Slice(offset), CancellationToken.None);
97   Вызывает Assert.IsTrue(size > 0)
98   Обновляет offset операцией += с size
```

<a id="sym-12154"></a>

## Encrypt

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/UbaCryptoTests.cs, строка 27 · method

```
Encrypt(string data, string expected)
```

AST · строки 27–32

```
29 Объявляет — using UbaCrypto crypto = new(_key);
30 Объявляет — byte[] actual = crypto.Encrypt(Encoding.UTF8.GetBytes(data));
31 Вызывает Assert.AreEqual(expected.Replace(" ", "", StringComparison.Ordinal), Convert.ToHexString(actual))
```

<a id="sym-12155"></a>

## Decrypt

Source/Programs/Shared/EpicGames.Horde.Tests/Compute/UbaCryptoTests.cs, строка 39 · method

```
Decrypt(string encryptedHexString, string expected)
```

AST · строки 39–45

```
41 Объявляет — byte[] encryptedData = Convert.FromHexString(encryptedHexString.Replace(" ", "", StringComparison.Ordinal));
42 Объявляет — using UbaCrypto crypto = new(_key);
43 Объявляет — byte[] actual = crypto.Decrypt(encryptedData);
44 Вызывает Assert.AreEqual(expected, Encoding.UTF8.GetString(actual))
```

<a id="sym-12156"></a>

## StubHttpClientFactory

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 20 · method

```
StubHttpClientFactory(Func<HttpClient> CreateHttpClient)
```

Границы Ctags · строки 20–26

```
22 Вложенное определение — public HttpClient CreateClient(string name)
```

<a id="sym-12157"></a>

## FakeServerWithAuth

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 37 · method

```
FakeServerWithAuth(FakeOidcTokenManager oidcTokenManager, GetAuthConfigResponse? authConfigResponse = null)
```

Границы Ctags · строки 37–46

```
39 Записывает в _authConfigResponse значение authConfigResponse ?? new GetAuthConfigResponse { Method = AuthMethod.OpenIdConnect, ServerUrl = ServerUrl, LocalRedirectUrls = [ServerUrl] }
45 Записывает в _oidcTokenManager значение oidcTokenManager
```

<a id="sym-12158"></a>

## GetAccessTokenUsed

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 52 · method

```
GetAccessTokenUsed(int requestNum = -1)
```

AST · строки 52–56

```
54 Объявляет — HttpRequestMessage req = requestNum == -1 ? HttpRequests.Last() : HttpRequests[requestNum];
55 Возвращает req.Headers.Authorization!.Parameter!
```

<a id="sym-12159"></a>

## GetHttpClientFactory

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 58 · method

```
GetHttpClientFactory()
```

AST · строки 58–61

```
60 Возвращает new StubHttpClientFactory(() => new HttpClient(this) { BaseAddress = new Uri(ServerUrl) })
```

<a id="sym-12160"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 64 · method

```
SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
```

AST · строки 64–82

```
66 Если request.RequestUri?.AbsolutePath == "/api/v1/server/auth"
68   Возвращает Task.FromResult(new HttpResponseMessage(HttpStatusCode.OK) { Content = new StringContent(JsonSerializer.Serialize(_authConfigResponse)) })
71 Вызывает Console.WriteLine($"Saving request {request.RequestUri} {request.Headers.Authorization}")
72 Вызывает HttpRequests.Add(request)
73 Защищённый блок — try
75   Вызывает _oidcTokenManager.ValidateAccessToken(request.Headers.Authorization?.Parameter)
76   Возвращает Task.FromResult(new HttpResponseMessage(HttpStatusCode.OK) { Content = new StringContent(SuccessResponse) })
78   Обработчик исключения — catch (Exception e)
80     Возвращает Task.FromResult(new HttpResponseMessage(HttpStatusCode.Unauthorized) { Content = new StringContent(e.Message) })
```

<a id="sym-12161"></a>

## HordeHttpAuthHandlerTests

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 91 · method

```
HordeHttpAuthHandlerTests()
```

Границы Ctags · строки 91–94

```
93 Записывает в _oidc значение new FakeOidcTokenManager(() => _clock.UtcNow)
```

<a id="sym-12162"></a>

## AccessToken_Valid_IsReusedAsync

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 97 · method

```
AccessToken_Valid_IsReusedAsync()
```

AST · строки 97–107

```
99 Записывает в (HttpClient client, FakeServerWithAuth server) значение CreateClientServer(_oidc)
101 Операция — await SendHttpRequestAsync(client)
102 Вызывает Assert.AreEqual(_oidc.AccessToken, server.GetAccessTokenUsed(0))
104 Операция — await SendHttpRequestAsync(client)
105 Вызывает Assert.AreEqual(_oidc.AccessToken, server.GetAccessTokenUsed(1))
106 Вызывает Assert.AreEqual(server.GetAccessTokenUsed(0), server.GetAccessTokenUsed(1))
```

<a id="sym-12163"></a>

## AccessToken_Expired_IsRefreshedAsync

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 110 · method

```
AccessToken_Expired_IsRefreshedAsync()
```

AST · строки 110–121

```
112 Записывает в (HttpClient client, FakeServerWithAuth server) значение CreateClientServer(_oidc)
115 Операция — await SendHttpRequestAsync(client)
116 Вызывает _clock.Advance(TimeSpan.FromMinutes(30))
118 Операция — await SendHttpRequestAsync(client)
119 Вызывает Assert.AreEqual(_oidc.AccessToken, server.GetAccessTokenUsed())
120 Вызывает Assert.AreNotEqual(server.GetAccessTokenUsed(0), server.GetAccessTokenUsed(1))
```

<a id="sym-12164"></a>

## CreateClientServer

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 124 · method

```
CreateClientServer(FakeOidcTokenManager oidcTokenManager)
```

AST · строки 124–141

```
126 Объявляет — FakeServerWithAuth server = new(oidcTokenManager);
127 Объявляет — using ILoggerFactory loggerFactory = LoggerFactory.Create(builder => { builder.SetMinimumLevel(LogLevel.Debug); builder.AddSimpleConsole(options => { options.SingleLine = true; }); });
133 Объявляет — ILogger<OidcAuthState> logger = loggerFactory.CreateLogger<OidcAuthState>();
134 Объявляет — IOidcAuthStateConfig oidcAuthStateConfig = new OidcAuthStateConfig("Horde");
135 Объявляет — OidcAuthState state = new(oidcTokenManager, new NullStaticAccessTokenProvider(), _clock, oidcAuthStateConfig, logger);
136 Объявляет — HttpOidcAuthHandler authHandler = new(server, state, new HttpOidcAuthHandlerConfig("Horde-AllowInteractiveLogin"));
138 Записывает в authHandler.InnerHandler значение server
139 Объявляет — HttpClient client = new(authHandler);
140 Возвращает (client, server)
```

<a id="sym-12165"></a>

## SendHttpRequestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/HordeHttpTests.cs, строка 143 · method

```
SendHttpRequestAsync(HttpClient client)
```

AST · строки 143–149

```
145 Объявляет — using HttpRequestMessage req = new(HttpMethod.Get, FakeServerWithAuth.ServerUrl);
146 Объявляет — HttpResponseMessage res = await client.SendAsync(req);
147 Вызывает Assert.AreEqual(FakeServerWithAuth.SuccessResponse, await res.Content.ReadAsStringAsync())
148 Вызывает Assert.AreEqual(HttpStatusCode.OK, res.StatusCode)
```

<a id="sym-12166"></a>

## NgramTests

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/LogTests.cs, строка 24 · method

```
NgramTests()
```

AST · строки 24–38

```
26 Объявляет — NgramSetBuilder builder = new();
28 Объявляет — ulong[] values = [1, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233, 377, 610, 987, 1597, 2584, 4181, 6765, 10946, 0xfedcba9876543210UL];
29 Перебор — foreach (ulong value in values)
31   Вызывает builder.Add(value)
34 Объявляет — NgramSet trie = builder.ToNgramSet();
35 Вызывает Assert.IsTrue(Enumerable.SequenceEqual(trie.EnumerateRange(0, UInt64.MaxValue), values))
36 Вызывает Assert.IsTrue(Enumerable.SequenceEqual(trie.EnumerateRange(0, 90), values.Where(x => x <= 90)))
37 Вызывает Assert.IsTrue(Enumerable.SequenceEqual(trie.EnumerateRange(2, 89), values.Where(x => x >= 2 && x <= 89)))
```

<a id="sym-12167"></a>

## IndexTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/LogTests.cs, строка 41 · method

```
IndexTestsAsync()
```

AST · строки 41–99

```
43 Объявляет — KeyValueStorageNamespace store = KeyValueStorageNamespace.CreateInMemory();
46 Объявляет — LogBuilder builder = new(LogFormat.Text, 1, 1, NullLogger.Instance);
48 Объявляет — int readOffset = 0;
49 Объявляет — int readLineIndex = 0;
50 Цикл с условием — while (readOffset < _data.Length)
52   Объявляет — int length = 0;
53   Объявляет — int lineCount = 0;
55   Цикл — for (int idx = readOffset; idx < Math.Min(_data.Length, readOffset + 1883); idx++)
57     Если _data[idx] == '\n'
59       Записывает в length значение (idx + 1) - readOffset
60       Операция — lineCount++
61       Выходит из ближайшего цикла или switch — break;
65   Вызывает builder.WriteData(_data.AsMemory(readOffset, length))
67   Обновляет readOffset операцией += с length
68   Обновляет readLineIndex операцией += с lineCount
72 Объявляет — IHashedBlobRef<LogNode> logRef;
73 Область использования — await using (IBlobWriter writer = store.CreateBlobWriter())
75   Записывает в logRef значение await builder.FlushAsync(writer, true, CancellationToken.None)
77 Объявляет — LogNode log = await logRef.ReadBlobAsync();
80 Объявляет — byte[] readData = new byte[_data.Length];
82 Объявляет — int writeOffset = 0;
83 Перебор — await foreach (ReadOnlyMemory<byte> line in log.ReadLogLinesAsync(0))
85   Вызывает line.CopyTo(readData.AsMemory(writeOffset))
86   Обновляет writeOffset операцией += с line.Length
89 Объявляет — int equalSize = 0;
90 Цикл с условием — while (equalSize < _data.Length && _data[equalSize] == readData[equalSize])
92   Операция — equalSize++
94 Вызывает Assert.AreEqual(equalSize, readOffset)
97 Объявляет — LogIndexNode index = await log.IndexRef.ReadBlobAsync();
98 Операция — await SearchLogDataTestAsync(index)
```

<a id="sym-12168"></a>

## PartialTokenTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/LogTests.cs, строка 102 · method

```
PartialTokenTestsAsync()
```

AST · строки 102–150

```
104 Объявляет — KeyValueStorageNamespace store = KeyValueStorageNamespace.CreateInMemory();
107 Объявляет — string[] lines = [ "abcdefghi\n", "jklmno123\n", "pqrst99uv\n", "wx\n" ];
115 Объявляет — LogBuilder builder = new(LogFormat.Text, 1, 1, NullLogger.Instance);
116 Цикл — for (int lineIdx = 0; lineIdx < lines.Length; lineIdx++)
118   Вызывает builder.WriteData(Encoding.UTF8.GetBytes(lines[lineIdx]))
121 Объявляет — IHashedBlobRef<LogNode> rootNodeRef;
122 Область использования — await using (IBlobWriter writer = store.CreateBlobWriter())
124   Записывает в rootNodeRef значение await builder.FlushAsync(writer, true, CancellationToken.None)
128 Объявляет — LogNode rootNode = await rootNodeRef.ReadBlobAsync();
129 Объявляет — LogIndexNode index = await rootNode.IndexRef.ReadBlobAsync();
131 Цикл — for (int lineIdx = 0; lineIdx < lines.Length; lineIdx++)
133   Цикл — for (int strLen = 1; strLen < 7; strLen++)
135     Цикл — for (int strOfs = 0; strOfs + strLen < lines[lineIdx].Length - 1; strOfs++)
137       Объявляет — string str = lines[lineIdx].Substring(strOfs, strLen);
139       Объявляет — SearchStats stats = new();
140       Объявляет — List<int> results = await index.SearchAsync(0, new SearchTerm(str), stats).ToListAsync();
141       Вызывает Assert.AreEqual(1, results.Count)
142       Вызывает Assert.AreEqual(lineIdx, results[0])
144       Вызывает Assert.AreEqual(1, stats.NumScannedBlocks)
145       Вызывает Assert.AreEqual(3, stats.NumSkippedBlocks)
146       Вызывает Assert.AreEqual(0, stats.NumFalsePositiveBlocks)
```

<a id="sym-12169"></a>

## SearchLogDataTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/LogTests.cs, строка 196 · method

```
SearchLogDataTestAsync(LogIndexNode index)
```

AST · строки 196–203

```
198 Операция — await SearchLogDataTestAsync(index, "HISPANIOLA", 0, 4, [1503, 1520, 1525, 1595])
199 Операция — await SearchLogDataTestAsync(index, "Hispaniola", 0, 4, [1503, 1520, 1525, 1595])
200 Операция — await SearchLogDataTestAsync(index, "HizpaniolZ", 0, 4, [])
201 Операция — await SearchLogDataTestAsync(index, "Pieces of eight!", 0, 100, [2227, 2228, 5840, 5841, 7520])
202 Операция — await SearchLogDataTestAsync(index, "NEWSLETTER", 0, 100, [7886])
```

<a id="sym-12170"></a>

## SearchLogDataTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/LogTests.cs, строка 205 · method

```
SearchLogDataTestAsync(LogIndexNode index, string text, int firstLine, int count, int[] expectedLines)
```

AST · строки 205–210

```
207 Объявляет — SearchStats stats = new();
208 Объявляет — List<int> lines = await index.SearchAsync(firstLine, new SearchTerm(text), stats, CancellationToken.None).Take(count).ToListAsync();
209 Вызывает Assert.IsTrue(lines.SequenceEqual(expectedLines))
```

<a id="sym-12171"></a>

## Log

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 39 · method

```
Log(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

AST · строки 39–43

```
41 Объявляет — JsonLogEvent logEvent = JsonLogEvent.FromLoggerState(logLevel, eventId, state, exception, formatter);
42 Вызывает _lines.Add(LogEvent.Read(logEvent.Data.Span))
```

<a id="sym-12172"></a>

## JsonLogEventTest

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 47 · method

```
JsonLogEventTest()
```

AST · строки 47–58

```
49 Объявляет — JsonLoggerImpl impl = new();
50 Вызывает impl.LogInformation("Hello {Text}", "world")
51 Вызывает impl.LogInformation("Hello {Text}", "world")
53 Вызывает Assert.AreEqual(2, impl._lines.Count)
54 Вызывает Assert.AreEqual("Hello world", impl._lines[0].ToString())
55 Вызывает Assert.AreEqual("world", impl._lines[0].GetProperty("Text")?.ToString())
56 Вызывает Assert.AreEqual("Hello world", impl._lines[1].ToString())
57 Вызывает Assert.AreEqual("world", impl._lines[1].GetProperty("Text")?.ToString())
```

<a id="sym-12173"></a>

## SplitMultiLineMessage

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 60 · method

```
SplitMultiLineMessage(string message)
```

AST · строки 60–71

```
62 Объявляет — JsonLogEvent jsonLogEvent;
63 Вызывает Assert.IsTrue(JsonLogEvent.TryParse(Encoding.UTF8.GetBytes(message), out jsonLogEvent))
65 Объявляет — ServerLogPacketBuilder writer = new();
66 Объявляет — int count = writer.SanitizeAndWriteEvent(jsonLogEvent);
68 Объявляет — string[] result = Encoding.UTF8.GetString(writer.CreatePacket().Item1.Span).Split('\n', StringSplitOptions.RemoveEmptyEntries);
69 Вызывает Assert.AreEqual(count, result.Length)
70 Возвращает result
```

<a id="sym-12174"></a>

## MultiLineFormatTest

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 74 · method

```
MultiLineFormatTest()
```

AST · строки 74–87

```
76 Объявляет — const string Msg = @"{""level"":""Information"",""message"":""ignored"",""format"":""This\nis a\nmulti-{Line}-end\nlog message {Var1} {Var2}"",""properties"":{""Line"":""line\nsplit\nin\nfour"",""Var1"":123,""Var2"":{""$type"":""SourceFile"",""$text"":""D:\\build\\\u002B\u002BUE5\\Sync\\GenerateProjectFiles.bat"",""relativePath"":""GenerateProjectFiles.bat"",""depotPath"":""//UE5/Main/GenerateProjectFiles.bat@20392842""}}}";
78 Объявляет — string[] result = SplitMultiLineMessage(Msg);
79 Вызывает Assert.AreEqual(7, result.Length)
80 Вызывает Assert.AreEqual(@"{""level"":""Information"",""message"":""This"",""format"":""This"",""properties"":{""Var1"":123,""Var2"":{""$type"":""SourceFile"",""$text"":""D:\\build\\\u002B\u002BUE5\\Sync\\GenerateProjectFiles.bat"",""relativePath"":""GenerateProjectFiles.bat"",""depotPath"":""//UE5/Main/GenerateProjectFiles.bat@20392842""}},""line"":0,""lineCount"":7}", result[0])
81 Вызывает Assert.AreEqual(@"{""level"":""Information"",""message"":""is a"",""format"":""is a"",""properties"":{""Var1"":123,""Var2"":{""$type"":""SourceFile"",""$text"":""D:\\build\\\u002B\u002BUE5\\Sync\\GenerateProjectFiles.bat"",""relativePath"":""GenerateProjectFiles.bat"",""depotPath"":""//UE5/Main/GenerateProjectFiles.bat@20392842""}},""line"":1,""lineCount"":7}", result[1])
82 Вызывает Assert.AreEqual(@"{""level"":""Information"",""message"":""multi-line"",""format"":""multi-{Line$0}"",""properties"":{""Var1"":123,""Var2"":{""$type"":""SourceFile"",""$text"":""D:\\build\\\u002B\u002BUE5\\Sync\\GenerateProjectFiles.bat"",""relativePath"":""GenerateProjectFiles.bat"",""depotPath"":""//UE5/Main/GenerateProjectFiles.bat@20392842""},""Line$0"":""line""},""line"":2,""lineCount"":7}", result[2])
83 Вызывает Assert.AreEqual(@"{""level"":""Information"",""message"":""split"",""format"":""{Line$1}"",""properties"":{""Var1"":123,""Var2"":{""$type"":""SourceFile"",""$text"":""D:\\build\\\u002B\u002BUE5\\Sync\\GenerateProjectFiles.bat"",""relativePath"":""GenerateProjectFiles.bat"",""depotPath"":""//UE5/Main/GenerateProjectFiles.bat@20392842""},""Line$1"":""split""},""line"":3,""lineCount"":7}", result[3])
84 Вызывает Assert.AreEqual(@"{""level"":""Information"",""message"":""in"",""format"":""{Line$2}"",""properties"":{""Var1"":123,""Var2"":{""$type"":""SourceFile"",""$text"":""D:\\build\\\u002B\u002BUE5\\Sync\\GenerateProjectFiles.bat"",""relativePath"":""GenerateProjectFiles.bat"",""depotPath"":""//UE5/Main/GenerateProjectFiles.bat@20392842""},""Line$2"":""in""},""line"":4,""lineCount"":7}", result[4])
85 Вызывает Assert.AreEqual(@"{""level"":""Information"",""message"":""four-end"",""format"":""{Line$3}-end"",""properties"":{""Var1"":123,""Var2"":{""$type"":""SourceFile"",""$text"":""D:\\build\\\u002B\u002BUE5\\Sync\\GenerateProjectFiles.bat"",""relativePath"":""GenerateProjectFiles.bat"",""depotPath"":""//UE5/Main/GenerateProjectFiles.bat@20392842""},""Line$3"":""four""},""line"":5,""lineCount"":7}", result[5])
86 Вызывает Assert.AreEqual(@"{""level"":""Information"",""message"":""log message 123 D:\\build\\\u002B\u002BUE5\\Sync\\GenerateProjectFiles.bat"",""format"":""log message {Var1} {Var2}"",""properties"":{""Var1"":123,""Var2"":{""$type"":""SourceFile"",""$text"":""D:\\build\\\u002B\u002BUE5\\Sync\\GenerateProjectFiles.bat"",""relativePath"":""GenerateProjectFiles.bat"",""depotPath"":""//UE5/Main/GenerateProjectFiles.bat@20392842""}},""line"":6,""lineCount"":7}", result[6])
```

<a id="sym-12175"></a>

## InvalidCharactersText

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 90 · method

```
InvalidCharactersText()
```

AST · строки 90–108

```
92 Объявляет — byte[] data = Encoding.UTF8.GetBytes(@"{""level"":""Information"",""message"":""test"",""format"":""GOOD\nBAD""}");
93 Объявляет — int idx = data.AsSpan().IndexOf(Encoding.UTF8.GetBytes("BAD"));
94 Записывает в data[idx] значение 0xef
95 Записывает в data[idx + 1] значение 0xbb
97 Объявляет — ServerLogPacketBuilder writer = new();
98 Объявляет — int count = writer.SanitizeAndWriteEvent(JsonLogEvent.Parse(data));
99 Вызывает Assert.AreEqual(1, count)
101 Объявляет — string[] result = Encoding.UTF8.GetString(writer.CreatePacket().Item1.Span).Split('\n', StringSplitOptions.RemoveEmptyEntries);
102 Вызывает Assert.AreEqual(1, result.Length)
104 Объявляет — LogEvent logEvent = LogEvent.Read(Encoding.UTF8.GetBytes(result[0]));
106 Объявляет — const string ExpectedError = "Invalid json log event: {\"level\":\"Information\",\"message\":\"test\",\"format\":\"GOOD\\n\\xef\\xbbD\"}";
107 Вызывает Assert.AreEqual(ExpectedError, logEvent.ToString())
```

<a id="sym-12176"></a>

## MultiLineMessageTest

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 111 · method

```
MultiLineMessageTest()
```

AST · строки 111–119

```
113 Объявляет — const string Msg = @"{""level"":""Information"",""message"":""This is \na multi-line string""}";
115 Объявляет — string[] result = SplitMultiLineMessage(Msg);
116 Вызывает Assert.AreEqual(2, result.Length)
117 Вызывает Assert.AreEqual(@"{""level"":""Information"",""message"":""This is "",""line"":0,""lineCount"":2}", result[0])
118 Вызывает Assert.AreEqual(@"{""level"":""Information"",""message"":""a multi-line string"",""line"":1,""lineCount"":2}", result[1])
```

<a id="sym-12177"></a>

## MultiLineDecoyTest

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 122 · method

```
MultiLineDecoyTest()
```

AST · строки 122–129

```
124 Объявляет — const string Msg = @"{""level"":""Information"",""message"":""This is \\\\not a multi-line format string""}";
126 Объявляет — string[] result = SplitMultiLineMessage(Msg);
127 Вызывает Assert.AreEqual(1, result.Length)
128 Вызывает Assert.AreEqual(Msg, result[0])
```

<a id="sym-12178"></a>

## MoveNext

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 143 · method

```
MoveNext(CancellationToken cancellationToken)
```

AST · строки 143–153

```
145 Цикл с условием — while (await _reader.WaitToReadAsync(cancellationToken))
147   Если _reader.TryRead(out _current)
149     Возвращает true
152 Возвращает false
```

<a id="sym-12179"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 165 · method

```
CompleteAsync()
```

AST · строки 165–169

```
167 Вызывает _writer.Complete()
168 Возвращает Task.CompletedTask
```

<a id="sym-12180"></a>

## UpdateLogAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 196 · method

```
UpdateLogAsync(RpcUpdateLogRequest request, CallOptions options)
```

AST · строки 196–200

```
198 Записывает в Logs[LogId.Parse(request.LogId)] значение new BlobLocator(request.TargetLocator)
199 Возвращает new AsyncUnaryCall<RpcUpdateLogResponse>(Task.FromResult(new RpcUpdateLogResponse()), Task.FromResult(new Metadata()), () => Status.DefaultSuccess, () => [], () => { })
```

<a id="sym-12181"></a>

## UpdateLogTail

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 202 · method

```
UpdateLogTail(CallOptions options)
```

AST · строки 202–211

```
204 Возвращает GrpcHelpers.CreateDuplexCall<RpcUpdateLogTailRequest, RpcUpdateLogTailResponse>(async (reader, writer) => { while (await reader.WaitToReadAsync()) { reader.TryRead(out RpcUpdateLogTailRequest? request); } })
```

<a id="sym-12182"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 233 · method

```
LoginAsync(bool allowLogin, CancellationToken cancellationToken)
```

AST · строки 233–234

```
234 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12183"></a>

## CreateHttpClient

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 236 · method

```
CreateHttpClient()
```

AST · строки 236–237

```
237 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12184"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 239 · method

```
GetStorageNamespace(string relativePath, string? accessToken = null)
```

AST · строки 239–248

```
241 Объявляет — BundleStorageNamespace? storageNamespace;
242 Если !StorageNamespaces.TryGetValue(relativePath, out storageNamespace)
244   Записывает в storageNamespace значение BundleStorageNamespace.CreateInMemory(NullLogger.Instance)
245   Вызывает StorageNamespaces.Add(relativePath, storageNamespace)
247 Возвращает storageNamespace
```

<a id="sym-12185"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 250 · method

```
DisposeAsync()
```

AST · строки 250–254

```
252 Вызывает StorageNamespaces.Clear()
253 Возвращает default
```

<a id="sym-12186"></a>

## GetAccessTokenAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 256 · method

```
GetAccessTokenAsync(bool interactive, CancellationToken cancellationToken = default)
```

AST · строки 256–257

```
257 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12187"></a>

## CreateGrpcChannelAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 259 · method

```
CreateGrpcChannelAsync(CancellationToken cancellationToken = default)
```

AST · строки 259–260

```
260 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12188"></a>

## HasValidAccessToken

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 271 · method

```
HasValidAccessToken()
```

AST · строки 271–272

```
272 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12189"></a>

## CreateServerLogger

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 274 · method

```
CreateServerLogger(LogId logId, LogLevel minimumLevel = LogLevel.Information)
```

AST · строки 274–275

```
275 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12190"></a>

## StorageLoggerTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 279 · method

```
StorageLoggerTestAsync()
```

AST · строки 279–333

```
281 Объявляет — await using BundleCache cache = new();
282 Объявляет — await using FakeHordeClient hordeClient = new();
284 Объявляет — LogId logId = default;
286 Объявляет — const int Count = 20000;
287 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
289   Цикл — for (int idx = 0; idx < Count; idx++)
291     Вызывает logger.LogInformation("Testing {Number}", idx)
296 Объявляет — IStorageNamespace storageNamespace = hordeClient.GetStorageNamespace(logId);
297 Объявляет — LogNode file = await storageNamespace.CreateBlobRef(hordeClient.LogRpc.Logs[logId]).ReadBlobAsync<LogNode>();
300 Объявляет — List<Utf8String> extractedIndexText = [];
302 Объявляет — LogIndexNode index = await file.IndexRef.ReadBlobAsync();
303 Перебор — foreach (LogChunkRef block in index.PlainTextChunkRefs)
305   Объявляет — LogChunkNode text = await block.Target.ReadBlobAsync();
306   Вызывает extractedIndexText.AddRange(text.Lines)
309 Вызывает Assert.AreEqual(Count, extractedIndexText.Count)
310 Цикл — for (int idx = 0; idx < Count; idx++)
312   Вызывает Assert.AreEqual(extractedIndexText[idx], new Utf8String($"Testing {idx}"))
316 Объявляет — List<string> extractedBodyText = [];
318 Перебор — foreach (LogChunkRef blockRef in file.TextChunkRefs)
320   Объявляет — LogChunkNode blockText = await blockRef.Target.ReadBlobAsync();
321   Перебор — foreach (Utf8String line in blockText.Lines)
323     Объявляет — LogEvent logEvent = LogEvent.Read(line.Span);
324     Вызывает extractedBodyText.Add(logEvent.ToString())
328 Вызывает Assert.AreEqual(Count, extractedBodyText.Count)
329 Цикл — for (int idx = 0; idx < Count; idx++)
331   Вызывает Assert.AreEqual(extractedBodyText[idx], $"Testing {idx}")
```

<a id="sym-12191"></a>

## LongMessageTest

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 336 · method

```
LongMessageTest()
```

AST · строки 336–380

```
338 Объявляет — DateTime time = new(2023, 1, 1, 0, 0, 0, 0, DateTimeKind.Utc);
340 Объявляет — string longLineA = String.Join("\n", Enumerable.Range(0, 5).Select(x => $"A{x}"));
341 Объявляет — string longLineB = String.Join("\n", Enumerable.Range(0, 5).Select(x => $"B{x}"));
342 Объявляет — string longLineC = String.Join("\n", Enumerable.Range(0, 5).Select(x => $"C{x}"));
344 Объявляет — Dictionary<string, object?> properties = new() { ["LongLineA"] = longLineA, ["LongLineB"] = longLineB, ["LongLineC"] = longLineC, };
351 Объявляет — LogEvent baseEvent = new(time, LogLevel.Information, default, $"start {longLineA} x {longLineB} y\nz {longLineC} end", "start {LongLineA} x {LongLineB} y\nz {LongLineC} end", properties, null);
353 Объявляет — ServerLogPacketBuilder writer = new();
354 Вызывает writer.SanitizeAndWriteEvent(new JsonLogEvent(baseEvent))
356 Объявляет — string[] output = Encoding.UTF8.GetString(writer.CreatePacket().Item1.Span).Split('\n');
357 Объявляет — string[] expected = [ @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""start A0"",""format"":""start {LongLineA$0}"",""properties"":{""LongLineA$0"":""A0""},""line"":0,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""A1"",""format"":""{LongLineA$1}"",""properties"":{""LongLineA$1"":""A1""},""line"":1,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""A2"",""format"":""{LongLineA$2}"",""properties"":{""LongLineA$2"":""A2""},""line"":2,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""A3"",""format"":""{LongLineA$3}"",""properties"":{""LongLineA$3"":""A3""},""line"":3,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""A4 x B0"",""format"":""{LongLineA$4} x {LongLineB$0}"",""properties"":{""LongLineA$4"":""A4"",""LongLineB$0"":""B0""},""line"":4,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""B1"",""format"":""{LongLineB$1}"",""properties"":{""LongLineB$1"":""B1""},""line"":5,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""B2"",""format"":""{LongLineB$2}"",""properties"":{""LongLineB$2"":""B2""},""line"":6,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""B3"",""format"":""{LongLineB$3}"",""properties"":{""LongLineB$3"":""B3""},""line"":7,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""B4 y"",""format"":""{LongLineB$4} y"",""properties"":{""LongLineB$4"":""B4""},""line"":8,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""z C0"",""format"":""z {LongLineC$0}"",""properties"":{""LongLineC$0"":""C0""},""line"":9,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""C1"",""format"":""{LongLineC$1}"",""properties"":{""LongLineC$1"":""C1""},""line"":10,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""C2"",""format"":""{LongLineC$2}"",""properties"":{""LongLineC$2"":""C2""},""line"":11,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""C3"",""format"":""{LongLineC$3}"",""properties"":{""LongLineC$3"":""C3""},""line"":12,""lineCount"":14}", @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""C4 end"",""format"":""{LongLineC$4} end"",""properties"":{""LongLineC$4"":""C4""},""line"":13,""lineCount"":14}", "" ];
376 Цикл — for (int idx = 0; idx < output.Length; idx++)
378   Вызывает Assert.AreEqual(expected[idx], output[idx])
```

<a id="sym-12192"></a>

## MaxPacketLengthTest

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 383 · method

```
MaxPacketLengthTest()
```

AST · строки 383–399

```
385 Объявляет — DateTime time = new(2023, 1, 1, 0, 0, 0, 0, DateTimeKind.Utc);
387 Объявляет — LogEvent baseEvent = new(time, LogLevel.Information, default, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ", null, null, null);
389 Объявляет — ServerLogPacketBuilder writer = new(maxPacketLength: 85);
390 Вызывает writer.SanitizeAndWriteEvent(new JsonLogEvent(baseEvent))
391 Вызывает writer.SanitizeAndWriteEvent(new JsonLogEvent(baseEvent))
393 Цикл — for (int idx = 0; idx < 2; idx++)
395   Объявляет — string output = Encoding.UTF8.GetString(writer.CreatePacket().Item1.Span);
396   Объявляет — string expected = @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ""}" + "\n";
397   Вызывает Assert.AreEqual(expected, output)
```

<a id="sym-12193"></a>

## MaxLineLengthTest

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLogPacketBuilderTests.cs, строка 402 · method

```
MaxLineLengthTest()
```

AST · строки 402–422

```
404 Объявляет — DateTime time = new(2023, 1, 1, 0, 0, 0, 0, DateTimeKind.Utc);
406 Объявляет — LogEvent baseEvent = new(time, LogLevel.Information, default, "abcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ", null, null, null);
408 Объявляет — ServerLogPacketBuilder writer = new(85);
409 Вызывает writer.SanitizeAndWriteEvent(new JsonLogEvent(baseEvent))
411 Объявляет — string[] output = Encoding.UTF8.GetString(writer.CreatePacket().Item1.Span).Split('\n');
412 Объявляет — string[] expected = [ @"{""time"":""2023-01-01T00:00:00"",""level"":""Information"",""message"":""abcdefghijklmnopqrstuvwxyzABCDEFGHI [...]""}", "" ];
418 Цикл — for (int idx = 0; idx < output.Length; idx++)
420   Вызывает Assert.AreEqual(expected[idx], output[idx])
```

<a id="sym-12194"></a>

## MoveNext

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 46 · method

```
MoveNext(CancellationToken cancellationToken)
```

AST · строки 46–56

```
48 Цикл с условием — while (await _reader.WaitToReadAsync(cancellationToken))
50   Если _reader.TryRead(out _current)
52     Возвращает true
55 Возвращает false
```

<a id="sym-12195"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 68 · method

```
CompleteAsync()
```

AST · строки 68–72

```
70 Вызывает _writer.Complete()
71 Возвращает Task.CompletedTask
```

<a id="sym-12196"></a>

## UpdateLogAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 101 · method

```
UpdateLogAsync(RpcUpdateLogRequest request, CallOptions options)
```

AST · строки 101–106

```
103 Записывает в Logs[LogId.Parse(request.LogId)] значение new BlobLocator(request.TargetLocator)
104 Вызывает UpdateLogChannel.Writer.TryWrite(request)
105 Возвращает new AsyncUnaryCall<RpcUpdateLogResponse>(Task.FromResult(new RpcUpdateLogResponse()), Task.FromResult(new Metadata()), () => Status.DefaultSuccess, () => [], () => { })
```

<a id="sym-12197"></a>

## CreateLogEventsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 108 · method

```
CreateLogEventsAsync(RpcCreateLogEventsRequest request, CallOptions options)
```

AST · строки 108–112

```
110 Вызывает CreateLogEventsChannel.Writer.TryWrite(request)
111 Возвращает new AsyncUnaryCall<Empty>(Task.FromResult(new Empty()), Task.FromResult(new Metadata()), () => Status.DefaultSuccess, () => [], () => { })
```

<a id="sym-12198"></a>

## UpdateLogTail

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 114 · method

```
UpdateLogTail(CallOptions options)
```

AST · строки 114–126

```
116 Возвращает GrpcHelpers.CreateDuplexCall<RpcUpdateLogTailRequest, RpcUpdateLogTailResponse>(async (reader, writer) => { while (await reader.WaitToReadAsync()) { if (reader.TryRead(out RpcUpdateLogTailRequest? request)) { UpdateLogTailChannel.Writer.TryWrite(request); } } })
```

<a id="sym-12199"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 149 · method

```
LoginAsync(bool allowLogin, CancellationToken cancellationToken)
```

AST · строки 149–150

```
150 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12200"></a>

## CreateHttpClient

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 152 · method

```
CreateHttpClient()
```

AST · строки 152–153

```
153 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12201"></a>

## GetStorageNamespace

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 155 · method

```
GetStorageNamespace(string relativePath, string? accessToken = null)
```

AST · строки 155–169

```
157 Объявляет — BundleStorageNamespace? storageNamespace;
158 Если !StorageNamespaces.TryGetValue(relativePath, out storageNamespace)
160   Записывает в storageNamespace значение BundleStorageNamespace.CreateInMemory(NullLogger.Instance)
161   Вызывает StorageNamespaces.Add(relativePath, storageNamespace)
163 Объявляет — IStorageNamespace result = storageNamespace;
164 Если StorageNamespaceDecorator != null
166   Записывает в result значение StorageNamespaceDecorator(result)
168 Возвращает result
```

<a id="sym-12202"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 171 · method

```
DisposeAsync()
```

AST · строки 171–175

```
173 Вызывает StorageNamespaces.Clear()
174 Возвращает default
```

<a id="sym-12203"></a>

## GetAccessTokenAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 177 · method

```
GetAccessTokenAsync(bool interactive, CancellationToken cancellationToken = default)
```

AST · строки 177–178

```
178 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12204"></a>

## CreateGrpcChannelAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 180 · method

```
CreateGrpcChannelAsync(CancellationToken cancellationToken = default)
```

AST · строки 180–181

```
181 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12205"></a>

## HasValidAccessToken

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 192 · method

```
HasValidAccessToken()
```

AST · строки 192–193

```
193 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12206"></a>

## CreateServerLogger

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 195 · method

```
CreateServerLogger(LogId logId, LogLevel minimumLevel = LogLevel.Information)
```

AST · строки 195–196

```
196 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12207"></a>

## ThrowOnWriterDisposeStorageNamespace

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 199 · method

```
ThrowOnWriterDisposeStorageNamespace(IStorageNamespace inner)
```

Границы Ctags · строки 199–208

```
201 Вложенное определение — public IBlobRef CreateBlobRef(BlobLocator locator) => inner.CreateBlobRef(locator);
202 Вложенное определение — public IBlobWriter CreateBlobWriter(string? basePath = null, BlobSerializerOptions? serializerOptions = null, CancellationToken cancellationToken = default)
204 Вложенное определение — public IStorageWriter CreateWriter(CancellationToken cancellationToken = default) => inner.CreateWriter(cancellationToken);
205 Вложенное определение — public Task<BlobAlias[]> FindAliasesAsync(string name, int? maxResults = null, CancellationToken cancellationToken = default) => inner.FindAliasesAsync(name, maxResults, cancellationToken);
206 Вложенное определение — public Task<IHashedBlobRef?> TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default) => inner.TryReadRefAsync(name, cacheTime, cancellationToken);
207 Вложенное определение — public void GetStats(StorageStats stats) => inner.GetStats(stats);
```

<a id="sym-12208"></a>

## ThrowOnDisposeBlobWriter

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 210 · method

```
ThrowOnDisposeBlobWriter(IBlobWriter inner)
```

Границы Ctags с фрагментами · строки 210–231

```
212 Объявляет — public BlobSerializerOptions Options => inner.Options;
213 Объявляет — public ReadOnlyMemory<byte> WrittenMemory => inner.WrittenMemory;
214 Объявляет — public int Length => inner.Length;
215 Вложенное определение — public void AddAlias(string name, int rank, ReadOnlyMemory<byte> data) => inner.AddAlias(name, rank, data);
216 Вложенное определение — public Task FlushAsync(CancellationToken cancellationToken = default) => inner.FlushAsync(cancellationToken);
217 Вложенное определение — public IBlobWriter Fork() => inner.Fork();
218 Вложенное определение — public ValueTask<IHashedBlobRef> CompleteAsync(BlobType type, CancellationToken cancellationToken = default) => inner.CompleteAsync(type, cancellationToken);
219 Вложенное определение — public ValueTask<IHashedBlobRef<T>> CompleteAsync<T>(BlobType type, CancellationToken cancellationToken = default) => inner.CompleteAsync<T>(type, cancellationToken);
220 Вложенное определение — public void WriteBlobHandleDangerous(IBlobRef handle) => inner.WriteBlobHandleDangerous(handle);
221 Вложенное определение — public void WriteBlobRef(IHashedBlobRef blobRef) => inner.WriteBlobRef(blobRef);
222 Вложенное определение — public Span<byte> GetSpan(int sizeHint = 0) => inner.GetSpan(sizeHint);
223 Вложенное определение — public Memory<byte> GetMemory(int sizeHint = 0) => inner.GetMemory(sizeHint);
224 Вложенное определение — public void Advance(int length) => inner.Advance(length);
226 Вложенное определение — public ValueTask DisposeAsync()
```

<a id="sym-12209"></a>

## DrainChannel

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 233 · method

```
DrainChannel(Channel<T> channel)
```

AST · строки 233–241

```
235 Объявляет — List<T> items = [];
236 Цикл с условием — while (channel.Reader.TryRead(out T? item))
238   Вызывает items.Add(item)
240 Возвращает items
```

<a id="sym-12210"></a>

## DrainAllEvents

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 243 · method

```
DrainAllEvents(FakeLogRpcClient rpc)
```

AST · строки 243–246

```
245 Возвращает [.. DrainChannel(rpc.CreateLogEventsChannel).SelectMany(r => r.Events)]
```

<a id="sym-12211"></a>

## FinalFlushSetsCompleteFlagAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 251 · method

```
FinalFlushSetsCompleteFlagAsync()
```

AST · строки 251–268

```
253 Объявляет — await using FakeHordeClient hordeClient = new();
254 Объявляет — LogId logId = default;
256 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
258   Цикл — for (int idx = 0; idx < 10; idx++)
260     Вызывает logger.LogInformation("Line {Number}", idx)
264 Объявляет — List<RpcUpdateLogRequest> requests = DrainChannel(hordeClient.LogRpc.UpdateLogChannel);
265 Вызывает Assert.IsTrue(requests.Count >= 1)
266 Вызывает Assert.IsTrue(requests[^1].Complete)
267 Вызывает Assert.AreEqual(10, requests[^1].LineCount)
```

<a id="sym-12212"></a>

## SmallDataPreservedOnDisposeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 271 · method

```
SmallDataPreservedOnDisposeAsync()
```

AST · строки 271–299

```
273 Объявляет — await using FakeHordeClient hordeClient = new();
274 Объявляет — LogId logId = default;
276 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
278   Вызывает logger.LogInformation("Single line")
281 Объявляет — List<RpcUpdateLogRequest> requests = DrainChannel(hordeClient.LogRpc.UpdateLogChannel);
282 Вызывает Assert.AreEqual(1, requests.Count)
283 Вызывает Assert.IsTrue(requests[0].Complete)
286 Объявляет — IStorageNamespace storageNamespace = hordeClient.GetStorageNamespace(logId);
287 Объявляет — LogNode file = await storageNamespace.CreateBlobRef(hordeClient.LogRpc.Logs[logId]).ReadBlobAsync<LogNode>();
288 Объявляет — LogIndexNode index = await file.IndexRef.ReadBlobAsync();
290 Объявляет — List<Utf8String> lines = [];
291 Перебор — foreach (LogChunkRef block in index.PlainTextChunkRefs)
293   Объявляет — LogChunkNode text = await block.Target.ReadBlobAsync();
294   Вызывает lines.AddRange(text.Lines)
297 Вызывает Assert.AreEqual(1, lines.Count)
298 Вызывает Assert.AreEqual(new Utf8String("Single line"), lines[0])
```

<a id="sym-12213"></a>

## SizeBasedFlushTriggersIntermediateUpdateAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 302 · method

```
SizeBasedFlushTriggersIntermediateUpdateAsync()
```

AST · строки 302–324

```
304 Объявляет — await using FakeHordeClient hordeClient = new();
305 Объявляет — LogId logId = default;
307 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
309   Цикл — for (int idx = 0; idx < 10000; idx++)
311     Вызывает logger.LogInformation("This is a sufficiently long line of log output for testing purposes number {Number}", idx)
315 Объявляет — List<RpcUpdateLogRequest> requests = DrainChannel(hordeClient.LogRpc.UpdateLogChannel);
316 Вызывает Assert.IsTrue(requests.Count >= 2)
317 Вызывает Assert.IsTrue(requests.Any(r => !r.Complete))
318 Вызывает Assert.IsTrue(requests[^1].Complete)
320 Цикл — for (int i = 1; i < requests.Count; i++)
322   Вызывает Assert.IsTrue(requests[i].LineCount >= requests[i - 1].LineCount)
```

<a id="sym-12214"></a>

## WarningEventsReportedAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 327 · method

```
WarningEventsReportedAsync()
```

AST · строки 327–343

```
329 Объявляет — await using FakeHordeClient hordeClient = new();
330 Объявляет — LogId logId = default;
332 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
334   Цикл — for (int idx = 0; idx < 5; idx++)
336     Вызывает logger.LogWarning("Warning {Number}", idx)
340 Объявляет — List<RpcCreateLogEventRequest> allEvents = DrainAllEvents(hordeClient.LogRpc);
341 Вызывает Assert.AreEqual(5, allEvents.Count)
342 Вызывает Assert.IsTrue(allEvents.All(e => e.Severity == (int)LogEventSeverity.Warning))
```

<a id="sym-12215"></a>

## ErrorAndCriticalEventsReportedAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 346 · method

```
ErrorAndCriticalEventsReportedAsync()
```

AST · строки 346–366

```
348 Объявляет — await using FakeHordeClient hordeClient = new();
349 Объявляет — LogId logId = default;
351 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
353   Цикл — for (int idx = 0; idx < 3; idx++)
355     Вызывает logger.LogError("Error {Number}", idx)
357   Цикл — for (int idx = 0; idx < 2; idx++)
359     Вызывает logger.LogCritical("Critical {Number}", idx)
363 Объявляет — List<RpcCreateLogEventRequest> allEvents = DrainAllEvents(hordeClient.LogRpc);
364 Вызывает Assert.AreEqual(5, allEvents.Count)
365 Вызывает Assert.IsTrue(allEvents.All(e => e.Severity == (int)LogEventSeverity.Error))
```

<a id="sym-12216"></a>

## WarningCapEnforcedAt200Async

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 369 · method

```
WarningCapEnforcedAt200Async()
```

AST · строки 369–369

```
369 Результат выражения — VerifyEventCapAt200Async(LogLevel.Warning)
```

<a id="sym-12217"></a>

## ErrorCapEnforcedAt200Async

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 372 · method

```
ErrorCapEnforcedAt200Async()
```

AST · строки 372–372

```
372 Результат выражения — VerifyEventCapAt200Async(LogLevel.Error)
```

<a id="sym-12218"></a>

## VerifyEventCapAt200Async

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 374 · method

```
VerifyEventCapAt200Async(LogLevel level)
```

AST · строки 374–389

```
376 Объявляет — await using FakeHordeClient hordeClient = new();
377 Объявляет — LogId logId = default;
379 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
381   Цикл — for (int idx = 0; idx < 250; idx++)
383     Вызывает logger.Log(level, "Message {Number}", idx)
387 Объявляет — List<RpcCreateLogEventRequest> allEvents = DrainAllEvents(hordeClient.LogRpc);
388 Вызывает Assert.AreEqual(200, allEvents.Count)
```

<a id="sym-12219"></a>

## MixedWarningsAndErrorsHaveIndependentCapsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 392 · method

```
MixedWarningsAndErrorsHaveIndependentCapsAsync()
```

AST · строки 392–415

```
394 Объявляет — await using FakeHordeClient hordeClient = new();
395 Объявляет — LogId logId = default;
397 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
399   Цикл — for (int idx = 0; idx < 210; idx++)
401     Вызывает logger.LogWarning("Warning {Number}", idx)
403   Цикл — for (int idx = 0; idx < 210; idx++)
405     Вызывает logger.LogError("Error {Number}", idx)
409 Объявляет — List<RpcCreateLogEventRequest> allEvents = DrainAllEvents(hordeClient.LogRpc);
410 Объявляет — int warningCount = allEvents.Count(e => e.Severity == (int)LogEventSeverity.Warning);
411 Объявляет — int errorCount = allEvents.Count(e => e.Severity == (int)LogEventSeverity.Error);
413 Вызывает Assert.AreEqual(200, warningCount)
414 Вызывает Assert.AreEqual(200, errorCount)
```

<a id="sym-12220"></a>

## InformationLinesDoNotCreateEventsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 418 · method

```
InformationLinesDoNotCreateEventsAsync()
```

AST · строки 418–433

```
420 Объявляет — await using FakeHordeClient hordeClient = new();
421 Объявляет — LogId logId = default;
423 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
425   Цикл — for (int idx = 0; idx < 100; idx++)
427     Вызывает logger.LogInformation("Info {Number}", idx)
431 Объявляет — List<RpcCreateLogEventRequest> allEvents = DrainAllEvents(hordeClient.LogRpc);
432 Вызывает Assert.AreEqual(0, allEvents.Count)
```

<a id="sym-12221"></a>

## StopAsyncIdempotentAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 436 · method

```
StopAsyncIdempotentAsync()
```

AST · строки 436–458

```
438 Объявляет — await using FakeHordeClient hordeClient = new();
439 Объявляет — LogId logId = default;
441 Объявляет — ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance);
443 Цикл — for (int idx = 0; idx < 10; idx++)
445   Вызывает logger.LogInformation("Line {Number}", idx)
449 Операция — await logger.StopAsync()
450 Операция — await logger.StopAsync()
453 Операция — await logger.DisposeAsync()
455 Объявляет — List<RpcUpdateLogRequest> requests = DrainChannel(hordeClient.LogRpc.UpdateLogChannel);
456 Объявляет — int completeCount = requests.Count(r => r.Complete);
457 Вызывает Assert.AreEqual(1, completeCount)
```

<a id="sym-12222"></a>

## StorageRoundTripAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 461 · method

```
StorageRoundTripAsync()
```

AST · строки 461–511

```
463 Объявляет — await using FakeHordeClient hordeClient = new();
464 Объявляет — LogId logId = default;
466 Объявляет — const int Count = 1000;
467 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance))
469   Цикл — for (int idx = 0; idx < Count; idx++)
471     Вызывает logger.LogInformation("Testing {Number}", idx)
476 Объявляет — IStorageNamespace storageNamespace = hordeClient.GetStorageNamespace(logId);
477 Объявляет — LogNode file = await storageNamespace.CreateBlobRef(hordeClient.LogRpc.Logs[logId]).ReadBlobAsync<LogNode>();
480 Объявляет — List<Utf8String> extractedIndexText = [];
481 Объявляет — LogIndexNode index = await file.IndexRef.ReadBlobAsync();
482 Перебор — foreach (LogChunkRef block in index.PlainTextChunkRefs)
484   Объявляет — LogChunkNode text = await block.Target.ReadBlobAsync();
485   Вызывает extractedIndexText.AddRange(text.Lines)
488 Вызывает Assert.AreEqual(Count, extractedIndexText.Count)
489 Цикл — for (int idx = 0; idx < Count; idx++)
491   Вызывает Assert.AreEqual(new Utf8String($"Testing {idx}"), extractedIndexText[idx])
495 Объявляет — List<string> extractedBodyText = [];
496 Перебор — foreach (LogChunkRef blockRef in file.TextChunkRefs)
498   Объявляет — LogChunkNode blockText = await blockRef.Target.ReadBlobAsync();
499   Перебор — foreach (Utf8String line in blockText.Lines)
501     Объявляет — LogEvent logEvent = LogEvent.Read(line.Span);
502     Вызывает extractedBodyText.Add(logEvent.ToString())
506 Вызывает Assert.AreEqual(Count, extractedBodyText.Count)
507 Цикл — for (int idx = 0; idx < Count; idx++)
509   Вызывает Assert.AreEqual($"Testing {idx}", extractedBodyText[idx])
```

<a id="sym-12223"></a>

## TimeBasedFlushTriggersBeforeDisposeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 515 · method

```
TimeBasedFlushTriggersBeforeDisposeAsync()
```

AST · строки 515–531

```
517 Объявляет — await using FakeHordeClient hordeClient = new();
518 Объявляет — LogId logId = default;
520 Объявляет — await using ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance, flushInterval: TimeSpan.FromSeconds(1));
522 Цикл — for (int idx = 0; idx < 10; idx++)
524   Вызывает logger.LogInformation("Line {Number}", idx)
528 Объявляет — using CancellationTokenSource cts = new(TimeSpan.FromSeconds(10));
529 Объявляет — RpcUpdateLogRequest request = await hordeClient.LogRpc.UpdateLogChannel.Reader.ReadAsync(cts.Token);
530 Вызывает Assert.IsFalse(request.Complete)
```

<a id="sym-12224"></a>

## EmptyBufferDoesNotTriggerTimeFlushAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 535 · method

```
EmptyBufferDoesNotTriggerTimeFlushAsync()
```

AST · строки 535–551

```
537 Объявляет — await using FakeHordeClient hordeClient = new();
538 Объявляет — LogId logId = default;
540 Область использования — await using (ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance, flushInterval: TimeSpan.FromSeconds(1)))
543   Операция — await Task.Delay(TimeSpan.FromSeconds(3))
546 Объявляет — List<RpcUpdateLogRequest> requests = DrainChannel(hordeClient.LogRpc.UpdateLogChannel);
550 Вызывает Assert.IsTrue(requests.All(r => r.Complete))
```

<a id="sym-12225"></a>

## MinimumLevelFilteringAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 554 · method

```
MinimumLevelFilteringAsync()
```

AST · строки 554–567

```
556 Объявляет — await using FakeHordeClient hordeClient = new();
557 Объявляет — LogId logId = default;
559 Объявляет — await using ServerLogger logger = new(hordeClient, logId, LogLevel.Warning, NullLogger.Instance);
561 Вызывает Assert.IsFalse(logger.IsEnabled(LogLevel.Trace))
562 Вызывает Assert.IsFalse(logger.IsEnabled(LogLevel.Debug))
563 Вызывает Assert.IsFalse(logger.IsEnabled(LogLevel.Information))
564 Вызывает Assert.IsTrue(logger.IsEnabled(LogLevel.Warning))
565 Вызывает Assert.IsTrue(logger.IsEnabled(LogLevel.Error))
566 Вызывает Assert.IsTrue(logger.IsEnabled(LogLevel.Critical))
```

<a id="sym-12226"></a>

## LogAfterStopDoesNotThrowAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 570 · method

```
LogAfterStopDoesNotThrowAsync()
```

AST · строки 570–583

```
572 Объявляет — await using FakeHordeClient hordeClient = new();
573 Объявляет — LogId logId = default;
575 Объявляет — ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance);
576 Вызывает logger.LogInformation("Before stop")
577 Операция — await logger.StopAsync()
580 Вызывает logger.LogInformation("After stop")
582 Операция — await logger.DisposeAsync()
```

<a id="sym-12227"></a>

## DisposeAsync_DoesNotThrow_WhenWriterDisposeThrowsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Logs/ServerLoggerTests.cs, строка 586 · method

```
DisposeAsync_DoesNotThrow_WhenWriterDisposeThrowsAsync()
```

AST · строки 586–599

```
588 Объявляет — await using FakeHordeClient hordeClient = new();
589 Записывает в hordeClient.StorageNamespaceDecorator значение ns => new ThrowOnWriterDisposeStorageNamespace(ns)
590 Объявляет — LogId logId = default;
593 Объявляет — ServerLogger logger = new(hordeClient, logId, LogLevel.Information, NullLogger.Instance);
594 Вызывает logger.LogInformation("Line before dispose")
598 Операция — await logger.DisposeAsync()
```

<a id="sym-12228"></a>

## TestableOidcTokenClient

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 16 · method

```
TestableOidcTokenClient( string name, ITokenStore tokenStore, Func<string, TokenRefreshResult> refreshHandler, bool asyncGated = false)
```

Границы Ctags с фрагментами · строки 16–70

```
23 Объявляет — private readonly TaskCompletionSource? _enteredRefresh = asyncGated ? new() : null;
24 Объявляет — private readonly TaskCompletionSource? _proceedWithRefresh = asyncGated ? new() : null;
25 Объявляет — private readonly SemaphoreSlim _testLock = new(1, 1);
26 Объявляет — public int RefreshCallCount
26 Фрагмент с неоднозначным синтаксисом — get
26 Операция — ;
26 Объявляет — private set;
29 Объявляет — public Task EnteredRefreshTask => _enteredRefresh?.Task ?? Task.CompletedTask;
32 Вложенное определение — public void AllowRefreshToComplete() => _proceedWithRefresh?.TrySetResult();
34 Вложенное определение — public void Dispose() => _testLock.Dispose();
36 Вложенное определение — protected override async Task<TokenRefreshResult> DoRefreshAsync(
51 Вложенное определение — protected override async Task<IDisposable> AcquireRefreshLockAsync(CancellationToken cancellationToken)
57 Вложенное определение — private sealed class SemaphoreReleaser(SemaphoreSlim s) : IDisposable
62 Вложенное определение — internal static ProviderInfo CreateDummyProviderInfo() => new()
```

<a id="sym-12229"></a>

## SuccessResult

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 77 · method

```
SuccessResult(string accessToken = "newAccess", string refreshToken = "newRefresh")
```

AST · строки 77–80

```
77 Результат выражения — new(IsError: false, Error: null, ErrorDescription: null, AccessToken: accessToken, RefreshToken: refreshToken, AccessTokenExpiration: DateTimeOffset.UtcNow.AddHours(1))
```

<a id="sym-12230"></a>

## InvalidGrantResult

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 82 · method

```
InvalidGrantResult(string description = "Token expired")
```

AST · строки 82–84

```
82 Результат выражения — new(IsError: true, Error: "invalid_grant", ErrorDescription: description, AccessToken: null, RefreshToken: null, AccessTokenExpiration: default)
```

<a id="sym-12231"></a>

## CreateClient

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 86 · method

```
CreateClient( string initialToken, Func<string, TokenRefreshResult> refreshHandler, bool asyncGated = false)
```

AST · строки 86–92

```
89 Объявляет — InMemoryTokenStore store = new();
90 Вызывает store.AddRefreshToken(Provider, initialToken)
91 Возвращает (store, new TestableOidcTokenClient(Provider, store, refreshHandler, asyncGated))
```

<a id="sym-12232"></a>

## RefreshToken_InvalidGrant_ReadsStoreAndRetriesAsync

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 99 · method

```
RefreshToken_InvalidGrant_ReadsStoreAndRetriesAsync()
```

AST · строки 99–121

```
101 Объявляет — using InMemoryTokenStore store = new();
102 Вызывает store.AddRefreshToken(Provider, "tokenA")
103 Объявляет — using TestableOidcTokenClient client = new(Provider, store, refreshToken => { if (refreshToken == "tokenA") { store.AddRefreshToken(Provider, "tokenB"); // simulate another process rotating the token return InvalidGrantResult("Token has been rotated"); } return SuccessResult("newAccess", "tokenC"); });
113 Объявляет — IOidcTokenInfo? result = await client.TryGetAccessTokenAsync(CancellationToken.None);
115 Вызывает Assert.IsNotNull(result)
116 Вызывает Assert.AreEqual("newAccess", result!.AccessToken)
117 Вызывает Assert.IsTrue(store.TryGetRefreshToken(Provider, out string? storedToken))
118 Вызывает Assert.AreEqual("tokenC", storedToken)
119 Вызывает Assert.AreEqual(2, client.RefreshCallCount)
```

<a id="sym-12233"></a>

## RefreshToken_InvalidGrant_NoFreshToken_ReturnsNullAsync

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 128 · method

```
RefreshToken_InvalidGrant_NoFreshToken_ReturnsNullAsync()
```

AST · строки 128–138

```
130 Записывает в (InMemoryTokenStore store, TestableOidcTokenClient client) значение CreateClient("tokenA", _ => InvalidGrantResult())
131 Область использования — using (store)
133   Объявляет — IOidcTokenInfo? result = await client.TryGetAccessTokenAsync(CancellationToken.None);
135   Вызывает Assert.IsNull(result)
136   Вызывает Assert.AreEqual(1, client.RefreshCallCount)
```

<a id="sym-12234"></a>

## RefreshToken_ValidRefresh_SucceedsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 144 · method

```
RefreshToken_ValidRefresh_SucceedsAsync()
```

AST · строки 144–157

```
146 Записывает в (InMemoryTokenStore store, TestableOidcTokenClient client) значение CreateClient("tokenA", _ => SuccessResult("access1", "tokenB"))
147 Область использования — using (store)
149   Объявляет — IOidcTokenInfo? result = await client.TryGetAccessTokenAsync(CancellationToken.None);
151   Вызывает Assert.IsNotNull(result)
152   Вызывает Assert.AreEqual("access1", result!.AccessToken)
153   Вызывает Assert.IsTrue(store.TryGetRefreshToken(Provider, out string? storedToken))
154   Вызывает Assert.AreEqual("tokenB", storedToken)
155   Вызывает Assert.AreEqual(1, client.RefreshCallCount)
```

<a id="sym-12235"></a>

## RefreshToken_AlwaysReadsFromStoreFreshAsync

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 164 · method

```
RefreshToken_AlwaysReadsFromStoreFreshAsync()
```

AST · строки 164–184

```
166 Записывает в (InMemoryTokenStore store, TestableOidcTokenClient client) значение CreateClient("tokenA", refreshToken => { if (refreshToken == "tokenA") { return InvalidGrantResult("Stale"); } return SuccessResult("freshAccess", "tokenC"); })
174 Область использования — using (store)
177   Вызывает store.AddRefreshToken(Provider, "tokenB")
179   Объявляет — IOidcTokenInfo? result = await client.TryGetAccessTokenAsync(CancellationToken.None);
181   Вызывает Assert.IsNotNull(result)
182   Вызывает Assert.AreEqual("freshAccess", result!.AccessToken)
```

<a id="sym-12236"></a>

## RefreshToken_ConcurrentCalls_SerializedAsync

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 190 · method

```
RefreshToken_ConcurrentCalls_SerializedAsync()
```

AST · строки 190–224

```
192 Объявляет — int concurrentCount = 0;
193 Объявляет — int maxConcurrent = 0;
195 Объявляет — using InMemoryTokenStore store = new();
196 Вызывает store.AddRefreshToken(Provider, "tokenA")
197 Объявляет — using TestableOidcTokenClient client = new(Provider, store, refreshToken => { int current = Interlocked.Increment(ref concurrentCount); int snapshot; do { snapshot = Volatile.Read(ref maxConcurrent); } while (current > snapshot && Interlocked.CompareExchange(ref maxConcurrent, current, snapshot) != snapshot); Thread.Sleep(50); // small delay to increase chance of overlap detection Interlocked.Decrement(ref concurrentCount); string newToken = $"token_{Guid.NewGuid():N}"; store.AddRefreshToken(Provider, newToken); return SuccessResult($"access_{refreshToken}", newToken); });
215 Объявляет — Task<IOidcTokenInfo?> task1 = client.TryGetAccessTokenAsync(CancellationToken.None);
216 Объявляет — Task<IOidcTokenInfo?> task2 = client.TryGetAccessTokenAsync(CancellationToken.None);
218 Объявляет — IOidcTokenInfo?[] results = await Task.WhenAll(task1, task2);
220 Вызывает Assert.IsNotNull(results[0])
221 Вызывает Assert.IsNotNull(results[1])
222 Вызывает Assert.AreEqual(1, maxConcurrent, "Refresh calls should have been serialized by the lock")
```

<a id="sym-12237"></a>

## RefreshToken_ExternalCancellationDuringRefresh_StillPersistsTokenAsync

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 232 · method

```
RefreshToken_ExternalCancellationDuringRefresh_StillPersistsTokenAsync()
```

AST · строки 232–252

```
234 Объявляет — using CancellationTokenSource externalCts = new();
235 Записывает в (InMemoryTokenStore store, TestableOidcTokenClient client) значение CreateClient("tokenA", _ => SuccessResult("newAccess", "tokenB"), asyncGated: true)
237 Область использования — using (store)
239   Объявляет — Task<IOidcTokenInfo?> refreshTask = client.TryGetAccessTokenAsync(externalCts.Token);
240   Операция — await client.EnteredRefreshTask
243   Операция — await externalCts.CancelAsync()
244   Вызывает client.AllowRefreshToComplete()
246   Объявляет — IOidcTokenInfo? result = await refreshTask;
248   Вызывает Assert.IsNotNull(result)
249   Вызывает Assert.IsTrue(store.TryGetRefreshToken(Provider, out string? storedToken))
250   Вызывает Assert.AreEqual("tokenB", storedToken, "New token must be persisted even when external cancellation fires")
```

<a id="sym-12238"></a>

## RefreshToken_CancelledBeforeRefresh_DoesNotCallRefreshAsync

Source/Programs/Shared/EpicGames.Horde.Tests/OidcTokenRefreshTests.cs, строка 259 · method

```
RefreshToken_CancelledBeforeRefresh_DoesNotCallRefreshAsync()
```

AST · строки 259–275

```
261 Записывает в (InMemoryTokenStore store, TestableOidcTokenClient client) значение CreateClient("tokenA", _ => SuccessResult())
263 Область использования — using (store)
265   Объявляет — using CancellationTokenSource cts = new();
266   Операция — await cts.CancelAsync()
268   Операция — await Assert.ThrowsExactlyAsync<TaskCanceledException>( () => client.TryGetAccessTokenAsync(cts.Token))
271   Вызывает Assert.AreEqual(0, client.RefreshCallCount)
272   Вызывает Assert.IsTrue(store.TryGetRefreshToken(Provider, out string? token))
273   Вызывает Assert.AreEqual("tokenA", token, "Original token must remain on disk")
```

<a id="sym-12239"></a>

## Resources

Source/Programs/Shared/EpicGames.Horde.Tests/Properties/Resources.Designer.cs, строка 32 · method

```
Resources()
```

Границы Ctags · строки 32–33

```
32 Пустое тело функции.
```

<a id="sym-12240"></a>

## TempDir

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BackendTests.cs, строка 25 · method

```
TempDir(string name)
```

Границы Ctags · строки 25–30

```
27 Записывает в _cacheDir значение new DirectoryReference(name)
28 Вызывает DirectoryReference.CreateDirectory(_cacheDir)
29 Вызывает FileUtils.ForceDeleteDirectoryContents(_cacheDir)
```

<a id="sym-12241"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BackendTests.cs, строка 32 · method

```
Dispose()
```

AST · строки 32–36

```
34 Вызывает FileUtils.ForceDeleteDirectoryContents(_cacheDir)
35 Вызывает DirectoryReference.Delete(_cacheDir)
```

<a id="sym-12242"></a>

## TestMemoryBackendAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BackendTests.cs, строка 40 · method

```
TestMemoryBackendAsync()
```

AST · строки 40–44

```
42 Объявляет — MemoryStorageBackend backend = new();
43 Операция — await TestBackendAsync(backend)
```

<a id="sym-12243"></a>

## TestFileBackendAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BackendTests.cs, строка 47 · method

```
TestFileBackendAsync()
```

AST · строки 47–55

```
49 Область использования — using (TempDir tempDir = new("Cache-" + DateTime.UtcNow.Ticks))
51   Объявляет — using MemoryMappedFileCache memoryMappedFileCache = new();
52   Объявляет — FileStorageBackend backend = new(tempDir.Location, memoryMappedFileCache, NullLogger.Instance);
53   Операция — await TestBackendAsync(backend)
```

<a id="sym-12244"></a>

## TestFileBackendFileMappingAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BackendTests.cs, строка 58 · method

```
TestFileBackendFileMappingAsync()
```

AST · строки 58–79

```
60 Область использования — using (TempDir tempDir = new("Cache-" + DateTime.UtcNow.Ticks))
62   Объявляет — using MemoryMappedFileCache memoryMappedFileCache = new();
63   Объявляет — FileStorageBackend backend = new(tempDir.Location, memoryMappedFileCache, NullLogger.Instance);
64   Объявляет — BlobLocator path = await backend.WriteBytesAsync(Encoding.UTF8.GetBytes("hello world"), []);
66   Область использования — using (IReadOnlyMemoryOwner<byte> handle = await backend.ReadBlobAsync(path, 0, null))
68     Вызывает Assert.AreEqual("hello world", Encoding.UTF8.GetString(handle.Memory.Span))
70   Область использования — using (IReadOnlyMemoryOwner<byte> handle = await backend.ReadBlobAsync(path, 0, 5))
72     Вызывает Assert.AreEqual("hello", Encoding.UTF8.GetString(handle.Memory.Span))
74   Область использования — using (IReadOnlyMemoryOwner<byte> handle = await backend.ReadBlobAsync(path, 4, 3))
76     Вызывает Assert.AreEqual("o w", Encoding.UTF8.GetString(handle.Memory.Span))
```

<a id="sym-12245"></a>

## TestCacheBackendAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BackendTests.cs, строка 82 · method

```
TestCacheBackendAsync()
```

AST · строки 82–132

```
84 Область использования — using (TempDir tempDir = new("Cache-" + DateTime.UtcNow.Ticks))
86   Объявляет — using StorageBackendCache cache = new(tempDir.Location, 12, NullLogger.Instance);
88   Объявляет — MemoryStorageBackend memoryBackend = new();
89   Объявляет — IStorageBackend cacheBackend = cache.CreateWrapper("", memoryBackend);
91   Операция — await TestBackendAsync(cacheBackend)
93   Вызывает Assert.AreEqual(1, cache.Items.Count())
94   Объявляет — byte[] value = await cacheBackend.ReadBytesAsync(cache.GetLocators().First());
95   Вызывает Assert.IsTrue(value.SequenceEqual(Encoding.UTF8.GetBytes("item 2")))
97   Объявляет — byte[] data3 = Encoding.UTF8.GetBytes("3");
98   Объявляет — BlobLocator path3 = await cacheBackend.WriteBytesAsync(data3, []);
99   Операция — await cacheBackend.ReadBytesAsync(path3)
101   Объявляет — byte[] data4 = Encoding.UTF8.GetBytes("4");
102   Объявляет — BlobLocator path4 = await cacheBackend.WriteBytesAsync(data4, []);
103   Операция — await cacheBackend.ReadBytesAsync(path4)
105   Объявляет — byte[] data5 = Encoding.UTF8.GetBytes("5");
106   Объявляет — BlobLocator path5 = await cacheBackend.WriteBytesAsync(data5, []);
107   Операция — await cacheBackend.ReadBytesAsync(path5)
109   Объявляет — HashSet<BlobLocator> paths = [.. cache.GetLocators()];
110   Вызывает Assert.AreEqual(4, paths.Count)
111   Вызывает Assert.IsTrue(paths.Contains(path3))
112   Вызывает Assert.IsTrue(paths.Contains(path4))
113   Вызывает Assert.IsTrue(paths.Contains(path5))
115   Объявляет — byte[] data6 = Encoding.UTF8.GetBytes("12345678901");
116   Объявляет — BlobLocator path6 = await cacheBackend.WriteBytesAsync(data6, []);
117   Операция — await cacheBackend.ReadBytesAsync(path6)
119   Записывает в paths значение [.. cache.GetLocators()]
120   Вызывает Assert.AreEqual(2, paths.Count)
121   Вызывает Assert.IsTrue(paths.Contains(path5))
122   Вызывает Assert.IsTrue(paths.Contains(path6))
124   Операция — await cacheBackend.ReadBytesAsync(path3)
125   Операция — await cacheBackend.ReadBytesAsync(path4)
127   Записывает в paths значение [.. cache.GetLocators()]
128   Вызывает Assert.AreEqual(2, paths.Count)
129   Вызывает Assert.IsTrue(paths.Contains(path3))
130   Вызывает Assert.IsTrue(paths.Contains(path4))
```

<a id="sym-12246"></a>

## TestBackendAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BackendTests.cs, строка 134 · method

```
TestBackendAsync(IStorageBackend backend)
```

AST · строки 134–147

```
136 Объявляет — byte[] data1 = Encoding.UTF8.GetBytes("hello world");
137 Объявляет — byte[] data2 = Encoding.UTF8.GetBytes("item 2");
139 Объявляет — BlobLocator path1 = await backend.WriteBytesAsync(data1, []);
140 Объявляет — byte[] outputData1 = await backend.ReadBytesAsync(path1);
142 Объявляет — BlobLocator path2 = await backend.WriteBytesAsync(data2, []);
143 Объявляет — byte[] outputData2 = await backend.ReadBytesAsync(path2);
145 Вызывает Assert.IsTrue(data1.SequenceEqual(outputData1))
146 Вызывает Assert.IsTrue(data2.SequenceEqual(outputData2))
```

<a id="sym-12247"></a>

## DummyHandle

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BlobDataTests.cs, строка 22 · method

```
DummyHandle(string locator)
```

AST файла · строки 22–22

```
22 Результат выражения — _locator = new BlobLocator(new Utf8String(locator))
```

<a id="sym-12248"></a>

## FlushAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BlobDataTests.cs, строка 23 · method

```
FlushAsync(CancellationToken cancellationToken = default)
```

AST · строки 23–23

```
23 Результат выражения — default
```

<a id="sym-12249"></a>

## ReadBlobDataAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BlobDataTests.cs, строка 24 · method

```
ReadBlobDataAsync(CancellationToken cancellationToken = default)
```

AST · строки 24–24

```
24 Результат выражения — throw new NotImplementedException()
```

<a id="sym-12250"></a>

## TryGetLocator

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BlobDataTests.cs, строка 26 · method

```
TryGetLocator(out BlobLocator locator)
```

AST · строки 26–30

```
28 Записывает в locator значение _locator
29 Возвращает true
```

<a id="sym-12251"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BlobDataTests.cs, строка 33 · method

```
GetHashCode()
```

AST · строки 33–33

```
33 Результат выражения — _locator.GetHashCode()
```

<a id="sym-12252"></a>

## HeaderSerialization

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BlobDataTests.cs, строка 37 · method

```
HeaderSerialization()
```

AST · строки 37–57

```
39 Объявляет — List<IBlobRef> refs = [new DummyHandle("hello"), new DummyHandle("world")];
41 Объявляет — using BlobData blobData = new(new BlobType(Guid.NewGuid(), 4), new byte[] { 1, 2, 3 }, refs);
43 Объявляет — byte[] data = EncodedBlobData.Create(blobData);
44 Объявляет — EncodedBlobData packet = new(data);
45 Вызывает Assert.AreEqual(49, data.Length)
47 Вызывает Assert.AreEqual(blobData.Type.Guid, packet.Type.Guid)
48 Вызывает Assert.AreEqual(blobData.Type.Version, packet.Type.Version)
49 Вызывает Assert.AreEqual(blobData.Imports.Count, packet.Imports.Count)
51 Цикл — for (int idx = 0; idx < packet.Imports.Count; idx++)
53   Объявляет — string locator = blobData.Imports[idx].GetLocator().ToString();
54   Объявляет — string encoded = packet.Imports[idx].ToString();
55   Вызывает Assert.AreEqual(locator, encoded)
```

<a id="sym-12253"></a>

## TestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BlobPipelineTests.cs, строка 21 · method

```
TestAsync()
```

AST · строки 21–46

```
23 Объявляет — BundleStorageNamespace client = BundleStorageNamespace.CreateInMemory(NullLogger.Instance);
25 Объявляет — List<IHashedBlobRef> handles = [];
26 Область использования — await using (IBlobWriter writer = client.CreateBlobWriter())
28   Цикл — for (int idx = 0; idx < 4000; idx++)
30     Вызывает writer.WriteInt32(idx)
31     Вызывает handles.Add(await writer.CompleteAsync(s_blobType))
35 Область использования — await using (BlobPipeline<IoHash> pipeline = new())
37   Перебор — foreach (IHashedBlobRef blobRef in handles)
39     Вызывает pipeline.Add(new BlobRequest<IoHash>(blobRef, blobRef.Hash))
41   Вызывает pipeline.FinishAdding()
43   Объявляет — List<BlobResponse<IoHash>> responses = await pipeline.ReadAllAsync().ToListAsync();
44   Вызывает Assert.AreEqual(handles.Count, responses.Count)
```

<a id="sym-12254"></a>

## CreateBundlesManuallyV1Async

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 29 · method

```
CreateBundlesManuallyV1Async()
```

AST · строки 29–34

```
31 Объявляет — byte[] a = CreateBundleManually();
32 Объявляет — byte[] b = await CreateBundleNormalAsync();
33 Вызывает Assert.IsTrue(a.SequenceEqual(b))
```

<a id="sym-12255"></a>

## TextNode

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 41 · method

```
TextNode(string text)
```

AST файла · строки 41–41

```
41 Результат выражения — Text = text
```

<a id="sym-12256"></a>

## Read

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 48 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 48–52

```
50 Объявляет — string text = reader.ReadString();
51 Возвращает new TextNode(text)
```

<a id="sym-12257"></a>

## Write

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 54 · method

```
Write(IBlobWriter writer, TextNode value, BlobSerializerOptions options)
```

AST · строки 54–58

```
56 Вызывает writer.WriteString(value.Text)
57 Возвращает BlobType
```

<a id="sym-12258"></a>

## CreateBundleNormalAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 61 · method

```
CreateBundleNormalAsync()
```

AST · строки 61–73

```
63 Объявляет — MemoryStorageBackend memoryStore = new();
64 Объявляет — BundleStorageNamespace store = new(memoryStore, BundleCache.None, new BundleOptions { MaxVersion = BundleVersion.ImportHashes, CompressionFormat = BundleCompressionFormat.None }, NullLogger.Instance);
65 Объявляет — await using IBlobWriter writer = store.CreateBlobWriter();
67 Объявляет — TextNode node = new("Hello world");
68 Объявляет — IHashedBlobRef<TextNode> handle = await writer.WriteBlobAsync(node);
69 Операция — await writer.FlushAsync()
71 Объявляет — using IReadOnlyMemoryOwner<byte> owner = await memoryStore.ReadBlobAsync(handle.GetLocator().BaseLocator, 0, null);
72 Возвращает owner.Memory.ToArray()
```

<a id="sym-12259"></a>

## CreateBundleManually

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 75 · method

```
CreateBundleManually()
```

AST · строки 75–93

```
77 Объявляет — ArrayMemoryWriter payloadWriter = new(200);
78 Вызывает payloadWriter.WriteString("Hello world")
79 Объявляет — byte[] payload = payloadWriter.WrittenMemory.ToArray();
81 Объявляет — List<BlobType> types = [new BlobType("{F63606D4-4061-5DBB-446F-55A69E22654F}", 1)];
83 Объявляет — List<BundleExport> exports = [new BundleExport(0, 0, 0, payload.Length, [])];
85 Объявляет — List<BundlePacket> packets = [new BundlePacket(BundleCompressionFormat.None, 0, payload.Length, payload.Length)];
87 Объявляет — BundleHeader header = new([.. types], [], [.. exports], [.. packets]);
89 Объявляет — ReadOnlySequenceBuilder<byte> builder = new();
90 Вызывает header.AppendTo(builder)
91 Вызывает builder.Append(payload)
92 Возвращает builder.Construct().ToArray()
```

<a id="sym-12260"></a>

## TestTreeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 96 · method

```
TestTreeAsync()
```

AST · строки 96–107

```
98 Объявляет — MemoryStorageBackend blobStore = new();
100 Объявляет — BundleOptions bundleOptions = new() { MaxBlobSize = 1024 * 1024 };
101 Объявляет — BundleStorageNamespace bundleStore = new(blobStore, BundleCache.None, bundleOptions, NullLogger.Instance);
103 Операция — await TestTreeAsync(bundleStore)
105 Вызывает Assert.AreEqual(1, blobStore.Blobs.Count)
106 Вызывает Assert.AreEqual(1, blobStore.Refs.Count)
```

<a id="sym-12261"></a>

## TestTreeSeparateBlobsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 110 · method

```
TestTreeSeparateBlobsAsync()
```

AST · строки 110–121

```
112 Объявляет — MemoryStorageBackend blobStore = new();
114 Объявляет — BundleOptions bundleOptions = new() { MaxBlobSize = 1 };
115 Объявляет — BundleStorageNamespace bundleStore = new(blobStore, BundleCache.None, bundleOptions, NullLogger.Instance);
117 Операция — await TestTreeAsync(bundleStore)
119 Вызывает Assert.AreEqual(5, blobStore.Blobs.Count)
120 Вызывает Assert.AreEqual(1, blobStore.Refs.Count)
```

<a id="sym-12262"></a>

## SimpleNode

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 131 · method

```
SimpleNode(ReadOnlySequence<byte> data, IReadOnlyList<IHashedBlobRef<SimpleNode>> refs)
```

Границы Ctags · строки 131–135

```
133 Записывает в Data значение data
134 Записывает в Refs значение refs
```

<a id="sym-12263"></a>

## Read

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 140 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 140–145

```
142 Объявляет — ReadOnlyMemory<byte> data = reader.ReadVariableLengthBytes();
143 Объявляет — IReadOnlyList<IHashedBlobRef<SimpleNode>> refs = reader.ReadVariableLengthArray(() => reader.ReadBlobRef<SimpleNode>());
144 Возвращает new SimpleNode(new ReadOnlySequence<byte>(data), refs)
```

<a id="sym-12264"></a>

## Write

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 147 · method

```
Write(IBlobWriter writer, SimpleNode value, BlobSerializerOptions options)
```

AST · строки 147–152

```
149 Вызывает writer.WriteVariableLengthBytes(value.Data)
150 Вызывает writer.WriteVariableLengthArray(value.Refs, x => writer.WriteBlobRef(x))
151 Возвращает SimpleNode.BlobType
```

<a id="sym-12265"></a>

## TestTreeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 155 · method

```
TestTreeAsync(BundleStorageNamespace store)
```

AST · строки 155–181

```
159 Объявляет — await using IBlobWriter writer = store.CreateBlobWriter("test");
161 Объявляет — SimpleNode node1 = new(new ReadOnlySequence<byte>([1]), []);
162 Объявляет — SimpleNode node2 = new(new ReadOnlySequence<byte>([2]), [await writer.WriteBlobAsync(node1)]);
163 Объявляет — SimpleNode node3 = new(new ReadOnlySequence<byte>([3]), [await writer.WriteBlobAsync(node2)]);
164 Объявляет — SimpleNode node4 = new(new ReadOnlySequence<byte>([4]), []);
166 Объявляет — SimpleNode root = new(new ReadOnlySequence<byte>([5]), [await writer.WriteBlobAsync(node4), await writer.WriteBlobAsync(node3)]);
167 Объявляет — IHashedBlobRef<SimpleNode> rootRef = await writer.WriteBlobAsync(root);
168 Операция — await writer.FlushAsync()
170 Операция — await store.AddRefAsync(new RefName("test"), rootRef)
172 Объявляет — BundleReader reader = new(store, BundleCache.None, NullLogger.Instance);
173 Операция — await CheckTreeAsync(root)
178 Объявляет — SimpleNode root = await store.ReadRefTargetAsync<SimpleNode>(new RefName("test"));
179 Операция — await CheckTreeAsync(root)
```

<a id="sym-12266"></a>

## CheckTreeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 183 · method

```
CheckTreeAsync(SimpleNode root)
```

AST · строки 183–214

```
185 Объявляет — SimpleNode node5 = root;
186 Объявляет — byte[] data5 = node5.Data.ToArray();
187 Вызывает Assert.IsTrue(data5.SequenceEqual(new byte[] { 5 }))
188 Объявляет — IReadOnlyList<IHashedBlobRef<SimpleNode>> refs5 = node5.Refs;
189 Вызывает Assert.AreEqual(2, refs5.Count)
191 Объявляет — SimpleNode node4 = await refs5[0].ReadBlobAsync();
192 Объявляет — byte[] data4 = node4.Data.ToArray();
193 Вызывает Assert.IsTrue(data4.SequenceEqual(new byte[] { 4 }))
194 Объявляет — IReadOnlyList<IHashedBlobRef<SimpleNode>> refs4 = node4.Refs;
195 Вызывает Assert.AreEqual(0, refs4.Count)
197 Объявляет — SimpleNode node3 = await refs5[1].ReadBlobAsync();
198 Объявляет — byte[] data3 = node3.Data.ToArray();
199 Вызывает Assert.IsTrue(data3.SequenceEqual(new byte[] { 3 }))
200 Объявляет — IReadOnlyList<IHashedBlobRef<SimpleNode>> refs3 = node3.Refs;
201 Вызывает Assert.AreEqual(1, refs3.Count)
203 Объявляет — SimpleNode node2 = await refs3[0].ReadBlobAsync();
204 Объявляет — byte[] data2 = node2.Data.ToArray();
205 Вызывает Assert.IsTrue(data2.SequenceEqual(new byte[] { 2 }))
206 Объявляет — IReadOnlyList<IHashedBlobRef<SimpleNode>> refs2 = node2.Refs;
207 Вызывает Assert.AreEqual(1, refs2.Count)
209 Объявляет — SimpleNode node1 = await refs2[0].ReadBlobAsync();
210 Объявляет — byte[] data1 = node1.Data.ToArray();
211 Вызывает Assert.IsTrue(data1.SequenceEqual(new byte[] { 1 }))
212 Объявляет — IReadOnlyList<IHashedBlobRef<SimpleNode>> refs1 = node1.Refs;
213 Вызывает Assert.AreEqual(0, refs1.Count)
```

<a id="sym-12267"></a>

## SimpleNodeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 217 · method

```
SimpleNodeAsync()
```

AST · строки 217–233

```
219 Объявляет — KeyValueStorageNamespace store = KeyValueStorageNamespace.CreateInMemory();
221 Объявляет — RefName refName = new("test");
223 Объявляет — IHashedBlobRef<SimpleNode> inputRef;
224 Область использования — await using (IBlobWriter writer = store.CreateBlobWriter(refName))
226   Записывает в inputRef значение await writer.WriteBlobAsync(new SimpleNode(new ReadOnlySequence<byte>([(byte)123]), []))
228 Операция — await store.AddRefAsync(refName, inputRef)
230 Объявляет — SimpleNode node = await store.ReadRefTargetAsync<SimpleNode>(refName);
232 Вызывает Assert.AreEqual(123, node.Data.FirstSpan[0])
```

<a id="sym-12268"></a>

## DirectoryNodesAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 236 · method

```
DirectoryNodesAsync()
```

AST · строки 236–266

```
238 Объявляет — KeyValueStorageNamespace store = KeyValueStorageNamespace.CreateInMemory();
242 Область использования — await using (IBlobWriter writer = store.CreateBlobWriter(new RefName("test")))
244   Объявляет — DirectoryNode world = new();
245   Объявляет — IHashedBlobRef<DirectoryNode> worldRef = await writer.WriteBlobAsync(world);
247   Объявляет — DirectoryNode hello = new();
248   Вызывает hello.AddDirectory(new DirectoryEntry("world", 0, worldRef))
249   Объявляет — IHashedBlobRef<DirectoryNode> helloRef = await writer.WriteBlobAsync(hello);
251   Объявляет — DirectoryNode root = new(DirectoryFlags.None);
252   Вызывает root.AddDirectory(new DirectoryEntry("hello", 0, helloRef))
253   Объявляет — IHashedBlobRef<DirectoryNode> rootRef = await writer.WriteBlobAsync(root);
255   Операция — await writer.FlushAsync()
257   Операция — await store.AddRefAsync(new RefName("test"), rootRef)
263 Объявляет — DirectoryNode root = await store.ReadRefTargetAsync<DirectoryNode>(new RefName("test"));
264 Операция — await CheckDirectoryTreeAsync(root)
```

<a id="sym-12269"></a>

## CheckDirectoryTreeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 268 · method

```
CheckDirectoryTreeAsync(DirectoryNode root)
```

AST · строки 268–279

```
270 Вызывает Assert.AreEqual(1, root.Directories.Count)
271 Вызывает Assert.AreEqual("hello", root.Directories.First().Name)
273 Объявляет — DirectoryNode hello = await root.Directories.First().Handle.ReadBlobAsync();
274 Вызывает Assert.AreEqual(1, hello.Directories.Count)
275 Вызывает Assert.AreEqual("world", hello.Directories.First().Name)
277 Объявляет — DirectoryNode world = await hello.Directories.First().Handle.ReadBlobAsync();
278 Вызывает Assert.AreEqual(0, world.Directories.Count)
```

<a id="sym-12270"></a>

## FileNodesAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 282 · method

```
FileNodesAsync()
```

AST · строки 282–311

```
284 Объявляет — using IMemoryCache cache = new MemoryCache(new MemoryCacheOptions());
285 Объявляет — BundleStorageNamespace store = BundleStorageNamespace.CreateInMemory(NullLogger.Instance);
286 Объявляет — BundleReader reader = new(store, BundleCache.None, NullLogger.Instance);
290 Объявляет — await using IBlobWriter writer = store.CreateBlobWriter();
292 Объявляет — using ChunkedDataWriter fileWriter = new(writer, new ChunkingOptions());
293 Объявляет — ChunkedData fileHandle = await fileWriter.CreateAsync(Encoding.UTF8.GetBytes("world"), CancellationToken.None);
295 Объявляет — List<FileUpdate> fileUpdates = [new FileUpdate("hello/world", FileEntryFlags.None, fileWriter.Length, fileHandle)];
297 Объявляет — DirectoryNode root = new();
298 Операция — await root.UpdateAsync(fileUpdates, writer)
300 Объявляет — IHashedBlobRef<DirectoryNode> rootRef = await writer.WriteBlobAsync(root);
301 Операция — await store.AddRefAsync(new RefName("test"), rootRef)
303 Операция — await CheckFileTreeAsync(root)
308 Объявляет — DirectoryNode root = await store.ReadRefTargetAsync<DirectoryNode>(new RefName("test"));
309 Операция — await CheckFileTreeAsync(root)
```

<a id="sym-12271"></a>

## CheckFileTreeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 313 · method

```
CheckFileTreeAsync(DirectoryNode root)
```

AST · строки 313–327

```
315 Вызывает Assert.AreEqual(1, root.Directories.Count)
316 Вызывает Assert.AreEqual("hello", root.Directories.First().Name)
318 Объявляет — DirectoryNode hello = await root.Directories.First().Handle.ReadBlobAsync();
319 Вызывает Assert.AreEqual(0, hello.Directories.Count)
320 Вызывает Assert.AreEqual(1, hello.Files.Count)
321 Вызывает Assert.AreEqual("world", hello.Files.First().Name)
323 Объявляет — ChunkedDataNode world = await hello.Files.First().Target.ReadBlobAsync();
325 Объявляет — byte[] worldData = await GetFileDataAsync(world);
326 Вызывает Assert.IsTrue(worldData.SequenceEqual(Encoding.UTF8.GetBytes("world")))
```

<a id="sym-12272"></a>

## StreamTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 330 · method

```
StreamTestAsync()
```

AST · строки 330–367

```
332 Объявляет — BundleOptions bundleOptions = new() { MaxBlobSize = 1024 };
333 Объявляет — BundleStorageNamespace store = BundleStorageNamespace.CreateInMemory(bundleOptions, NullLogger.Instance);
335 Объявляет — const int Length = 4096;
337 Объявляет — byte[] chunk = new byte[Length];
338 Вызывает new Random(0).NextBytes(chunk)
341 Объявляет — ChunkedDataNodeRef nodeRef;
343 Объявляет — await using IBlobWriter writer = store.CreateBlobWriter();
345 Объявляет — ChunkingOptions options = new();
346 Записывает в options.LeafOptions значение new LeafChunkedDataNodeOptions(128, 256, 64 * 1024)
348 Объявляет — using ChunkedDataWriter fileWriter = new(writer, options);
349 Цикл — for (int idx = 0; idx < chunk.Length / 16; idx++)
351   Операция — await fileWriter.AppendAsync(chunk.AsMemory(idx * 16, 16), CancellationToken.None)
354 Записывает в nodeRef значение (await fileWriter.FlushAsync(CancellationToken.None)).Root
359 Объявляет — ChunkedDataNode newRoot = await nodeRef.ReadBlobAsync();
361 Объявляет — using MemoryStream stream = new();
362 Операция — await newRoot.CopyToStreamAsync(stream)
364 Объявляет — byte[] output = stream.ToArray();
365 Вызывает Assert.IsTrue(chunk.SequenceEqual(output))
```

<a id="sym-12273"></a>

## LargeFileTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 370 · method

```
LargeFileTestAsync()
```

AST · строки 370–422

```
372 Объявляет — BundleOptions bundleOptions = new() { MaxBlobSize = 1024 };
373 Объявляет — BundleStorageNamespace store = BundleStorageNamespace.CreateInMemory(bundleOptions, NullLogger.Instance);
375 Объявляет — const int Length = 1024;
376 Объявляет — const int Copies = 4096;
378 Объявляет — byte[] chunk = new byte[Length];
379 Вызывает new Random(0).NextBytes(chunk)
381 Объявляет — byte[] data = new byte[chunk.Length * Copies];
382 Цикл — for (int idx = 0; idx < Copies; idx++)
384   Вызывает chunk.CopyTo(data.AsSpan(idx * chunk.Length))
388 Объявляет — DirectoryNode root;
390 Объявляет — await using DedupeBlobWriter writer = new(store.CreateBlobWriter());
392 Объявляет — ChunkingOptions options = new();
393 Записывает в options.LeafOptions значение new LeafChunkedDataNodeOptions(128, 256, 64 * 1024)
395 Объявляет — using ChunkedDataWriter fileWriter = new(writer, options);
396 Объявляет — ChunkedData chunkedData = await fileWriter.CreateAsync(data, CancellationToken.None);
398 Записывает в root значение new DirectoryNode(DirectoryFlags.None)
399 Вызывает root.AddFile("test", FileEntryFlags.None, chunkedData)
401 Объявляет — IHashedBlobRef<DirectoryNode> rootRef = await writer.WriteBlobAsync(root);
402 Операция — await store.AddRefAsync(new RefName("test"), rootRef)
406 Операция — await CheckLargeFileTreeAsync(root, data)
410 Объявляет — DirectoryNode newRoot = await store.ReadRefTargetAsync<DirectoryNode>(new RefName("test"));
411 Операция — await CompareTreesAsync(root, newRoot)
412 Операция — await CheckLargeFileTreeAsync(root, data)
414 Объявляет — FileEntry file = root.GetFileEntry("test");
416 Объявляет — Dictionary<BlobLocator, long> locatorToSize = [];
417 Операция — await GetUniqueBlobsAsync(file.Target, locatorToSize)
419 Объявляет — long uniqueSize = locatorToSize.Sum(x => x.Value);
420 Вызывает Assert.IsTrue(uniqueSize < data.Length / 3)
```

<a id="sym-12274"></a>

## GetUniqueBlobsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 424 · method

```
GetUniqueBlobsAsync(IBlobRef handle, Dictionary<BlobLocator, long> locatorToSize)
```

AST · строки 424–433

```
426 Объявляет — using BlobData data = await handle.ReadBlobDataAsync();
427 Записывает в locatorToSize[handle.GetLocator()] значение data.Data.Length
429 Перебор — foreach (IBlobRef import in data.Imports)
431   Операция — await GetUniqueBlobsAsync(import, locatorToSize)
```

<a id="sym-12275"></a>

## CompareTreesAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 435 · method

```
CompareTreesAsync(DirectoryNode oldNode, DirectoryNode newNode)
```

AST · строки 435–447

```
437 Вызывает Assert.AreEqual(oldNode.Length, newNode.Length)
438 Вызывает Assert.AreEqual(oldNode.Files.Count, newNode.Files.Count)
439 Вызывает Assert.AreEqual(oldNode.Directories.Count, newNode.Directories.Count)
441 Перебор — foreach ((FileEntry oldFileEntry, FileEntry newFileEntry) in oldNode.Files.Zip(newNode.Files))
443   Объявляет — ChunkedDataNode oldFile = await oldFileEntry.Target.ReadBlobAsync();
444   Объявляет — ChunkedDataNode newFile = await newFileEntry.Target.ReadBlobAsync();
445   Операция — await CompareTreesAsync(oldFile, newFile)
```

<a id="sym-12276"></a>

## CompareTreesAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 449 · method

```
CompareTreesAsync(ChunkedDataNode oldNode, ChunkedDataNode newNode)
```

AST · строки 449–474

```
451 Если oldNode is InteriorChunkedDataNode oldInteriorNode
453   Объявляет — InteriorChunkedDataNode newInteriorNode = (InteriorChunkedDataNode)newNode;
454   Вызывает Assert.AreEqual(oldInteriorNode.Children.Count, newInteriorNode.Children.Count)
456   Объявляет — int index = 0;
457   Перебор — foreach ((ChunkedDataNodeRef oldFileRef, ChunkedDataNodeRef newFileRef) in oldInteriorNode.Children.Zip(newInteriorNode.Children))
459     Объявляет — ChunkedDataNode oldFile = await oldFileRef.ReadBlobAsync();
460     Объявляет — ChunkedDataNode newFile = await newFileRef.ReadBlobAsync();
461     Операция — await CompareTreesAsync(oldFile, newFile)
462     Операция — index++
465 Иначе
465   Если oldNode is LeafChunkedDataNode oldLeafNode
467     Объявляет — LeafChunkedDataNode newLeafNode = (LeafChunkedDataNode)newNode;
468     Вызывает Assert.IsTrue(oldLeafNode.Data.Span.SequenceEqual(newLeafNode.Data.Span))
471   Иначе
472     Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-12277"></a>

## CheckLargeFileTreeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 476 · method

```
CheckLargeFileTreeAsync(DirectoryNode root, byte[] data)
```

AST · строки 476–485

```
478 Вызывает Assert.AreEqual(0, root.Directories.Count)
479 Вызывает Assert.AreEqual(1, root.Files.Count)
481 Объявляет — ChunkedDataNode world = await root.Files.First().Target.ReadBlobAsync();
483 Объявляет — int length = await CheckFileDataAsync(world, data);
484 Вызывает Assert.AreEqual(data.Length, length)
```

<a id="sym-12278"></a>

## CheckFileDataAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 487 · method

```
CheckFileDataAsync(ChunkedDataNode fileNode, ReadOnlyMemory<byte> data)
```

AST · строки 487–508

```
489 Объявляет — int offset = 0;
490 Если fileNode is LeafChunkedDataNode leafNode
492   Вызывает Assert.IsTrue(leafNode.Data.Span.SequenceEqual(data.Span.Slice(offset, leafNode.Data.Length)))
493   Обновляет offset операцией += с leafNode.Data.Length
495 Иначе
495   Если fileNode is InteriorChunkedDataNode interiorFileNode
497     Перебор — foreach (ChunkedDataNodeRef childRef in interiorFileNode.Children)
499       Объявляет — ChunkedDataNode child = await childRef.ReadBlobAsync();
500       Обновляет offset операцией += с await CheckFileDataAsync(child, data.Slice(offset))
504   Иначе
505     Выбрасывает исключение — throw new NotImplementedException();
507 Возвращает offset
```

<a id="sym-12279"></a>

## GetFileDataAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleStoreTests.cs, строка 510 · method

```
GetFileDataAsync(ChunkedDataNode fileNode)
```

AST · строки 510–517

```
512 Область использования — using (MemoryStream stream = new())
514   Операция — await fileNode.CopyToStreamAsync(stream)
515   Возвращает stream.ToArray()
```

<a id="sym-12280"></a>

## BuzHashTests

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleTests.cs, строка 23 · method

```
BuzHashTests()
```

AST · строки 23–49

```
25 Объявляет — byte[] data = new byte[4096];
26 Вызывает new Random(0).NextBytes(data)
28 Объявляет — const int WindowSize = 128;
30 Объявляет — uint rollingHash = 0;
31 Цикл — for (int maxIdx = 0; maxIdx < data.Length + WindowSize; maxIdx++)
33   Объявляет — int minIdx = maxIdx - WindowSize;
35   Если maxIdx < data.Length
37     Записывает в rollingHash значение BuzHash.Add(rollingHash, data[maxIdx])
40   Объявляет — int length = Math.Min(maxIdx + 1, data.Length) - Math.Max(minIdx, 0);
41   Объявляет — uint cleanHash = BuzHash.Add(0, data.AsSpan(Math.Max(minIdx, 0), length));
42   Вызывает Assert.AreEqual(rollingHash, cleanHash)
44   Если minIdx >= 0
46     Записывает в rollingHash значение BuzHash.Sub(rollingHash, data[minIdx], length)
```

<a id="sym-12281"></a>

## BasicChunkingTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleTests.cs, строка 52 · method

```
BasicChunkingTestsAsync()
```

AST · строки 52–100

```
54 Объявляет — BundleStorageNamespace storage = BundleStorageNamespace.CreateInMemory(NullLogger.Instance);
56 Объявляет — RefName refName = new("test");
57 Объявляет — await using IBlobWriter writer = storage.CreateBlobWriter(refName);
59 Объявляет — ChunkingOptions options = new();
60 Записывает в options.LeafOptions значение new LeafChunkedDataNodeOptions(8, 8, 8)
62 Объявляет — using ChunkedDataWriter fileNodeWriter = new(writer, options);
64 Объявляет — ChunkedDataNode node;
65 Объявляет — ChunkedDataNodeRef nodeRef;
66 Объявляет — byte[] data = CreateBuffer(1024);
68 Записывает в nodeRef значение (await fileNodeWriter.CreateAsync(data.AsMemory(0, 7), CancellationToken.None)).Root
69 Записывает в node значение await nodeRef.ReadBlobAsync()
70 Вызывает Assert.IsTrue(node is LeafChunkedDataNode)
71 Вызывает Assert.AreEqual(7, ((LeafChunkedDataNode)node).Data.Length)
72 Операция — await TestBufferlessReadsAsync(nodeRef, data.AsMemory(0, 7))
74 Записывает в nodeRef значение (await fileNodeWriter.CreateAsync(data.AsMemory(0, 8), CancellationToken.None)).Root
75 Записывает в node значение await nodeRef.ReadBlobAsync()
76 Вызывает Assert.IsTrue(node is LeafChunkedDataNode)
77 Вызывает Assert.AreEqual(8, ((LeafChunkedDataNode)node).Data.Length)
78 Операция — await TestBufferlessReadsAsync(nodeRef, data.AsMemory(0, 8))
80 Записывает в nodeRef значение (await fileNodeWriter.CreateAsync(data.AsMemory(0, 9), CancellationToken.None)).Root
81 Записывает в node значение await nodeRef.ReadBlobAsync()
82 Вызывает Assert.IsTrue(node is InteriorChunkedDataNode)
83 Вызывает Assert.AreEqual(2, ((InteriorChunkedDataNode)node).Children.Count)
84 Операция — await TestBufferlessReadsAsync(nodeRef, data.AsMemory(0, 9))
86 Объявляет — ChunkedDataNode? childNode1 = await ((InteriorChunkedDataNode)node).Children[0].ReadBlobAsync();
87 Вызывает Assert.IsNotNull(childNode1)
88 Вызывает Assert.IsTrue(childNode1 is LeafChunkedDataNode)
89 Вызывает Assert.AreEqual(8, ((LeafChunkedDataNode)childNode1!).Data.Length)
91 Объявляет — ChunkedDataNode? childNode2 = await ((InteriorChunkedDataNode)node).Children[1].ReadBlobAsync();
92 Вызывает Assert.IsNotNull(childNode2)
93 Вызывает Assert.IsTrue(childNode2 is LeafChunkedDataNode)
94 Вызывает Assert.AreEqual(1, ((LeafChunkedDataNode)childNode2!).Data.Length)
96 Записывает в nodeRef значение (await fileNodeWriter.CreateAsync(data, CancellationToken.None)).Root
97 Записывает в node значение await nodeRef.ReadBlobAsync()
98 Вызывает Assert.IsTrue(node is InteriorChunkedDataNode)
99 Операция — await TestBufferlessReadsAsync(nodeRef, data)
```

<a id="sym-12282"></a>

## CreateBuffer

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleTests.cs, строка 102 · method

```
CreateBuffer(int length)
```

AST · строки 102–110

```
104 Объявляет — byte[] output = GC.AllocateUninitializedArray<byte>(length);
105 Цикл — for (int i = 0; i < length; i++)
107   Записывает в output[i] значение (byte)i
109 Возвращает output
```

<a id="sym-12283"></a>

## TestBufferlessReadsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleTests.cs, строка 112 · method

```
TestBufferlessReadsAsync(ChunkedDataNodeRef nodeRef, ReadOnlyMemory<byte> expected)
```

AST · строки 112–116

```
114 Объявляет — ReadOnlyMemory<byte> read = await nodeRef.ReadAllBytesAsync();
115 Вызывает Assert.IsTrue(read.Span.SequenceEqual(expected.Span))
```

<a id="sym-12284"></a>

## SerializationTests

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleTests.cs, строка 119 · method

```
SerializationTests()
```

AST · строки 119–171

```
121 Объявляет — BundleHeader oldHeader;
123 Объявляет — List<BlobType> types = [new BlobType(Guid.NewGuid(), 0)];
125 Объявляет — List<BlobLocator> imports = [new BlobLocator("import1"), new BlobLocator("import2")];
127 Объявляет — List<BundleExport> exports = [ new BundleExport(0, 0, 0, 2, [new BundleExportRef(0, 5), new BundleExportRef(0, 6)]), new BundleExport(0, 1, 0, 3, [new BundleExportRef(-1, 0)]), ];
133 Объявляет — List<BundlePacket> packets = [ new BundlePacket(BundleCompressionFormat.LZ4, 0, 20, 40), new BundlePacket(BundleCompressionFormat.LZ4, 20, 10, 20), ];
139 Записывает в oldHeader значение new BundleHeader([.. types], [.. imports], [.. exports], [.. packets])
142 Объявляет — byte[] serializedData = oldHeader.ToByteArray();
144 Объявляет — BundleHeader newHeader = BundleHeader.Read(serializedData);
146 Вызывает Assert.AreEqual(oldHeader.Imports.Count, newHeader.Imports.Count)
147 Цикл — for (int idx = 0; idx < oldHeader.Imports.Count; idx++)
149   Вызывает Assert.AreEqual(oldHeader.Imports[idx], newHeader.Imports[idx])
152 Вызывает Assert.AreEqual(oldHeader.Exports.Count, newHeader.Exports.Count)
153 Цикл — for (int idx = 0; idx < oldHeader.Exports.Count; idx++)
155   Объявляет — BundleExport oldExport = oldHeader.Exports[idx];
156   Объявляет — BundleExport newExport = newHeader.Exports[idx];
158   Вызывает Assert.AreEqual(oldExport.Hash, newExport.Hash)
159   Вызывает Assert.AreEqual(oldExport.Length, newExport.Length)
160   Вызывает Assert.IsTrue(oldExport.References.SequenceEqual(newExport.References))
163 Вызывает Assert.AreEqual(oldHeader.Packets.Count, newHeader.Packets.Count)
164 Цикл — for (int idx = 0; idx < oldHeader.Packets.Count; idx++)
166   Объявляет — BundlePacket oldPacket = oldHeader.Packets[idx];
167   Объявляет — BundlePacket newPacket = newHeader.Packets[idx];
168   Вызывает Assert.AreEqual(oldPacket.DecodedLength, newPacket.DecodedLength)
169   Вызывает Assert.AreEqual(oldPacket.EncodedLength, newPacket.EncodedLength)
```

<a id="sym-12285"></a>

## BasicTestDirectoryAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleTests.cs, строка 174 · method

```
BasicTestDirectoryAsync()
```

AST · строки 174–228

```
176 Объявляет — BundleStorageNamespace store = BundleStorageNamespace.CreateInMemory(NullLogger.Instance);
178 Объявляет — IHashedBlobRef<DirectoryNode> rootRef;
179 Область использования — await using (IBlobWriter writer = store.CreateBlobWriter())
181   Объявляет — DirectoryNode world = new();
182   Объявляет — IHashedBlobRef<DirectoryNode> worldRef = await writer.WriteBlobAsync(world);
184   Объявляет — DirectoryNode hello = new();
185   Вызывает hello.AddDirectory(new DirectoryEntry("world", 0, worldRef))
186   Объявляет — IHashedBlobRef<DirectoryNode> helloRef = await writer.WriteBlobAsync(hello);
188   Объявляет — DirectoryNode root = new();
189   Вызывает root.AddDirectory(new DirectoryEntry("hello", 0, helloRef))
190   Записывает в rootRef значение await writer.WriteBlobAsync(root)
192   Операция — await writer.FlushAsync()
195 Объявляет — RefName refName = new("testref");
196 Операция — await store.AddRefAsync(refName, rootRef)
199 Объявляет — MemoryStorageBackend memoryStore = (MemoryStorageBackend)store.Backend;
200 Вызывает Assert.AreEqual(1, memoryStore.Refs.Count)
201 Вызывает Assert.AreEqual(1, memoryStore.Blobs.Count)
214 Объявляет — DirectoryNode newRoot = await store.ReadRefTargetAsync<DirectoryNode>(refName);
216 Вызывает Assert.AreEqual(0, newRoot.Files.Count)
217 Вызывает Assert.AreEqual(1, newRoot.Directories.Count)
218 Объявляет — DirectoryNode? outputNode = await newRoot.TryOpenDirectoryAsync("hello");
219 Вызывает Assert.IsNotNull(outputNode)
221 Вызывает Assert.AreEqual(0, outputNode!.Files.Count)
222 Вызывает Assert.AreEqual(1, outputNode!.Directories.Count)
223 Объявляет — DirectoryNode? outputNode2 = await outputNode.TryOpenDirectoryAsync("world");
224 Вызывает Assert.IsNotNull(outputNode2)
226 Вызывает Assert.AreEqual(0, outputNode2!.Files.Count)
227 Вызывает Assert.AreEqual(0, outputNode2!.Directories.Count)
```

<a id="sym-12286"></a>

## DedupTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleTests.cs, строка 231 · method

```
DedupTestsAsync()
```

AST · строки 231–256

```
233 Объявляет — BundleOptions bundleOptions = new();
234 Записывает в bundleOptions.MaxBlobSize значение 1
236 Объявляет — BundleStorageNamespace storage = BundleStorageNamespace.CreateInMemory(bundleOptions, NullLogger.Instance);
238 Область использования — await using (IBlobWriter writer = new DedupeBlobWriter(storage.CreateBlobWriter()))
240   Объявляет — DirectoryNode root = new();
241   Цикл — for (int idx = 1; idx <= 3; idx++)
243     Объявляет — DirectoryNode node = new();
244     Объявляет — IHashedBlobRef<DirectoryNode> nodeRef = await writer.WriteBlobAsync(node);
245     Вызывает root.AddDirectory(new DirectoryEntry($"node{idx}", 0, nodeRef))
248   Объявляет — RefName refName = new("ref");
249   Объявляет — IHashedBlobRef<DirectoryNode> rootRef = await writer.WriteBlobAsync(root);
250   Операция — await storage.AddRefAsync(refName, rootRef)
253 Объявляет — MemoryStorageBackend memoryStore = (MemoryStorageBackend)storage.Backend;
254 Вызывает Assert.AreEqual(1, memoryStore.Refs.Count)
255 Вызывает Assert.AreEqual(2, memoryStore.Blobs.Count)
```

<a id="sym-12287"></a>

## ReloadTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/BundleTests.cs, строка 259 · method

```
ReloadTestsAsync()
```

AST · строки 259–301

```
261 Объявляет — BundleOptions bundleOptions = new();
262 Записывает в bundleOptions.MaxBlobSize значение 1
264 Объявляет — BundleStorageNamespace storage = BundleStorageNamespace.CreateInMemory(bundleOptions, NullLogger.Instance);
266 Объявляет — RefName refName = new("ref");
269 Область использования — await using (IBlobWriter writer = storage.CreateBlobWriter())
271   Объявляет — IHashedBlobRef<DirectoryNode> rootRef = await writer.WriteBlobAsync(new DirectoryNode());
272   Цикл — for (int idx = 4; idx >= 1; idx--)
274     Объявляет — DirectoryNode next = new();
275     Вызывает next.AddDirectory(new DirectoryEntry($"node{idx}", 0, rootRef))
276     Записывает в rootRef значение await writer.WriteBlobAsync(next)
278   Операция — await storage.AddRefAsync(refName, rootRef)
281 Объявляет — MemoryStorageBackend memoryStore = (MemoryStorageBackend)storage.Backend;
282 Вызывает Assert.AreEqual(1, memoryStore.Refs.Count)
283 Вызывает Assert.AreEqual(5, memoryStore.Blobs.Count)
287 Объявляет — DirectoryNode root = await storage.ReadRefTargetAsync<DirectoryNode>(refName);
289 Объявляет — DirectoryNode? newNode1 = await root.TryOpenDirectoryAsync("node1");
290 Вызывает Assert.IsNotNull(newNode1)
292 Объявляет — DirectoryNode? newNode2 = await newNode1!.TryOpenDirectoryAsync("node2");
293 Вызывает Assert.IsNotNull(newNode2)
295 Объявляет — DirectoryNode? newNode3 = await newNode2!.TryOpenDirectoryAsync("node3");
296 Вызывает Assert.IsNotNull(newNode3)
298 Объявляет — DirectoryNode? newNode4 = await newNode3!.TryOpenDirectoryAsync("node4");
299 Вызывает Assert.IsNotNull(newNode4)
```

<a id="sym-12288"></a>

## BuzHashTests

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 25 · method

```
BuzHashTests()
```

AST · строки 25–51

```
27 Объявляет — byte[] data = new byte[4096];
28 Вызывает new Random(0).NextBytes(data)
30 Объявляет — const int WindowSize = 128;
32 Объявляет — uint rollingHash = 0;
33 Цикл — for (int maxIdx = 0; maxIdx < data.Length + WindowSize; maxIdx++)
35   Объявляет — int minIdx = maxIdx - WindowSize;
37   Если maxIdx < data.Length
39     Записывает в rollingHash значение BuzHash.Add(rollingHash, data[maxIdx])
42   Объявляет — int length = Math.Min(maxIdx + 1, data.Length) - Math.Max(minIdx, 0);
43   Объявляет — uint cleanHash = BuzHash.Add(0, data.AsSpan(Math.Max(minIdx, 0), length));
44   Вызывает Assert.AreEqual(rollingHash, cleanHash)
46   Если minIdx >= 0
48     Записывает в rollingHash значение BuzHash.Sub(rollingHash, data[minIdx], length)
```

<a id="sym-12289"></a>

## EmptyNodeTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 54 · method

```
EmptyNodeTestAsync()
```

AST · строки 54–75

```
56 Объявляет — KeyValueStorageNamespace store = KeyValueStorageNamespace.CreateInMemory();
58 Объявляет — const string RefName = "hello";
59 Область использования — await using (IBlobWriter writer = store.CreateBlobWriter(RefName))
61   Объявляет — ChunkingOptions options = new();
62   Записывает в options.LeafOptions значение new LeafChunkedDataNodeOptions(64, 64, 64)
63   Записывает в options.InteriorOptions значение new InteriorChunkedDataNodeOptions(4, 4, 4)
65   Объявляет — using MemoryStream emptyStream = new();
66   Объявляет — LeafChunkedData leafChunkedData = await LeafChunkedDataNode.CreateFromStreamAsync(writer, emptyStream, new LeafChunkedDataNodeOptions(64, 64, 64), CancellationToken.None);
67   Объявляет — ChunkedData chunkedData = await InteriorChunkedDataNode.CreateTreeAsync(leafChunkedData, new InteriorChunkedDataNodeOptions(4, 4, 4), writer, CancellationToken.None);
69   Объявляет — DirectoryNode directory = new();
70   Вызывает directory.AddFile("test.foo", FileEntryFlags.None, chunkedData)
72   Объявляет — IHashedBlobRef handle = await writer.WriteBlobAsync(directory);
73   Операция — await store.AddRefAsync(RefName, handle)
```

<a id="sym-12290"></a>

## FixedSizeChunkingTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 78 · method

```
FixedSizeChunkingTestsAsync()
```

AST · строки 78–85

```
80 Объявляет — ChunkingOptions options = new();
81 Записывает в options.LeafOptions значение new LeafChunkedDataNodeOptions(64, 64, 64)
82 Записывает в options.InteriorOptions значение new InteriorChunkedDataNodeOptions(4, 4, 4)
84 Операция — await TestChunkingAsync(options)
```

<a id="sym-12291"></a>

## VariableSizeChunkingTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 88 · method

```
VariableSizeChunkingTestsAsync()
```

AST · строки 88–95

```
90 Объявляет — ChunkingOptions options = new();
91 Записывает в options.LeafOptions значение new LeafChunkedDataNodeOptions(32, 64, 96)
92 Записывает в options.InteriorOptions значение new InteriorChunkedDataNodeOptions(1, 4, 12)
94 Операция — await TestChunkingAsync(options)
```

<a id="sym-12292"></a>

## TestChunkingAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 97 · method

```
TestChunkingAsync(ChunkingOptions options)
```

AST · строки 97–145

```
99 Объявляет — using MemoryCache cache = new(new MemoryCacheOptions());
101 Объявляет — KeyValueStorageNamespace store = KeyValueStorageNamespace.CreateInMemory();
103 Объявляет — await using IBlobWriter writer = store.CreateBlobWriter();
105 Объявляет — byte[] data = new byte[4096];
106 Вызывает new Random(0).NextBytes(data)
108 Цикл — for (int idx = 0; idx < data.Length; idx++)
110   Записывает в data[idx] значение (byte)idx
113 Объявляет — ChunkedDataNodeRef handle;
115 Объявляет — const int NumIterations = 100;
117 Объявляет — using ChunkedDataWriter fileWriter = new(writer, options);
119 Цикл — for (int idx = 0; idx < NumIterations; idx++)
121   Операция — await fileWriter.AppendAsync(data, CancellationToken.None)
124 Записывает в handle значение (await fileWriter.FlushAsync(CancellationToken.None)).Root
127 Объявляет — ChunkedDataNode root = await handle.ReadBlobAsync();
129 Объявляет — byte[] result;
130 Область использования — using (MemoryStream stream = new())
132   Операция — await root.CopyToStreamAsync(stream)
133   Записывает в result значение stream.ToArray()
136 Вызывает Assert.AreEqual(NumIterations * data.Length, result.Length)
138 Цикл — for (int idx = 0; idx < NumIterations; idx++)
140   Объявляет — ReadOnlyMemory<byte> spanData = result.AsMemory(idx * data.Length, data.Length);
141   Вызывает Assert.IsTrue(spanData.Span.SequenceEqual(data))
144 Операция — await CheckSizesAsync(root, options, true)
```

<a id="sym-12293"></a>

## CheckSizesAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 147 · method

```
CheckSizesAsync(ChunkedDataNode node, ChunkingOptions options, bool rightmost)
```

AST · строки 147–168

```
149 Если node is LeafChunkedDataNode leafNode
151   Вызывает Assert.IsTrue(rightmost || leafNode.Data.Length >= options.LeafOptions.MinSize)
152   Вызывает Assert.IsTrue(leafNode.Data.Length <= options.LeafOptions.MaxSize)
155 Иначе
156   Объявляет — InteriorChunkedDataNode interiorNode = (InteriorChunkedDataNode)node;
158   Вызывает Assert.IsTrue(rightmost || interiorNode.Children.Count >= options.InteriorOptions.MinChildCount)
159   Вызывает Assert.IsTrue(interiorNode.Children.Count <= options.InteriorOptions.MaxChildCount)
161   Объявляет — int childCount = interiorNode.Children.Count;
162   Цикл — for (int idx = 0; idx < childCount; idx++)
164     Объявляет — ChunkedDataNode childNode = await interiorNode.Children[idx].ReadBlobAsync();
165     Операция — await CheckSizesAsync(childNode, options, idx == childCount - 1)
```

<a id="sym-12294"></a>

## ChunkingCompatV2Async

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 171 · method

```
ChunkingCompatV2Async()
```

AST · строки 171–208

```
173 Объявляет — ChunkingOptions chunkingOptions = new();
174 Записывает в chunkingOptions.LeafOptions значение new LeafChunkedDataNodeOptions(2, 2, 2)
175 Записывает в chunkingOptions.InteriorOptions значение new InteriorChunkedDataNodeOptions(2, 2, 2)
177 Объявляет — BlobSerializerOptions serializerOptions = new();
178 Вызывает serializerOptions.Converters.Add(new InteriorChunkedDataNodeConverter(HordeApiVersion.Initial))
180 Объявляет — KeyValueStorageNamespace store = KeyValueStorageNamespace.CreateInMemory();
182 Объявляет — byte[] data = Encoding.UTF8.GetBytes("hello world");
184 Объявляет — IHashedBlobRef<DirectoryNode> handle;
185 Область использования — await using (IBlobWriter writer = store.CreateBlobWriter(options: serializerOptions))
187   Объявляет — using ChunkedDataWriter chunkedWriter = new(writer, chunkingOptions);
188   Операция — await chunkedWriter.AppendAsync(data, CancellationToken.None)
189   Объявляет — ChunkedData chunkedData = await chunkedWriter.FlushAsync(CancellationToken.None);
191   Объявляет — DirectoryNode directoryNode = new();
192   Вызывает directoryNode.AddFile("test", FileEntryFlags.None, chunkedData)
193   Записывает в handle значение await writer.WriteBlobAsync(directoryNode)
196 Объявляет — DirectoryInfo tempDir = new(Path.Combine(Path.GetTempPath(), Guid.NewGuid().ToString()));
197 Защищённый блок — try
199   Операция — await handle.ExtractAsync(tempDir, new ExtractOptions(), NullLogger.Instance, CancellationToken.None)
201   Объявляет — byte[] outputData = await File.ReadAllBytesAsync(Path.Combine(tempDir.FullName, "test"));
202   Вызывает Assert.IsTrue(outputData.SequenceEqual(data))
204 finally
206   Вызывает tempDir.Delete(true)
```

<a id="sym-12295"></a>

## HashAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 211 · method

```
HashAsync()
```

AST · строки 211–228

```
213 Объявляет — ChunkingOptions chunkingOptions = new();
214 Записывает в chunkingOptions.LeafOptions значение new LeafChunkedDataNodeOptions(64, 128, 92)
216 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
217 Объявляет — byte[] data = RandomNumberGenerator.GetBytes(4096);
219 Объявляет — ChunkedData chunkedData;
220 Область использования — using (ChunkedDataWriter writer = new(blobWriter, chunkingOptions))
222   Операция — await writer.AppendAsync(data, default)
223   Записывает в chunkedData значение await writer.FlushAsync()
226 Объявляет — IoHash hash = IoHash.Compute(data);
227 Вызывает Assert.AreEqual(hash, chunkedData.StreamHash)
```

<a id="sym-12296"></a>

## ChunkOrderAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 231 · method

```
ChunkOrderAsync()
```

AST · строки 231–261

```
233 Объявляет — InteriorChunkedDataNodeOptions interiorOptions = new(2, 2, 2);
235 Объявляет — BlobSerializerOptions serializerOptions = new();
236 Вызывает serializerOptions.Converters.Add(new InteriorChunkedDataNodeConverter())
238 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
240 Объявляет — IHashedBlobRef<LeafChunkedDataNode> leafRef = await blobWriter.WriteBlobAsync(new LeafChunkedDataNode(new byte[] { 1, 2, 3 }));
241 Объявляет — int leafRefIndex = MemoryBlobWriter.GetIndex((IHashedBlobRef)leafRef);
242 Объявляет — ChunkedDataNodeRef leafChunkedRef = new(3, 0, leafRef);
244 Объявляет — List<ChunkedDataNodeRef> leafNodeRefs = [.. Enumerable.Repeat(leafChunkedRef, 10000)];
245 Объявляет — ChunkedDataNodeRef root = await InteriorChunkedDataNode.CreateTreeAsync(leafNodeRefs, interiorOptions, blobWriter, CancellationToken.None);
247 Объявляет — List<IBlobRef> list = [];
248 Операция — await GetReadOrderAsync(root, list)
250 Объявляет — int prevIndex = Int32.MaxValue;
251 Цикл — for (int idx = 0; idx < list.Count; idx++)
253   Объявляет — int index = MemoryBlobWriter.GetIndex((IHashedBlobRef)list[idx].Innermost);
254   Если index != leafRefIndex
256     Вызывает Console.WriteLine("{0}", index)
257     Вызывает Assert.IsTrue(index <= prevIndex)
258     Записывает в prevIndex значение index
```

<a id="sym-12297"></a>

## GetReadOrderAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 263 · method

```
GetReadOrderAsync(IBlobRef handle, List<IBlobRef> list)
```

AST · строки 263–272

```
265 Вызывает list.Add(handle)
267 Объявляет — using BlobData blobData = await handle.ReadBlobDataAsync(CancellationToken.None);
268 Перебор — foreach (IBlobRef childHandle in blobData.Imports)
270   Операция — await GetReadOrderAsync(childHandle, list)
```

<a id="sym-12298"></a>

## FindChunks

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 282 · method

```
FindChunks(ReadOnlySpan<byte> data, int minSize, int maxSize, int targetSize)
```

AST · строки 282–301

```
284 Объявляет — ChunkOffsetsAndSizes chunks;
286 Записывает в chunks._offsets значение []
287 Записывает в chunks._sizes значение []
289 Объявляет — int currentOffset = 0;
290 Цикл с условием — while (currentOffset != data.Length)
292   Вызывает chunks._offsets.Add(currentOffset)
293   Объявляет — int chunkLength = BuzHash.FindChunkLength(data.Slice(currentOffset), minSize, maxSize, targetSize, out _);
294   Обновляет currentOffset операцией += с chunkLength
295   Вызывает chunks._sizes.Add(currentOffset)
298 Вызывает Assert.AreEqual(chunks._offsets.Count, chunks._sizes.Count)
300 Возвращает chunks
```

<a id="sym-12299"></a>

## FindChunks

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 306 · method

```
FindChunks(ReadOnlySpan<byte> data, int targetSize)
```

AST · строки 306–311

```
308 Объявляет — int minSize = targetSize / 2;
309 Объявляет — int maxSize = targetSize * 4;
310 Возвращает FindChunks(data, minSize, maxSize, targetSize)
```

<a id="sym-12300"></a>

## DeterministicChunkOffsets

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 318 · method

```
DeterministicChunkOffsets()
```

AST · строки 318–334

```
320 Объявляет — int dataSize = 1 << 20;
321 Объявляет — byte[] data = GenerateChunkingTestBuffer(dataSize, 1234);
323 Объявляет — List<int> expectedChunkOffsets = [ 0, 34577, 128471, 195115, 238047, 297334, 358754, 396031, 462359, 508658, 601550, 702021, 754650, 790285, 854987, 887998, 956848, 1042406 ];
330 Объявляет — int targetSize = 65536;
331 Объявляет — ChunkOffsetsAndSizes chunks = FindChunks(data, targetSize);
333 Вызывает CollectionAssert.AreEqual(expectedChunkOffsets, chunks._offsets)
```

<a id="sym-12301"></a>

## DeterministicChunkSize

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 341 · method

```
DeterministicChunkSize()
```

AST · строки 341–375

```
343 Объявляет — int dataSize = 128 << 20;
344 Объявляет — byte[] data = GenerateChunkingTestBuffer(dataSize, 1234);
347 Объявляет — List<(int, int)> configList = [ (8, 16442), (16, 8146), (32, 4089), (64, 2019), (96, 1362), (128, 1012), (160, 811), (192, 681), (256, 503), ];
360 Вызывает Parallel.ForEach(configList, config => { (int targetSizeKB, int expectedNumChunks) = config; int targetSize = targetSizeKB * 1024; ChunkOffsetsAndSizes chunks = FindChunks(data, targetSize); int avgChunkSize = dataSize / chunks._offsets.Count; int absError = Math.Abs(avgChunkSize - targetSize); double absErrorPct = (100.0 * absError) / targetSize; Assert.IsTrue(absErrorPct < 5.0, $"Average chunk size {avgChunkSize} is more than 5% different from target {targetSize}"); Assert.AreEqual(expectedNumChunks, chunks._offsets.Count); })
```

<a id="sym-12302"></a>

## GenerateChunkingTestBuffer

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 382 · method

```
GenerateChunkingTestBuffer(int count, uint seed)
```

AST · строки 382–393

```
384 Объявляет — byte[] data = new byte[count];
385 Объявляет — uint rngState = seed;
387 Цикл — for (int i = 0; i < count; ++i)
389   Записывает в data[i] значение (byte)XorShift32(ref rngState)
392 Возвращает data
```

<a id="sym-12303"></a>

## XorShift32

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ChunkingTests.cs, строка 394 · method

```
XorShift32(ref uint state)
```

AST · строки 394–402

```
396 Объявляет — uint x = state;
397 Обновляет x операцией ^= с x << 13
398 Обновляет x операцией ^= с x >> 17
399 Обновляет x операцией ^= с x << 5
400 Записывает в state значение x
401 Возвращает x
```

<a id="sym-12304"></a>

## SimpleData

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/CompressionTests.cs, строка 20 · method

```
SimpleData(BundleCompressionFormat format)
```

AST · строки 20–29

```
22 Объявляет — byte[] input = new byte[2 * 1024 * 1024];
23 Цикл — for (int idx = 0; idx < input.Length; idx++)
25   Записывает в input[idx] значение (byte)idx
28 Вызывает RunTests(format, input)
```

<a id="sym-12305"></a>

## RandomData

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/CompressionTests.cs, строка 36 · method

```
RandomData(BundleCompressionFormat format)
```

AST · строки 36–42

```
38 Объявляет — byte[] data = new byte[2 * 1024 * 1024];
39 Вызывает new Random(0).NextBytes(data)
41 Вызывает RunTests(format, data)
```

<a id="sym-12306"></a>

## RunTests

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/CompressionTests.cs, строка 44 · method

```
RunTests(BundleCompressionFormat format, byte[] input)
```

AST · строки 44–59

```
46 Объявляет — ArrayMemoryWriter writer = new(10 * 1024 * 1024);
47 Объявляет — Stopwatch compressTimer = Stopwatch.StartNew();
48 Вызывает BundleData.Compress(format, input, writer)
49 Вызывает compressTimer.Stop()
51 Объявляет — byte[] output = new byte[input.Length];
52 Объявляет — Stopwatch decompressTimer = Stopwatch.StartNew();
53 Вызывает BundleData.Decompress(format, writer.WrittenMemory, output)
54 Вызывает decompressTimer.Stop()
56 Вызывает Assert.IsTrue(input.SequenceEqual(output))
58 Вызывает Console.WriteLine("Output size: {0:n0} bytes, compression time: {1}ms, decompression time: {2}ms", writer.WrittenMemory.Length, compressTimer.Elapsed.TotalMilliseconds, decompressTimer.Elapsed.TotalMilliseconds)
```

<a id="sym-12307"></a>

## SplitPoint

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ContentChunkerTests.cs, строка 18 · method

```
SplitPoint(int Index, int Length)
```

Явное объявление · строки 18–18

```
18 Первичный конструктор типа SplitPoint. При создании экземпляра передаются параметры (int Index, int Length). Вид объявления — record_declaration.
```

<a id="sym-12308"></a>

## SerialTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ContentChunkerTests.cs, строка 21 · method

```
SerialTestAsync()
```

AST · строки 21–30

```
23 Объявляет — List<SplitPoint> legacyPoints;
24 Область использования — await using (AsyncPipeline pipeline = new(CancellationToken.None))
26   Объявляет — byte[] buffer = new byte[1024 * 1024];
27   Объявляет — SerialBuzHashChunker chunker = new(pipeline, buffer, LeafChunkedDataNodeOptions.Default);
28   Записывает в legacyPoints значение await TestPipelineAsync(chunker)
```

<a id="sym-12309"></a>

## ParallelTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ContentChunkerTests.cs, строка 33 · method

```
ParallelTestAsync()
```

AST · строки 33–42

```
35 Объявляет — List<SplitPoint> latestPoints;
36 Область использования — await using (AsyncPipeline pipeline = new(CancellationToken.None))
38   Объявляет — byte[] buffer = new byte[1024 * 1024];
39   Объявляет — ParallelBuzHashChunker chunker = new(pipeline, buffer, LeafChunkedDataNodeOptions.Default);
40   Записывает в latestPoints значение await TestPipelineAsync(chunker)
```

<a id="sym-12310"></a>

## CompareTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ContentChunkerTests.cs, строка 45 · method

```
CompareTestAsync()
```

AST · строки 45–64

```
47 Объявляет — List<SplitPoint> legacyPoints;
48 Область использования — await using (AsyncPipeline pipeline = new(CancellationToken.None))
50   Объявляет — byte[] buffer = new byte[1024 * 1024];
51   Объявляет — SerialBuzHashChunker chunker = new(pipeline, buffer, LeafChunkedDataNodeOptions.Default);
52   Записывает в legacyPoints значение await TestPipelineAsync(chunker)
55 Объявляет — List<SplitPoint> latestPoints;
56 Область использования — await using (AsyncPipeline pipeline = new(CancellationToken.None))
58   Объявляет — byte[] buffer = new byte[1024 * 1024];
59   Объявляет — ParallelBuzHashChunker chunker = new(pipeline, buffer, LeafChunkedDataNodeOptions.Default);
60   Записывает в latestPoints значение await TestPipelineAsync(chunker)
63 Вызывает Assert.IsTrue(Enumerable.SequenceEqual(legacyPoints, latestPoints))
```

<a id="sym-12311"></a>

## TestPipelineAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/ContentChunkerTests.cs, строка 66 · method

```
TestPipelineAsync(ContentChunker pipeline)
```

AST · строки 66–106

```
68 Объявляет — Random random = new(0);
70 Объявляет — int[] lengths = [0, 1, 32 * 1024, 129 * 1024, 256 * 1024, 4 * 1024 * 1024];
72 Перебор — foreach (int length in lengths)
74   Объявляет — byte[] data = new byte[length];
75   Вызывает random.NextBytes(data)
77   Объявляет — ChunkerSource input = new MemoryChunkerSource(data);
78   Операция — await pipeline.SourceWriter.WriteAsync(input)
81 Вызывает pipeline.SourceWriter.Complete()
83 Объявляет — List<SplitPoint> splitPoints = [];
84 Цикл — for (int idx = 0; idx < lengths.Length; idx++)
86   Объявляет — int outputLength = 0;
88   Цикл с условием — while (await pipeline.OutputReader.WaitToReadAsync())
90     Если pipeline.OutputReader.TryRead(out ChunkerOutput? output)
92       Цикл с условием — while (await output.MoveNextAsync())
94         Вызывает splitPoints.Add(new SplitPoint(idx, output.Data.Length))
95         Обновляет outputLength операцией += с output.Data.Length
97       Выходит из ближайшего цикла или switch — break;
101   Вызывает Assert.AreEqual(outputLength, lengths[idx])
104 Вызывает Assert.IsFalse(await pipeline.OutputReader.WaitToReadAsync())
105 Возвращает splitPoints
```

<a id="sym-12312"></a>

## RejectsInvalidEntryName

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 37 · method

```
RejectsInvalidEntryName(string name)
```

AST · строки 37–40

```
39 Вызывает Assert.ThrowsExactly<InvalidDataException>(() => DirectoryNode.ValidateEntryName(name))
```

<a id="sym-12313"></a>

## AcceptsValidLeafName

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 53 · method

```
AcceptsValidLeafName(string name)
```

AST · строки 53–56

```
55 Вызывает DirectoryNode.ValidateEntryName(name)
```

<a id="sym-12314"></a>

## RejectsTraversalFileNameOnExtractAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 59 · method

```
RejectsTraversalFileNameOnExtractAsync()
```

AST · строки 59–76

```
61 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
63 Объявляет — DirectoryNode rootDir = new();
64 Вызывает rootDir.AddFile("../../out", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, s_helloBytes))
65 Объявляет — IHashedBlobRef<DirectoryNode> handle = await blobWriter.WriteBlobAsync(rootDir);
67 Объявляет — DirectoryInfo tempDir = CreateTempDir();
68 Защищённый блок — try
70   Операция — await Assert.ThrowsExactlyAsync<InvalidDataException>(() => handle.ExtractAsync(tempDir, new ExtractOptions(), NullLogger.Instance, CancellationToken.None))
72 finally
74   Вызывает DeleteTempDir(tempDir)
```

<a id="sym-12315"></a>

## ExtractsValidNestedStructureAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 79 · method

```
ExtractsValidNestedStructureAsync()
```

AST · строки 79–103

```
81 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
83 Объявляет — DirectoryNode subDir = new();
84 Вызывает subDir.AddFile("file.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, s_helloBytes))
85 Объявляет — IHashedBlobRef<DirectoryNode> subDirRef = await blobWriter.WriteBlobAsync(subDir);
87 Объявляет — DirectoryNode rootDir = new();
88 Вызывает rootDir.AddDirectory(new DirectoryEntry("subdir", subDir.Length, subDirRef))
89 Объявляет — IHashedBlobRef<DirectoryNode> handle = await blobWriter.WriteBlobAsync(rootDir);
91 Объявляет — DirectoryInfo tempDir = CreateTempDir();
92 Защищённый блок — try
94   Операция — await handle.ExtractAsync(tempDir, new ExtractOptions(), NullLogger.Instance, CancellationToken.None)
96   Объявляет — byte[] outputData = await File.ReadAllBytesAsync(Path.Combine(tempDir.FullName, "subdir", "file.txt"));
97   Вызывает Assert.IsTrue(outputData.SequenceEqual(s_helloBytes))
99 finally
101   Вызывает DeleteTempDir(tempDir)
```

<a id="sym-12316"></a>

## RejectsTraversalDirectoryNameOnExtractAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 106 · method

```
RejectsTraversalDirectoryNameOnExtractAsync()
```

AST · строки 106–127

```
108 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
110 Объявляет — DirectoryNode subDir = new();
111 Вызывает subDir.AddFile("file.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, s_helloBytes))
112 Объявляет — IHashedBlobRef<DirectoryNode> subDirRef = await blobWriter.WriteBlobAsync(subDir);
114 Объявляет — DirectoryNode rootDir = new();
115 Вызывает rootDir.AddDirectory(new DirectoryEntry("../../out", subDir.Length, subDirRef))
116 Объявляет — IHashedBlobRef<DirectoryNode> handle = await blobWriter.WriteBlobAsync(rootDir);
118 Объявляет — DirectoryInfo tempDir = CreateTempDir();
119 Защищённый блок — try
121   Операция — await Assert.ThrowsExactlyAsync<InvalidDataException>(() => handle.ExtractAsync(tempDir, new ExtractOptions(), NullLogger.Instance, CancellationToken.None))
123 finally
125   Вызывает DeleteTempDir(tempDir)
```

<a id="sym-12317"></a>

## BackstopRejectsTraversalFileNameWithoutDeserializationAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 130 · method

```
BackstopRejectsTraversalFileNameWithoutDeserializationAsync()
```

AST · строки 130–174

```
137 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
139 Объявляет — DirectoryInfo tempDir = CreateTempDir();
140 Объявляет — string escapeName = $"{Guid.NewGuid():N}.out";
141 Объявляет — FileInfo escapee = new(Path.Combine(tempDir.FullName, "..", escapeName));
143 Объявляет — DirectoryNode rootDir = new();
144 Вызывает rootDir.AddFile($"../{escapeName}", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, s_helloBytes))
146 Защищённый блок — try
148   Объявляет — bool aborted = false;
149   Защищённый блок — try
151     Операция — await rootDir.ExtractAsync(tempDir, new ExtractOptions(), NullLogger.Instance, CancellationToken.None)
153     Обработчик исключения — catch (InvalidDataException)
155       Записывает в aborted значение true
157     Обработчик исключения — catch (OperationCanceledException)
159       Записывает в aborted значение true
162   Вызывает Assert.IsTrue(aborted)
163   Вызывает Assert.IsFalse(File.Exists(escapee.FullName))
165 finally
167   Вызывает escapee.Refresh()
168   Если escapee.Exists
170     Вызывает escapee.Delete()
172   Вызывает DeleteTempDir(tempDir)
```

<a id="sym-12318"></a>

## RejectsTraversalNameOnSyncAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 177 · method

```
RejectsTraversalNameOnSyncAsync()
```

AST · строки 177–195

```
179 Объявляет — DirectoryInfo tempDir = CreateTempDir();
180 Защищённый блок — try
182   Объявляет — Workspace ws = await Workspace.CreateAsync(new DirectoryReference(tempDir), NullLogger.Instance);
183   Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
185   Объявляет — DirectoryNode rootDir = new();
186   Вызывает rootDir.AddFile("../../out", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, s_helloBytes))
187   Объявляет — IHashedBlobRef<DirectoryNode> state = await blobWriter.WriteBlobAsync(rootDir);
189   Операция — await Assert.ThrowsExactlyAsync<InvalidDataException>(() => ws.SyncAsync(WorkspaceLayerId.Default, state, null))
191 finally
193   Вызывает DeleteTempDir(tempDir)
```

<a id="sym-12319"></a>

## SyncsValidNestedTreeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 198 · method

```
SyncsValidNestedTreeAsync()
```

AST · строки 198–223

```
200 Объявляет — DirectoryInfo tempDir = CreateTempDir();
201 Защищённый блок — try
203   Объявляет — Workspace ws = await Workspace.CreateAsync(new DirectoryReference(tempDir), NullLogger.Instance);
204   Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
206   Объявляет — DirectoryNode subDir = new();
207   Вызывает subDir.AddFile("file.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, s_helloBytes))
208   Объявляет — IHashedBlobRef<DirectoryNode> subDirRef = await blobWriter.WriteBlobAsync(subDir);
210   Объявляет — DirectoryNode rootDir = new();
211   Вызывает rootDir.AddDirectory(new DirectoryEntry("subdir", subDir.Length, subDirRef))
212   Объявляет — IHashedBlobRef<DirectoryNode> state = await blobWriter.WriteBlobAsync(rootDir);
214   Операция — await ws.SyncAsync(WorkspaceLayerId.Default, state, null)
216   Объявляет — byte[] outputData = await File.ReadAllBytesAsync(Path.Combine(tempDir.FullName, "subdir", "file.txt"));
217   Вызывает Assert.IsTrue(outputData.SequenceEqual(s_helloBytes))
219 finally
221   Вызывает DeleteTempDir(tempDir)
```

<a id="sym-12320"></a>

## CreateTempDir

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 225 · method

```
CreateTempDir()
```

AST · строки 225–230

```
227 Объявляет — DirectoryInfo tempDir = new(Path.Combine(Path.GetTempPath(), Guid.NewGuid().ToString("N")));
228 Вызывает tempDir.Create()
229 Возвращает tempDir
```

<a id="sym-12321"></a>

## DeleteTempDir

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/DirectoryNodePathTraversalTests.cs, строка 232 · method

```
DeleteTempDir(DirectoryInfo tempDir)
```

AST · строки 232–239

```
234 Вызывает tempDir.Refresh()
235 Если tempDir.Exists
237   Вызывает tempDir.Delete(true)
```

<a id="sym-12322"></a>

## DirectoryTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/FileMetadataDbTests.cs, строка 17 · method

```
DirectoryTestsAsync()
```

AST · строки 17–54

```
19 Объявляет — using FileMetadataDb db = await FileMetadataDb.CreateInMemoryAsync();
21 Объявляет — int a = await db.AddDirectoryAsync(FileMetadataDb.RootDirectoryId, "A");
22 Объявляет — int b = await db.AddDirectoryAsync(FileMetadataDb.RootDirectoryId, "B");
23 Объявляет — int c = await db.AddDirectoryAsync(b, "C");
24 Объявляет — int d = await db.AddDirectoryAsync(b, "D");
27 Объявляет — List<DirectoryRow> rows = [.. (await db.GetDirectoriesAsync(FileMetadataDb.RootDirectoryId)).OrderBy(x => x.Id)];
28 Вызывает Assert.AreEqual(2, rows.Count)
29 Вызывает Assert.AreEqual(a, rows[0].Id)
30 Вызывает Assert.AreEqual("A", rows[0].Name)
31 Вызывает Assert.AreEqual(b, rows[1].Id)
32 Вызывает Assert.AreEqual("B", rows[1].Name)
36 Объявляет — List<DirectoryRow> rows = [.. (await db.GetDirectoriesAsync(a)).OrderBy(x => x.Id)];
37 Вызывает Assert.AreEqual(0, rows.Count)
41 Объявляет — List<DirectoryRow> rows = [.. (await db.GetDirectoriesAsync(b)).OrderBy(x => x.Id)];
42 Вызывает Assert.AreEqual(2, rows.Count)
43 Вызывает Assert.AreEqual(c, rows[0].Id)
44 Вызывает Assert.AreEqual("C", rows[0].Name)
45 Вызывает Assert.AreEqual(d, rows[1].Id)
46 Вызывает Assert.AreEqual("D", rows[1].Name)
49 Вызывает Assert.AreEqual("", await db.GetDirectoryPathAsync(FileMetadataDb.RootDirectoryId))
50 Вызывает Assert.AreEqual("A/", await db.GetDirectoryPathAsync(a))
51 Вызывает Assert.AreEqual("B/", await db.GetDirectoryPathAsync(b))
52 Вызывает Assert.AreEqual("B/C/", await db.GetDirectoryPathAsync(c))
53 Вызывает Assert.AreEqual("B/D/", await db.GetDirectoryPathAsync(d))
```

<a id="sym-12323"></a>

## FileTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/FileMetadataDbTests.cs, строка 57 · method

```
FileTestsAsync()
```

AST · строки 57–99

```
59 Объявляет — using FileMetadataDb db = await FileMetadataDb.CreateInMemoryAsync();
61 Объявляет — int a = await db.AddDirectoryAsync(FileMetadataDb.RootDirectoryId, "A");
63 Объявляет — DateTime time = new(2024, 1, 1, 12, 30, 45, DateTimeKind.Utc);
64 Объявляет — int c = await db.AddFileAsync(FileMetadataDb.RootDirectoryId, "C.txt", time, 1234);
65 Объявляет — int d = await db.AddFileAsync(FileMetadataDb.RootDirectoryId, "D.txt", time, 2345);
66 Объявляет — int e = await db.AddFileAsync(a, "E.txt", time, 3456);
67 Объявляет — int f = await db.AddFileAsync(a, "F.txt", time, 4567);
70 Объявляет — List<FileRow> files = [.. (await db.FindFilesInDirectoryAsync(FileMetadataDb.RootDirectoryId)).OrderBy(x => x.Id)];
71 Вызывает Assert.AreEqual(2, files.Count)
73 Вызывает Assert.AreEqual(c, files[0].Id)
74 Вызывает Assert.AreEqual(time, files[0].Time)
75 Вызывает Assert.AreEqual(1234, files[0].Length)
77 Вызывает Assert.AreEqual(d, files[1].Id)
78 Вызывает Assert.AreEqual(time, files[1].Time)
79 Вызывает Assert.AreEqual(2345, files[1].Length)
83 Объявляет — List<FileRow> files = [.. (await db.FindFilesInDirectoryAsync(a)).OrderBy(x => x.Id)];
84 Вызывает Assert.AreEqual(2, files.Count)
86 Вызывает Assert.AreEqual(e, files[0].Id)
87 Вызывает Assert.AreEqual(time, files[0].Time)
88 Вызывает Assert.AreEqual(3456, files[0].Length)
90 Вызывает Assert.AreEqual(f, files[1].Id)
91 Вызывает Assert.AreEqual(time, files[1].Time)
92 Вызывает Assert.AreEqual(4567, files[1].Length)
95 Вызывает Assert.AreEqual("C.txt", await db.GetFilePathAsync(c))
96 Вызывает Assert.AreEqual("D.txt", await db.GetFilePathAsync(d))
97 Вызывает Assert.AreEqual("A/E.txt", await db.GetFilePathAsync(e))
98 Вызывает Assert.AreEqual("A/F.txt", await db.GetFilePathAsync(f))
```

<a id="sym-12324"></a>

## BatchFileTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/FileMetadataDbTests.cs, строка 102 · method

```
BatchFileTestsAsync()
```

AST · строки 102–116

```
104 Объявляет — using FileMetadataDb db = await FileMetadataDb.CreateInMemoryAsync();
105 Объявляет — int root = await db.AddDirectoryAsync(FileMetadataDb.RootDirectoryId, "");
107 Объявляет — List<FileRow> files = [ new FileRow(root, "A", DateTime.MinValue, 1), new FileRow(root, "B", DateTime.MinValue, 1), new FileRow(root, "C", DateTime.MinValue, 1), ];
114 Операция — await db.AddFilesAsync(files)
115 Вызывает Assert.AreEqual(3, (await db.FindFilesInDirectoryAsync(root)).Count())
```

<a id="sym-12325"></a>

## BatchDirectoryTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/FileMetadataDbTests.cs, строка 119 · method

```
BatchDirectoryTestsAsync()
```

AST · строки 119–124

```
121 Объявляет — using FileMetadataDb db = await FileMetadataDb.CreateInMemoryAsync();
122 Операция — await db.AddDirectoriesAsync([new DirectoryRow(FileMetadataDb.RootDirectoryId, "A"), new DirectoryRow(FileMetadataDb.RootDirectoryId, "B"), new DirectoryRow(FileMetadataDb.RootDirectoryId, "C")])
123 Вызывает Assert.AreEqual(3, (await db.GetDirectoriesAsync(FileMetadataDb.RootDirectoryId)).Count())
```

<a id="sym-12326"></a>

## ChunkTestsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/FileMetadataDbTests.cs, строка 127 · method

```
ChunkTestsAsync()
```

AST · строки 127–161

```
129 Объявляет — using FileMetadataDb db = await FileMetadataDb.CreateInMemoryAsync();
131 Объявляет — int d1 = await db.AddDirectoryAsync(FileMetadataDb.RootDirectoryId, "D1");
132 Объявляет — int d2 = await db.AddDirectoryAsync(d1, "D2");
134 Объявляет — DateTime time = new(2024, 1, 1, 12, 30, 45, DateTimeKind.Utc);
135 Объявляет — int f1 = await db.AddFileAsync(d1, "F1.txt", time, 1234);
136 Объявляет — int f2 = await db.AddFileAsync(d1, "F2.txt", time, 2345);
137 Объявляет — int f3 = await db.AddFileAsync(d2, "F3.txt", time, 3456);
138 Объявляет — int f4 = await db.AddFileAsync(d2, "F4.txt", time, 4567);
140 Объявляет — IoHash h1 = IoHash.Compute(new byte[] { 1, 2, 3 });
141 Объявляет — IoHash h2 = IoHash.Compute(new byte[] { 1, 2, 3, 4 });
143 Объявляет — int c1 = await db.AddChunkAsync(f1, 0, 10, h1);
144 Объявляет — int c2 = await db.AddChunkAsync(f2, 10, 10, h1);
145 Объявляет — int c3 = await db.AddChunkAsync(f3, 20, 10, h1);
146 Объявляет — int c4 = await db.AddChunkAsync(f4, 0, 10, h2);
149 Объявляет — List<ChunkRow> chunks = [.. (await db.FindChunksAsync(h1, 10)).OrderBy(x => x.Id)];
150 Вызывает Assert.AreEqual(3, chunks.Count)
151 Вызывает Assert.AreEqual(new ChunkRow(c1, f1, 0, 10, h1), chunks[0])
152 Вызывает Assert.AreEqual(new ChunkRow(c2, f2, 10, 10, h1), chunks[1])
153 Вызывает Assert.AreEqual(new ChunkRow(c3, f3, 20, 10, h1), chunks[2])
157 Объявляет — List<ChunkRow> chunks = [.. (await db.FindChunksAsync(h2, 10)).OrderBy(x => x.Id)];
158 Вызывает Assert.AreEqual(1, chunks.Count)
159 Вызывает Assert.AreEqual(new ChunkRow(c4, f4, 0, 10, h2), chunks[0])
```

<a id="sym-12327"></a>

## RemoveTreeTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/FileMetadataDbTests.cs, строка 164 · method

```
RemoveTreeTestAsync()
```

AST · строки 164–209

```
166 Объявляет — using FileMetadataDb db = await FileMetadataDb.CreateInMemoryAsync();
168 Объявляет — int d1 = await db.AddDirectoryAsync(FileMetadataDb.RootDirectoryId, "D1");
169 Объявляет — int d2 = await db.AddDirectoryAsync(d1, "D2");
170 Объявляет — int d3 = await db.AddDirectoryAsync(d2, "D3");
171 Объявляет — int d4 = await db.AddDirectoryAsync(d2, "D4");
172 Объявляет — int d5 = await db.AddDirectoryAsync(d4, "D5");
174 Объявляет — DateTime time = new(2024, 1, 1, 12, 30, 45, DateTimeKind.Utc);
175 Объявляет — int f1 = await db.AddFileAsync(d1, "F1.txt", time, 1234);
176 Объявляет — int f2 = await db.AddFileAsync(d2, "F2.txt", time, 2345);
177 Объявляет — int f3 = await db.AddFileAsync(d3, "F3.txt", time, 3456);
178 Объявляет — int f4 = await db.AddFileAsync(d4, "F4.txt", time, 4567);
179 Объявляет — int f5 = await db.AddFileAsync(d5, "F5.txt", time, 5678);
181 Объявляет — IoHash h1 = IoHash.Compute(new byte[] { 1, 2, 3 });
183 Объявляет — int c1 = await db.AddChunkAsync(f1, 0, 10, h1);
184 Объявляет — int c2 = await db.AddChunkAsync(f2, 10, 10, h1);
185 Объявляет — int c3 = await db.AddChunkAsync(f3, 20, 10, h1);
186 Объявляет — int c4 = await db.AddChunkAsync(f4, 0, 10, h1);
187 Объявляет — int c5 = await db.AddChunkAsync(f5, 10, 10, h1);
190 Объявляет — List<ChunkRow> chunks = [.. (await db.FindChunksAsync(h1, 10)).OrderBy(x => x.Id)];
191 Вызывает Assert.AreEqual(5, chunks.Count)
192 Вызывает Assert.AreEqual(new ChunkRow(c1, f1, 0, 10, h1), chunks[0])
193 Вызывает Assert.AreEqual(new ChunkRow(c2, f2, 10, 10, h1), chunks[1])
194 Вызывает Assert.AreEqual(new ChunkRow(c3, f3, 20, 10, h1), chunks[2])
195 Вызывает Assert.AreEqual(new ChunkRow(c4, f4, 0, 10, h1), chunks[3])
196 Вызывает Assert.AreEqual(new ChunkRow(c5, f5, 10, 10, h1), chunks[4])
199 Операция — await db.RemoveDirectoryAsync(d4)
202 Объявляет — List<ChunkRow> chunks = [.. (await db.FindChunksAsync(h1, 10)).OrderBy(x => x.Id)];
203 Вызывает Assert.AreEqual(3, chunks.Count)
205 Вызывает Assert.AreEqual(new ChunkRow(c1, f1, 0, 10, h1), chunks[0])
206 Вызывает Assert.AreEqual(new ChunkRow(c2, f2, 10, 10, h1), chunks[1])
207 Вызывает Assert.AreEqual(new ChunkRow(c3, f3, 20, 10, h1), chunks[2])
```

<a id="sym-12328"></a>

## TrackableHttpResponseMessage

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/HttpStorageBackendTests.cs, строка 25 · method

```
TrackableHttpResponseMessage(HttpStatusCode statusCode)
```

Границы Ctags · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-12329"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/HttpStorageBackendTests.cs, строка 27 · method

```
Dispose(bool disposing)
```

AST · строки 27–31

```
29 Записывает в WasDisposed значение true
30 Вызывает base.Dispose(disposing)
```

<a id="sym-12330"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/HttpStorageBackendTests.cs, строка 42 · method

```
SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
```

AST · строки 42–50

```
44 Объявляет — TrackableHttpResponseMessage response = new(HttpStatusCode.OK) { Content = new ByteArrayContent([1, 2, 3, 4, 5]) };
48 Записывает в LastResponse значение response
49 Возвращает Task.FromResult<HttpResponseMessage>(response)
```

<a id="sym-12331"></a>

## OpenBlobAsync_DisposesResponseWhenStreamDisposedAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/HttpStorageBackendTests.cs, строка 54 · method

```
OpenBlobAsync_DisposesResponseWhenStreamDisposedAsync()
```

AST · строки 54–81

```
57 Объявляет — using BlobReadHandler handler = new();
59 Вложенное определение — HttpClient CreateApiClient()
66 Объявляет — HttpStorageBackend backend = new("api/v1/storage/ns", CreateApiClient, () => new HttpClient(), NullLogger<HttpStorageBackend>.Instance);
68 Объявляет — BlobLocator locator = new("test-blob");
69 Объявляет — Stream stream = await backend.OpenBlobAsync(locator, 0, null);
71 Вызывает Assert.IsNotNull(handler.LastResponse)
72 Вызывает Assert.IsFalse(handler.LastResponse.WasDisposed, "Response should not be disposed while stream is open")
77 Операция — await stream.DisposeAsync()
80 Вызывает Assert.IsTrue(handler.LastResponse.WasDisposed, "Response should be disposed when the stream is disposed")
```

<a id="sym-12332"></a>

## JsonConverterMultiSegment

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/RefNameTests.cs, строка 23 · method

```
JsonConverterMultiSegment(string jsonValue, string expectedStr, int splitPoint)
```

AST · строки 23–34

```
25 Объявляет — RefName expected = new(expectedStr);
26 Объявляет — string json = $"\"{jsonValue}\"";
27 Объявляет — byte[] bytes = Encoding.UTF8.GetBytes(json);
28 Объявляет — ReadOnlySequence<byte> sequence = EpicGames.Core.ReadOnlySequence.Create<byte>([bytes.AsMemory(0, splitPoint), bytes.AsMemory(splitPoint)]);
30 Объявляет — Utf8JsonReader reader = new(sequence);
31 Вызывает reader.Read()
32 Объявляет — RefName result = JsonSerializer.Deserialize<RefName>(ref reader);
33 Вызывает Assert.AreEqual(expected, result)
```

<a id="sym-12333"></a>

## TestNode

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/StorageClientTests.cs, строка 26 · method

```
TestNode(int value, params IHashedBlobRef<TestNode>[] refs)
```

Границы Ctags · строки 26–30

```
28 Записывает в Value значение value
29 Записывает в Refs значение refs
```

<a id="sym-12334"></a>

## TestNode

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/StorageClientTests.cs, строка 32 · method

```
TestNode(int value, byte[] padding, IHashedBlobRef<TestNode>[] refs)
```

Границы Ctags · строки 32–37

```
34 Записывает в Value значение value
35 Записывает в Padding значение padding
36 Записывает в Refs значение refs
```

<a id="sym-12335"></a>

## Read

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/StorageClientTests.cs, строка 42 · method

```
Read(IBlobReader reader, BlobSerializerOptions options)
```

AST · строки 42–49

```
44 Объявляет — int value = reader.ReadInt32();
45 Объявляет — byte[] padding = reader.ReadVariableLengthBytes().ToArray();
46 Объявляет — IHashedBlobRef<TestNode>[] refs = reader.ReadVariableLengthArray(() => reader.ReadBlobRef<TestNode>());
48 Возвращает new TestNode(value, padding, refs)
```

<a id="sym-12336"></a>

## Write

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/StorageClientTests.cs, строка 51 · method

```
Write(IBlobWriter writer, TestNode value, BlobSerializerOptions options)
```

AST · строки 51–58

```
53 Вызывает writer.WriteInt32(value.Value)
54 Вызывает writer.WriteVariableLengthBytes(value.Padding)
55 Вызывает writer.WriteVariableLengthArray(value.Refs, x => writer.WriteBlobRef(x))
57 Возвращает TestNode.BlobType
```

<a id="sym-12337"></a>

## TestBasicAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/StorageClientTests.cs, строка 62 · method

```
TestBasicAsync()
```

AST · строки 62–66

```
64 Объявляет — KeyValueStorageNamespace store = KeyValueStorageNamespace.CreateInMemory();
65 Операция — await TestBasicAsync(store)
```

<a id="sym-12338"></a>

## TestBasicBundleV2Async

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/StorageClientTests.cs, строка 69 · method

```
TestBasicBundleV2Async()
```

AST · строки 69–73

```
71 Объявляет — BundleStorageNamespace storeV2 = BundleStorageNamespace.CreateInMemory(NullLogger.Instance);
72 Операция — await TestBasicAsync(storeV2)
```

<a id="sym-12339"></a>

## TestBasicAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/StorageClientTests.cs, строка 75 · method

```
TestBasicAsync(IStorageNamespace store)
```

AST · строки 75–86

```
77 Объявляет — IHashedBlobRef<TestNode> nodeRef;
78 Область использования — await using (IBlobWriter writer = store.CreateBlobWriter())
80   Записывает в nodeRef значение await writer.WriteBlobAsync(new TestNode(123))
82 Операция — await store.AddRefAsync("hello", nodeRef)
84 Объявляет — TestNode output = await store.ReadRefTargetAsync<TestNode>("hello");
85 Вызывает Assert.AreEqual(123, output.Value)
```

<a id="sym-12340"></a>

## PendingRefsAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/StorageClientTests.cs, строка 89 · method

```
PendingRefsAsync()
```

AST · строки 89–110

```
91 Объявляет — await using BundleCache cache = new();
93 Объявляет — BundleStorageNamespace store = BundleStorageNamespace.CreateInMemory(NullLogger.Instance);
95 Объявляет — IHashedBlobRef<TestNode> nodeRef2;
96 Область использования — await using (IBlobWriter writer = store.CreateBlobWriter())
98   Объявляет — IHashedBlobRef<TestNode> nodeRef1 = await writer.WriteBlobAsync(new TestNode(123));
99   Записывает в nodeRef2 значение await writer.WriteBlobAsync(new TestNode(456, nodeRef1))
101 Операция — await store.AddRefAsync("hello", nodeRef2)
103 Объявляет — TestNode output2 = await store.ReadRefTargetAsync<TestNode>("hello");
104 Вызывает Assert.AreEqual(456, output2.Value)
105 Вызывает Assert.AreEqual(1, output2.Refs.Length)
107 Объявляет — TestNode output1 = await output2.Refs[0].ReadBlobAsync();
108 Вызывает Assert.AreEqual(0, output1.Refs.Length)
109 Вызывает Assert.AreEqual(123, output1.Value)
```

<a id="sym-12341"></a>

## PacketFlushAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/StorageClientTests.cs, строка 113 · method

```
PacketFlushAsync()
```

AST · строки 113–162

```
115 Объявляет — await using BundleCache cache = new();
117 Объявляет — BundleOptions bundleOptions = new() { MinCompressionPacketSize = 100, MaxBlobSize = 1024 * 1024, MaxVersion = BundleVersion.LatestV2 };
118 Объявляет — BundleStorageNamespace store = BundleStorageNamespace.CreateInMemory(bundleOptions, NullLogger.Instance);
120 Объявляет — await using IBlobWriter writer = store.CreateBlobWriter();
121 Объявляет — IHashedBlobRef<TestNode> nodeRef1 = await writer.WriteBlobAsync(new TestNode(123) { Padding = new byte[1024] });
122 Операция — await writer.FlushAsync()
123 Объявляет — IHashedBlobRef<TestNode> nodeRef2 = await writer.WriteBlobAsync(new TestNode(456, nodeRef1) { Padding = new byte[1024] });
124 Объявляет — IHashedBlobRef<TestNode> nodeRef3 = await writer.WriteBlobAsync(new TestNode(789, nodeRef2));
127 Объявляет — ExportHandle export1 = (ExportHandle)nodeRef1.Innermost;
128 Объявляет — BundleWriter.PendingPacketHandle packet1 = (BundleWriter.PendingPacketHandle)export1.Packet;
129 Объявляет — BundleWriter.PendingBundleHandle bundle1 = (BundleWriter.PendingBundleHandle)packet1.Bundle;
130 Вызывает Assert.IsNotNull(packet1.FlushedHandle)
131 Вызывает Assert.IsNotNull(bundle1.FlushedHandle)
133 Объявляет — TestNode node1 = await export1.ReadBlobAsync<TestNode>();
134 Вызывает Assert.AreEqual(123, node1.Value)
137 Объявляет — ExportHandle export2 = (ExportHandle)nodeRef2.Innermost;
139 Объявляет — BundleWriter.PendingPacketHandle packet2 = (BundleWriter.PendingPacketHandle)export2.Packet;
140 Вызывает Assert.AreNotEqual(packet1, packet2)
141 Вызывает Assert.IsNotNull(packet2.FlushedHandle)
143 Объявляет — BundleWriter.PendingBundleHandle bundle2 = (BundleWriter.PendingBundleHandle)packet2.Bundle;
144 Вызывает Assert.AreNotEqual(bundle1, bundle2)
145 Вызывает Assert.IsNull(bundle2.FlushedHandle)
147 Объявляет — TestNode node2 = await export2.ReadBlobAsync<TestNode>();
148 Вызывает Assert.AreEqual(456, node2.Value)
151 Объявляет — ExportHandle export3 = (ExportHandle)nodeRef3.Innermost;
153 Объявляет — BundleWriter.PendingPacketHandle packet3 = (BundleWriter.PendingPacketHandle)export3.Packet;
154 Вызывает Assert.AreNotEqual(packet2, packet3)
155 Вызывает Assert.IsNull(packet3.FlushedHandle)
157 Объявляет — BundleWriter.PendingBundleHandle bundle3 = (BundleWriter.PendingBundleHandle)packet3.Bundle;
158 Вызывает Assert.AreEqual(bundle2, bundle3)
160 Объявляет — TestNode node3 = await export3.ReadBlobAsync<TestNode>();
161 Вызывает Assert.AreEqual(789, node3.Value)
```

<a id="sym-12342"></a>

## CreateBasicTreeAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/WorkspaceTests.cs, строка 23 · method

```
CreateBasicTreeAsync(IBlobWriter blobWriter, CancellationToken cancellationToken)
```

AST · строки 23–28

```
25 Объявляет — DirectoryNode rootDir = new();
26 Вызывает rootDir.AddFile("readme.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes, cancellationToken))
27 Возвращает await blobWriter.WriteBlobAsync(rootDir, cancellationToken)
```

<a id="sym-12343"></a>

## AssertContentsEqualAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/WorkspaceTests.cs, строка 30 · method

```
AssertContentsEqualAsync(IHashedBlobRef<DirectoryNode> dirRefA, IHashedBlobRef<DirectoryNode> dirRefB)
```

AST · строки 30–58

```
32 Объявляет — DirectoryNode dirA = await dirRefA.ReadBlobAsync();
33 Объявляет — DirectoryNode dirB = await dirRefB.ReadBlobAsync();
34 Вызывает dirA.DeleteDirectory(".horde")
35 Вызывает dirB.DeleteDirectory(".horde")
37 Вызывает Assert.AreEqual(dirA.Directories.Count, dirB.Directories.Count)
38 Перебор — foreach (DirectoryEntry dirEntryA in dirA.Directories)
40   Объявляет — DirectoryEntry dirEntryB = dirB.GetDirectoryEntry(dirEntryA.Name);
41   Вызывает Assert.AreEqual(dirEntryA.Name, dirEntryB.Name, false)
42   Вызывает Assert.AreEqual(dirEntryA.Length, dirEntryB.Length)
43   Операция — await AssertContentsEqualAsync(dirEntryA.Handle, dirEntryB.Handle)
46 Вызывает Assert.AreEqual(dirA.Files.Count, dirB.Files.Count)
47 Перебор — foreach (FileEntry fileEntryA in dirA.Files)
49   Объявляет — FileEntry fileEntryB = dirB.GetFileEntry(fileEntryA.Name);
50   Вызывает Assert.AreEqual(fileEntryA.Name, fileEntryB.Name, false)
51   Вызывает Assert.AreEqual(fileEntryA.Length, fileEntryB.Length)
53   Объявляет — byte[] dataA = await fileEntryA.ReadAllBytesAsync();
54   Объявляет — byte[] dataB = await fileEntryB.ReadAllBytesAsync();
56   Вызывает Assert.IsTrue(MemoryExtensions.SequenceEqual<byte>(dataA, dataB))
```

<a id="sym-12344"></a>

## CreateTempDirectory

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/WorkspaceTests.cs, строка 60 · method

```
CreateTempDirectory([CallerMemberName] string? callerName = null)
```

AST · строки 60–66

```
62 Объявляет — DirectoryInfo tempDir = new($"temp/{callerName ?? Guid.NewGuid().ToString()}");
63 Вызывает tempDir.Create()
64 Вызывает FileUtils.ForceDeleteDirectoryContents(tempDir)
65 Возвращает tempDir
```

<a id="sym-12345"></a>

## MaterializeManuallyAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/WorkspaceTests.cs, строка 69 · method

```
MaterializeManuallyAsync()
```

AST · строки 69–79

```
71 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
72 Объявляет — IHashedBlobRef<DirectoryNode> input = await CreateBasicTreeAsync(blobWriter, default);
74 Объявляет — DirectoryInfo tempDir = CreateTempDirectory();
75 Операция — await input.ExtractAsync(tempDir, new ExtractOptions(), NullLogger.Instance, default)
77 Объявляет — IHashedBlobRef<DirectoryNode> output = await blobWriter.AddFilesAsync(new DirectoryReference(tempDir), null, null, default);
78 Операция — await AssertContentsEqualAsync(input, output)
```

<a id="sym-12346"></a>

## SyncTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/WorkspaceTests.cs, строка 82 · method

```
SyncTestAsync()
```

AST · строки 82–106

```
84 Объявляет — DirectoryInfo tempDir = CreateTempDirectory();
85 Объявляет — Workspace ws = await Workspace.CreateAsync(new DirectoryReference(tempDir), NullLogger.Instance);
86 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
88 Объявляет — IHashedBlobRef<DirectoryNode> initialState;
90 Объявляет — DirectoryNode rootDir = new();
91 Вызывает rootDir.AddFile("readme.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes))
92 Записывает в initialState значение await blobWriter.WriteBlobAsync(rootDir)
95 Объявляет — WorkspaceSyncStats initialStats = new();
96 Операция — await ws.SyncAsync(WorkspaceLayerId.Default, initialState, null, stats: initialStats)
98 Объявляет — WorkspaceSyncStats updateStats = new();
99 Операция — await ws.SyncAsync(WorkspaceLayerId.Default, initialState, null, stats: updateStats)
100 Вызывает Assert.AreEqual(1, updateStats.NumFilesKept)
101 Вызывает Assert.AreEqual(0, updateStats.NumBytesReused)
102 Вызывает Assert.AreEqual(0, updateStats.NumBytesDownloaded)
104 Объявляет — IHashedBlobRef<DirectoryNode> output = await blobWriter.AddFilesAsync(new DirectoryReference(tempDir), null, null, default);
105 Операция — await AssertContentsEqualAsync(initialState, output)
```

<a id="sym-12347"></a>

## MoveTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/WorkspaceTests.cs, строка 109 · method

```
MoveTestAsync()
```

AST · строки 109–133

```
111 Объявляет — DirectoryInfo tempDir = CreateTempDirectory();
112 Объявляет — Workspace ws = await Workspace.CreateAsync(new DirectoryReference(tempDir), NullLogger.Instance);
113 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
115 Объявляет — IHashedBlobRef<DirectoryNode> initialState;
117 Объявляет — DirectoryNode rootDir = new();
118 Вызывает rootDir.AddFile("readme.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes))
119 Записывает в initialState значение await blobWriter.WriteBlobAsync(rootDir)
121 Операция — await ws.SyncAsync(WorkspaceLayerId.Default, initialState, null)
123 Объявляет — IHashedBlobRef<DirectoryNode> updatedState;
125 Объявляет — DirectoryNode rootDir = new();
126 Вызывает rootDir.AddFile("file2.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes))
127 Записывает в updatedState значение await blobWriter.WriteBlobAsync(rootDir)
129 Операция — await ws.SyncAsync(WorkspaceLayerId.Default, updatedState, null)
131 Объявляет — IHashedBlobRef<DirectoryNode> output = await blobWriter.AddFilesAsync(new DirectoryReference(tempDir), null, null, default);
132 Операция — await AssertContentsEqualAsync(updatedState, output)
```

<a id="sym-12348"></a>

## CopyTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/WorkspaceTests.cs, строка 136 · method

```
CopyTestAsync()
```

AST · строки 136–161

```
138 Объявляет — DirectoryInfo tempDir = CreateTempDirectory();
139 Объявляет — Workspace ws = await Workspace.CreateAsync(new DirectoryReference(tempDir), NullLogger.Instance);
140 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
142 Объявляет — IHashedBlobRef<DirectoryNode> initialState;
144 Объявляет — DirectoryNode rootDir = new();
145 Вызывает rootDir.AddFile("readme.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes))
146 Записывает в initialState значение await blobWriter.WriteBlobAsync(rootDir)
148 Операция — await ws.SyncAsync(WorkspaceLayerId.Default, initialState, null)
150 Объявляет — IHashedBlobRef<DirectoryNode> updatedState;
152 Объявляет — DirectoryNode rootDir = new();
153 Вызывает rootDir.AddFile("file2.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes))
154 Вызывает rootDir.AddFile("file3.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes))
155 Записывает в updatedState значение await blobWriter.WriteBlobAsync(rootDir)
157 Операция — await ws.SyncAsync(WorkspaceLayerId.Default, updatedState, null)
159 Объявляет — IHashedBlobRef<DirectoryNode> output = await blobWriter.AddFilesAsync(new DirectoryReference(tempDir), null, null, default);
160 Операция — await AssertContentsEqualAsync(updatedState, output)
```

<a id="sym-12349"></a>

## LayerTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/WorkspaceTests.cs, строка 164 · method

```
LayerTestAsync()
```

AST · строки 164–225

```
166 Объявляет — DirectoryInfo tempDir = CreateTempDirectory();
167 Объявляет — Workspace ws = await Workspace.CreateAsync(new DirectoryReference(tempDir), NullLogger.Instance);
168 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
170 Объявляет — IHashedBlobRef<DirectoryNode> emptyState;
172 Объявляет — DirectoryNode rootDir = new();
173 Записывает в emptyState значение await blobWriter.WriteBlobAsync(rootDir)
176 Объявляет — IHashedBlobRef<DirectoryNode> initialState;
178 Объявляет — DirectoryNode subDirA = new();
179 Вызывает subDirA.AddFile("hello.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes))
180 Вызывает subDirA.AddFile("world.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, WorldBytes))
181 Объявляет — IHashedBlobRef<DirectoryNode> subDirRefA = await blobWriter.WriteBlobAsync(subDirA);
183 Объявляет — DirectoryNode rootDir = new();
184 Вызывает rootDir.AddDirectory(new DirectoryEntry("A", subDirA.Length, subDirRefA))
185 Записывает в initialState значение await blobWriter.WriteBlobAsync(rootDir)
188 Объявляет — WorkspaceLayerId layerA = new("layer-a");
189 Вызывает ws.AddLayer(layerA)
191 Объявляет — WorkspaceLayerId layerB = new("layer-b");
192 Вызывает ws.AddLayer(layerB)
195 Объявляет — WorkspaceSyncStats stats = new();
196 Операция — await ws.SyncAsync(layerA, initialState, stats: stats)
197 Вызывает Assert.AreEqual(0, stats.NumFilesKept)
198 Вызывает Assert.AreEqual(10, stats.NumBytesDownloaded)
201 Записывает в stats значение new WorkspaceSyncStats()
202 Операция — await ws.SyncAsync(layerB, initialState, stats: stats)
203 Вызывает Assert.AreEqual(2, stats.NumFilesKept)
204 Вызывает Assert.AreEqual(0, stats.NumBytesDownloaded)
207 Записывает в stats значение new WorkspaceSyncStats()
208 Операция — await ws.SyncAsync(layerB, null, stats: stats)
209 Вызывает Assert.AreEqual(0, stats.NumFilesKept)
210 Вызывает Assert.AreEqual(0, stats.NumBytesDownloaded)
213 Объявляет — IHashedBlobRef<DirectoryNode> output = await blobWriter.AddFilesAsync(new DirectoryReference(tempDir), null, null, default);
214 Операция — await AssertContentsEqualAsync(initialState, output)
217 Записывает в stats значение new WorkspaceSyncStats()
218 Операция — await ws.SyncAsync(layerA, null, stats: stats)
219 Вызывает Assert.AreEqual(0, stats.NumFilesKept)
220 Вызывает Assert.AreEqual(0, stats.NumBytesDownloaded)
223 Записывает в output значение await blobWriter.AddFilesAsync(new DirectoryReference(tempDir), null, null, default)
224 Операция — await AssertContentsEqualAsync(emptyState, output)
```

<a id="sym-12350"></a>

## SwapTestAsync

Source/Programs/Shared/EpicGames.Horde.Tests/Storage/WorkspaceTests.cs, строка 228 · method

```
SwapTestAsync()
```

AST · строки 228–270

```
230 Объявляет — DirectoryInfo tempDir = CreateTempDirectory();
231 Объявляет — Workspace ws = await Workspace.CreateAsync(new DirectoryReference(tempDir), NullLogger.Instance);
232 Объявляет — await using MemoryBlobWriter blobWriter = new(new BlobSerializerOptions());
234 Объявляет — IHashedBlobRef<DirectoryNode> initialState;
236 Объявляет — DirectoryNode subDirA = new();
237 Вызывает subDirA.AddFile("hello.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes))
238 Вызывает subDirA.AddFile("world.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, WorldBytes))
239 Объявляет — IHashedBlobRef<DirectoryNode> subDirRefA = await blobWriter.WriteBlobAsync(subDirA);
241 Объявляет — DirectoryNode rootDir = new();
242 Вызывает rootDir.AddDirectory(new DirectoryEntry("A", subDirA.Length, subDirRefA))
243 Вызывает rootDir.AddFile(new FileEntry("B", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes)))
244 Записывает в initialState значение await blobWriter.WriteBlobAsync(rootDir)
246 Операция — await ws.SyncAsync(WorkspaceLayerId.Default, initialState, null)
248 Объявляет — IHashedBlobRef<DirectoryNode> updatedState;
250 Объявляет — DirectoryNode subDirB = new();
251 Вызывает subDirB.AddFile("hello.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes))
252 Вызывает subDirB.AddFile("world.txt", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, WorldBytes))
253 Объявляет — IHashedBlobRef<DirectoryNode> subDirRefB = await blobWriter.WriteBlobAsync(subDirB);
255 Объявляет — DirectoryNode rootDir = new();
256 Вызывает rootDir.AddFile(new FileEntry("A", FileEntryFlags.None, await ChunkedData.CreateAsync(blobWriter, HelloBytes)))
257 Вызывает rootDir.AddDirectory(new DirectoryEntry("B", subDirB.Length, subDirRefB))
258 Записывает в updatedState значение await blobWriter.WriteBlobAsync(rootDir)
261 Объявляет — WorkspaceSyncStats syncStats = new();
262 Операция — await ws.SyncAsync(WorkspaceLayerId.Default, updatedState, stats: syncStats)
264 Объявляет — IHashedBlobRef<DirectoryNode> output = await blobWriter.AddFilesAsync(new DirectoryReference(tempDir), null, null, default);
265 Операция — await AssertContentsEqualAsync(updatedState, output)
267 Вызывает Assert.AreEqual(3, syncStats.NumFilesMoved)
268 Вызывает Assert.AreEqual(0, syncStats.NumBytesReused)
269 Вызывает Assert.AreEqual(0, syncStats.NumBytesDownloaded)
```

<a id="sym-12351"></a>

## CompressAsync

Source/Programs/Shared/EpicGames.Horde.Tests/StorageCompressorTest.cs, строка 21 · method

```
CompressAsync(Stream input, Stream output, CancellationToken cancellationToken = default)
```

AST · строки 21–25

```
23 Операция — await output.WriteAsync(_prefix, cancellationToken)
24 Операция — await input.CopyToAsync(output, cancellationToken)
```

<a id="sym-12352"></a>

## DecompressAsync

Source/Programs/Shared/EpicGames.Horde.Tests/StorageCompressorTest.cs, строка 27 · method

```
DecompressAsync(Stream input, Stream output, CancellationToken cancellationToken = default)
```

AST · строки 27–37

```
29 Объявляет — using MemoryStream ms = new();
30 Объявляет — using BinaryReader reader = new(input);
31 Объявляет — byte[] prefixRead = reader.ReadBytes(_prefix.Length);
32 Если !_prefix.SequenceEqual(prefixRead)
34   Выбрасывает исключение — throw new ArgumentException($"Input stream is not compressed. Missing fake prefix!");
36 Операция — await input.CopyToAsync(output, cancellationToken)
```

<a id="sym-12353"></a>

## CompressAndDecompressAsync

Source/Programs/Shared/EpicGames.Horde.Tests/StorageCompressorTest.cs, строка 44 · method

```
CompressAndDecompressAsync()
```

AST · строки 44–59

```
46 Объявляет — FakeStorageCompressor compressor = new();
47 Объявляет — byte[] uncompressedData = [0x41, 0x42, 0x43];
48 Объявляет — using MemoryStream input = new(uncompressedData);
49 Объявляет — using MemoryStream output = new();
50 Операция — await compressor.CompressAsync(input, output)
51 Объявляет — byte[] compressedData = output.ToArray();
52 Вызывает Assert.IsFalse(compressedData.SequenceEqual(uncompressedData))
54 Объявляет — using MemoryStream input2 = new(compressedData);
55 Объявляет — using MemoryStream output2 = new();
56 Операция — await compressor.DecompressAsync(input2, output2)
57 Объявляет — byte[] decompressedData = output2.ToArray();
58 Вызывает Assert.IsTrue(decompressedData.SequenceEqual(uncompressedData))
```

<a id="sym-12354"></a>

## Test

Source/Programs/Shared/EpicGames.Horde.Tests/Utilities/IntervalJsonConverterTests.cs, строка 23 · method

```
Test()
```

AST · строки 23–43

```
25 Вызывает TestEqual("2w", TimeSpan.FromDays(14))
26 Вызывает TestEqual("2w1d", TimeSpan.FromDays(15))
27 Вызывает TestEqual("5d", TimeSpan.FromDays(5))
28 Вызывает TestEqual("5d4h", TimeSpan.FromDays(5) + TimeSpan.FromHours(4.0))
29 Вызывает TestEqual("5d3m", TimeSpan.FromDays(5) + TimeSpan.FromMinutes(3.0))
30 Вызывает TestEqual("5d4h3m1s", TimeSpan.FromDays(5) + TimeSpan.FromHours(4) + TimeSpan.FromMinutes(3) + TimeSpan.FromSeconds(1))
32 Вызывает TestEqual("2h04m", TimeSpan.FromHours(2) + TimeSpan.FromMinutes(4.0), "2h4m")
33 Вызывает TestEqual("1m30", TimeSpan.FromSeconds(90), "1m30s")
34 Вызывает TestEqual("90s", TimeSpan.FromSeconds(90), "1m30s")
35 Вызывает TestEqual("120s", TimeSpan.FromMinutes(2), "2m")
37 Вызывает TestEqual("00:00:01", TimeSpan.FromSeconds(1.0), "1s")
38 Вызывает TestEqual("00:02:00", TimeSpan.FromMinutes(2.0), "2m")
39 Вызывает TestEqual("03:00:00", TimeSpan.FromHours(3.0), "3h")
41 Вызывает TestInvalid("3")
42 Вызывает TestInvalid("m")
```

<a id="sym-12355"></a>

## TestEqual

Source/Programs/Shared/EpicGames.Horde.Tests/Utilities/IntervalJsonConverterTests.cs, строка 45 · method

```
TestEqual(string text, TimeSpan time)
```

AST · строки 45–48

```
47 Вызывает TestEqual(text, time, text)
```

<a id="sym-12356"></a>

## TestEqual

Source/Programs/Shared/EpicGames.Horde.Tests/Utilities/IntervalJsonConverterTests.cs, строка 50 · method

```
TestEqual(string text, TimeSpan time, string finalText)
```

AST · строки 50–60

```
52 Объявляет — string json = $"{{\"Time\":\"{text}\"}}";
54 Объявляет — TestClass? output = JsonSerializer.Deserialize<TestClass>(json, _options);
55 Вызывает Assert.IsNotNull(output)
56 Вызывает Assert.AreEqual(time, output.Time)
58 Объявляет — string serializedText = JsonSerializer.Serialize(output, _options);
59 Вызывает Assert.AreEqual($"{{\"Time\":\"{finalText}\"}}", serializedText)
```

<a id="sym-12357"></a>

## TestInvalid

Source/Programs/Shared/EpicGames.Horde.Tests/Utilities/IntervalJsonConverterTests.cs, строка 62 · method

```
TestInvalid(string text)
```

AST · строки 62–65

```
64 Вызывает Assert.ThrowsExactly<JsonException>(() => JsonSerializer.Deserialize<TestClass>(text, _options))
```

<a id="sym-12358"></a>

## TestTimeSpan

Source/Programs/Shared/EpicGames.Horde.Tests/Utilities/TimeOfDayJsonConverterTests.cs, строка 19 · method

```
TestTimeSpan(string time, int hours, int minutes)
```

AST · строки 19–24

```
21 Объявляет — TimeSpan span = TimeOfDayJsonConverter.Parse(time);
22 Вызывает Assert.AreEqual(hours, span.Hours)
23 Вызывает Assert.AreEqual(minutes, span.Minutes)
```

<a id="sym-12359"></a>

## FailOnErrorLogger

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 22 · method

```
FailOnErrorLogger(Action<string> failAction)
```

Границы Ctags · строки 22–34

```
24 Вложенное определение — public IDisposable? BeginScope<TState>(TState state) where TState : notnull => null;
25 Вложенное определение — public bool IsEnabled(LogLevel logLevel) => true;
27 Вложенное определение — public void Log<TState>(LogLevel logLevel, EventId eventId, TState state, Exception? exception, Func<TState, Exception?, string> formatter)
```

<a id="sym-12360"></a>

## WindowsTokenStoreTests

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 48 · method

```
WindowsTokenStoreTests()
```

Границы Ctags · строки 48–54

```
50 Записывает в _tempDir значение Path.Combine(Path.GetTempPath(), $"WindowsTokenStoreTests_{Guid.NewGuid():N}")
51 Вызывает Directory.CreateDirectory(_tempDir)
52 Записывает в _storePath значение Path.Combine(_tempDir, "oidcTokenStore.dat")
53 Записывает в _logger значение new FailOnErrorLogger<WindowsTokenStore>(msg => Assert.Fail(msg))
```

<a id="sym-12361"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 56 · method

```
Dispose()
```

AST · строки 56–66

```
58 Защищённый блок — try
60   Вызывает Directory.Delete(_tempDir, true)
62   Обработчик исключения — catch
```

<a id="sym-12362"></a>

## CreateStore

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 68 · method

```
CreateStore()
```

AST · строки 68–68

```
68 Результат выражения — new(_logger, _storePath)
```

<a id="sym-12363"></a>

## AddAndGet_RoundTrip

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 77 · method

```
AddAndGet_RoundTrip()
```

AST · строки 77–93

```
79 Если !IsWindows
81   Вызывает Assert.Inconclusive("Windows-only test (requires DPAPI).")
84 Объявляет — using WindowsTokenStore store = CreateStore();
85 Вызывает store.AddRefreshToken("myProvider", "secret-refresh-token-123")
87 Вызывает Assert.IsTrue(File.Exists(_storePath), "Store file should exist after AddRefreshToken.")
90 Объявляет — using WindowsTokenStore store2 = CreateStore();
91 Вызывает Assert.IsTrue(store2.TryGetRefreshToken("myProvider", out string? token))
92 Вызывает Assert.AreEqual("secret-refresh-token-123", token)
```

<a id="sym-12364"></a>

## MultipleProviders_Coexist

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 99 · method

```
MultipleProviders_Coexist()
```

AST · строки 99–115

```
101 Если !IsWindows
103   Вызывает Assert.Inconclusive("Windows-only test (requires DPAPI).")
106 Объявляет — using WindowsTokenStore store = CreateStore();
107 Вызывает store.AddRefreshToken("providerA", "tokenA")
108 Вызывает store.AddRefreshToken("providerB", "tokenB")
110 Объявляет — using WindowsTokenStore store2 = CreateStore();
111 Вызывает Assert.IsTrue(store2.TryGetRefreshToken("providerA", out string? a))
112 Вызывает Assert.AreEqual("tokenA", a)
113 Вызывает Assert.IsTrue(store2.TryGetRefreshToken("providerB", out string? b))
114 Вызывает Assert.AreEqual("tokenB", b)
```

<a id="sym-12365"></a>

## AddRefreshToken_Overwrite_ReplacesOldValue

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 121 · method

```
AddRefreshToken_Overwrite_ReplacesOldValue()
```

AST · строки 121–135

```
123 Если !IsWindows
125   Вызывает Assert.Inconclusive("Windows-only test (requires DPAPI).")
128 Объявляет — using WindowsTokenStore store = CreateStore();
129 Вызывает store.AddRefreshToken("prov", "old-token")
130 Вызывает store.AddRefreshToken("prov", "new-token")
132 Объявляет — using WindowsTokenStore store2 = CreateStore();
133 Вызывает Assert.IsTrue(store2.TryGetRefreshToken("prov", out string? token))
134 Вызывает Assert.AreEqual("new-token", token)
```

<a id="sym-12366"></a>

## TryGetRefreshToken_MissingProvider_ReturnsFalse

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 141 · method

```
TryGetRefreshToken_MissingProvider_ReturnsFalse()
```

AST · строки 141–150

```
143 Если !IsWindows
145   Вызывает Assert.Inconclusive("Windows-only test (requires DPAPI).")
148 Объявляет — using WindowsTokenStore store = CreateStore();
149 Вызывает Assert.IsFalse(store.TryGetRefreshToken("nonexistent", out _))
```

<a id="sym-12367"></a>

## TryGetRefreshToken_NoFile_ReturnsFalse

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 156 · method

```
TryGetRefreshToken_NoFile_ReturnsFalse()
```

AST · строки 156–166

```
158 Если !IsWindows
160   Вызывает Assert.Inconclusive("Windows-only test (requires DPAPI).")
163 Вызывает Assert.IsFalse(File.Exists(_storePath))
164 Объявляет — using WindowsTokenStore store = CreateStore();
165 Вызывает Assert.IsFalse(store.TryGetRefreshToken("any", out _))
```

<a id="sym-12368"></a>

## TryGetRefreshToken_CorruptJson_ReturnsFalse

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 173 · method

```
TryGetRefreshToken_CorruptJson_ReturnsFalse()
```

AST · строки 173–185

```
175 Если !IsWindows
177   Вызывает Assert.Inconclusive("Windows-only test (requires DPAPI).")
180 Вызывает Directory.CreateDirectory(Path.GetDirectoryName(_storePath)!)
181 Вызывает File.WriteAllText(_storePath, "{{not valid json!!")
183 Объявляет — using WindowsTokenStore store = CreateStore();
184 Вызывает Assert.IsFalse(store.TryGetRefreshToken("anyProvider", out _))
```

<a id="sym-12369"></a>

## TryGetRefreshToken_CorruptBase64Entry_SkipsCorruptProvider

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 192 · method

```
TryGetRefreshToken_CorruptBase64Entry_SkipsCorruptProvider()
```

AST · строки 192–218

```
194 Если !IsWindows
196   Вызывает Assert.Inconclusive("Windows-only test (requires DPAPI).")
200 Объявляет — using WindowsTokenStore store = CreateStore();
201 Вызывает store.AddRefreshToken("good", "valid-token")
204 Объявляет — string json = File.ReadAllText(_storePath);
205 Объявляет — WindowsTokenStoreState? state = JsonSerializer.Deserialize(json, WindowsTokenStoreStateContext.Default.WindowsTokenStoreState);
206 Вызывает Assert.IsNotNull(state)
207 Записывает в state!.Providers["corrupt"] значение "not-valid-base64!!!"
208 Объявляет — string corrupted = JsonSerializer.Serialize(state, WindowsTokenStoreStateContext.Default.WindowsTokenStoreState);
209 Вызывает File.WriteAllText(_storePath, corrupted)
212 Объявляет — using WindowsTokenStore store2 = CreateStore();
213 Вызывает Assert.IsTrue(store2.TryGetRefreshToken("good", out string? token))
214 Вызывает Assert.AreEqual("valid-token", token)
217 Вызывает Assert.IsFalse(store2.TryGetRefreshToken("corrupt", out _))
```

<a id="sym-12370"></a>

## AddRefreshToken_ReadOnlyFile_DoesNotThrow

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 225 · method

```
AddRefreshToken_ReadOnlyFile_DoesNotThrow()
```

AST · строки 225–254

```
227 Если !IsWindows
229   Вызывает Assert.Inconclusive("Windows-only test (requires DPAPI).")
233 Объявляет — using WindowsTokenStore store = CreateStore();
234 Вызывает store.AddRefreshToken("prov", "original")
237 Вызывает File.SetAttributes(_storePath, FileAttributes.ReadOnly)
238 Защищённый блок — try
242   Объявляет — using WindowsTokenStore store2 = new(NullLogger<WindowsTokenStore>.Instance, _storePath);
243   Вызывает store2.AddRefreshToken("prov", "updated")
246   Объявляет — using WindowsTokenStore store3 = CreateStore();
247   Вызывает Assert.IsTrue(store3.TryGetRefreshToken("prov", out string? token))
248   Вызывает Assert.AreEqual("original", token)
250 finally
252   Вызывает File.SetAttributes(_storePath, FileAttributes.Normal)
```

<a id="sym-12371"></a>

## RoundTrip_SerializeDeserialize

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 264 · method

```
RoundTrip_SerializeDeserialize()
```

AST · строки 264–276

```
266 Объявляет — byte[] bytesA = [1, 2, 3, 4];
267 Объявляет — byte[] bytesB = [10, 20, 30];
268 Объявляет — WindowsTokenStoreState state = new(new Dictionary<string, string> { ["providerA"] = Convert.ToBase64String(bytesA), ["providerB"] = Convert.ToBase64String(bytesB) });
270 Объявляет — string json = JsonSerializer.Serialize(state, WindowsTokenStoreStateContext.Default.WindowsTokenStoreState);
271 Объявляет — WindowsTokenStoreState? deserialized = JsonSerializer.Deserialize(json, WindowsTokenStoreStateContext.Default.WindowsTokenStoreState);
273 Вызывает Assert.IsNotNull(deserialized)
274 Вызывает CollectionAssert.AreEqual(bytesA, Convert.FromBase64String(deserialized!.Providers["providerA"]))
275 Вызывает CollectionAssert.AreEqual(bytesB, Convert.FromBase64String(deserialized.Providers["providerB"]))
```

<a id="sym-12372"></a>

## Deserialize_InvalidJson_ReturnsNull

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 279 · method

```
Deserialize_InvalidJson_ReturnsNull()
```

AST · строки 279–292

```
281 Объявляет — WindowsTokenStoreState? result = null;
282 Защищённый блок — try
284   Записывает в result значение JsonSerializer.Deserialize("not valid json{{{", WindowsTokenStoreStateContext.Default.WindowsTokenStoreState)
286   Обработчик исключения — catch (JsonException)
291 Вызывает Assert.IsNull(result)
```

<a id="sym-12373"></a>

## SuccessResult

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 303 · method

```
SuccessResult(string accessToken = "newAccess", string refreshToken = "newRefresh")
```

AST · строки 303–306

```
303 Результат выражения — new(IsError: false, Error: null, ErrorDescription: null, AccessToken: accessToken, RefreshToken: refreshToken, AccessTokenExpiration: DateTimeOffset.UtcNow.AddHours(1))
```

<a id="sym-12374"></a>

## RefreshToken_StoreWriteFails_StillReturnsTokenAsync

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 313 · method

```
RefreshToken_StoreWriteFails_StillReturnsTokenAsync()
```

AST · строки 313–333

```
315 Объявляет — using FailingTokenStore store = new();
316 Вызывает store.AddRefreshToken(Provider, "initialToken")
318 Объявляет — int callCount = 0;
319 Объявляет — using TestableOidcTokenClient client = new(Provider, store, _ => { callCount++; store.SetDropWrites(true); return SuccessResult("access1", "rotatedToken"); });
326 Объявляет — IOidcTokenInfo? result = await client.TryGetAccessTokenAsync(CancellationToken.None);
328 Вызывает Assert.IsNotNull(result)
329 Вызывает Assert.AreEqual("access1", result!.AccessToken)
330 Вызывает Assert.AreEqual(1, callCount)
331 Вызывает Assert.IsTrue(store.TryGetRefreshToken(Provider, out string? storedToken))
332 Вызывает Assert.AreEqual("initialToken", storedToken, "Write was silently dropped; old token should remain.")
```

<a id="sym-12375"></a>

## TryGetAccessToken_EmptyStore_ThrowsNotLoggedInAsync

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 336 · method

```
TryGetAccessToken_EmptyStore_ThrowsNotLoggedInAsync()
```

AST · строки 336–343

```
338 Объявляет — using FailingTokenStore store = new();
339 Объявляет — using TestableOidcTokenClient client = new(Provider, store, _ => SuccessResult());
341 Операция — await Assert.ThrowsExactlyAsync<NotLoggedInException>( () => client.TryGetAccessTokenAsync(CancellationToken.None))
```

<a id="sym-12376"></a>

## TryGetRefreshToken

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 357 · method

```
TryGetRefreshToken(string oidcProvider, out string refreshToken)
```

AST · строки 357–367

```
359 Если !_tokens.TryGetValue(oidcProvider, out string? result)
361   Записывает в refreshToken значение ""
362   Возвращает false
365 Записывает в refreshToken значение result
366 Возвращает true
```

<a id="sym-12377"></a>

## AddRefreshToken

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 369 · method

```
AddRefreshToken(string oidcProvider, string refreshToken)
```

AST · строки 369–375

```
371 Если !_dropWrites
373   Записывает в _tokens[oidcProvider] значение refreshToken
```

<a id="sym-12378"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde.Tests/WindowsTokenStoreTests.cs, строка 377 · method

```
Dispose()
```

AST · строки 377–379

```
378 Пустое тело функции.
```

<a id="sym-12379"></a>

## AccountId

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountId.cs, строка 17 · method

```
AccountId(BinaryId Id)
```

Границы Ctags · строки 17–40

```
20 Вложенное определение — public static AccountId Parse(string text) => new(BinaryId.Parse(text));
23 Вложенное определение — public static bool TryParse(ReadOnlySpan<char> text, out AccountId result)
39 Вложенное определение — public override string ToString() => Id.ToString();
```

<a id="sym-12380"></a>

## CreateAccountRequest

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 21 · method

```
CreateAccountRequest(string Name, string Login, List<AccountClaimMessage> Claims, string? Description, string? Email, string? Password, bool? Enabled)
```

Комментарий исходника

```
<summary>
Creates a new user account
</summary>
<param name="Name">Name of the user</param>
<param name="Login">Perforce login identifier</param>
<param name="Claims">Claims for the user</param>
<param name="Description">Description for the account</param>
<param name="Email">User's email address</param>
<param name="Password">Password for the user</param>
<param name="Enabled">Whether the account is enabled</param>
```

<a id="sym-12381"></a>

## CreateAdminAccountRequest

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 27 · method

```
CreateAdminAccountRequest(string Password)
```

Комментарий исходника

```
<summary>
Creates the admin account
</summary>
<param name="Password">Password for the user</param>
```

<a id="sym-12382"></a>

## CreateAccountResponse

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 33 · method

```
CreateAccountResponse(AccountId Id)
```

Комментарий исходника

```
<summary>
Response from the request to create a new user account
</summary>
<param name="Id">The created account id</param>
```

<a id="sym-12383"></a>

## UpdateAccountRequest

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 46 · method

```
UpdateAccountRequest(string? Name, string? Login, List<AccountClaimMessage>? Claims, string? Description, string? Email, string? SecretToken, string? Password, bool? Enabled)
```

Комментарий исходника

```
<summary>
Update request for a user account
</summary>
<param name="Name">Name of the user</param>
<param name="Login">Perforce login identifier</param>
<param name="Claims">Claims for the user</param>
<param name="Description">Description for the account</param>
<param name="Email">User's email address</param>
<param name="SecretToken">Optional secret token for API access</param>
<param name="Password">Password for the user</param>
<param name="Enabled">Whether the account is enabled</param>
```

<a id="sym-12384"></a>

## UpdateCurrentAccountRequest

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 53 · method

```
UpdateCurrentAccountRequest(string? OldPassword, string? NewPassword)
```

Комментарий исходника

```
<summary>
Update request for the current user account
</summary>
<param name="OldPassword">Old password for the user</param>
<param name="NewPassword">New password for the user</param>
```

<a id="sym-12385"></a>

## GetAccountResponse

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 65 · method

```
GetAccountResponse(AccountId Id, string Name, string Login, List<AccountClaimMessage> Claims, string? Description, string? Email, bool Enabled)
```

Комментарий исходника

```
<summary>
Creates a new user account
</summary>
<param name="Id">Id of the account</param>
<param name="Name">Name of the user</param>
<param name="Login">Perforce login identifier</param>
<param name="Claims">Claims for the user</param>
<param name="Description">Description for the account</param>
<param name="Email">User's email address</param>
<param name="Enabled">Whether the account is enabled</param>
```

<a id="sym-12386"></a>

## AccountClaimMessage

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 72 · method

```
AccountClaimMessage(string Type, string Value)
```

Комментарий исходника

```
<summary>
Message describing a claim for an account
</summary>
<param name="Type">Claim type</param>
<param name="Value">Value of the claim</param>
```

<a id="sym-12387"></a>

## DashboardLoginRequest

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 80 · method

```
DashboardLoginRequest(string Username, string? Password, string? ReturnUrl)
```

Комментарий исходника

```
<summary>
Dashboard login request
</summary>
<param name="Username">Username</param>
<param name="Password">Password</param>
<param name="ReturnUrl">Url to return to upon success</param>
```

<a id="sym-12388"></a>

## GetAccountEntitlementsResponse

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 87 · method

```
GetAccountEntitlementsResponse(bool Administrator, List<GetAccountScopeEntitlementsResponse> Scopes)
```

Комментарий исходника

```
<summary>
Gets all entitlements for an account
</summary>
<param name="Administrator">Whether the user is an administrator</param>
<param name="Scopes">List of scopes with entitlements</param>
```

<a id="sym-12389"></a>

## GetAccountScopeEntitlementsResponse

Source/Programs/Shared/EpicGames.Horde/Accounts/AccountMessages.cs, строка 94 · method

```
GetAccountScopeEntitlementsResponse(string Name, List<AclAction> Actions)
```

Комментарий исходника

```
<summary>
Creates a new user account
</summary>
<param name="Name">Name of the scope</param>
<param name="Actions">Actions for this scope</param>
```

<a id="sym-12390"></a>

## AclAction

Source/Programs/Shared/EpicGames.Horde/Acls/AclAction.cs, строка 19 · method

```
AclAction(string Name)
```

Границы Ctags · строки 19–23

```
22 Вложенное определение — public override string ToString() => Name;
```

<a id="sym-12391"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Acls/AclAction.cs, строка 31 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 31–31

```
31 Результат выражения — new(reader.GetString()!)
```

<a id="sym-12392"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Acls/AclAction.cs, строка 34 · method

```
Write(Utf8JsonWriter writer, AclAction value, JsonSerializerOptions options)
```

AST · строки 34–34

```
34 Результат выражения — writer.WriteStringValue(value.Name)
```

<a id="sym-12393"></a>

## AclScopeName

Source/Programs/Shared/EpicGames.Horde/Acls/AclScopeName.cs, строка 19 · method

```
AclScopeName(string Text)
```

Границы Ctags с фрагментами · строки 19–43

```
24 Объявляет — public static AclScopeName Root
24 Фрагмент с неоднозначным синтаксисом — { get; } =
24 Операция — new AclScopeName("horde")
31 Вложенное определение — public AclScopeName Append(string name)
35 Вложенное определение — public bool Equals(AclScopeName other)
39 Вложенное определение — public override int GetHashCode() => (Text ?? String.Empty).GetHashCode(StringComparison.Ordinal);
42 Вложенное определение — public override string ToString() => Text;
```

<a id="sym-12394"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Acls/AclScopeName.cs, строка 51 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 51–51

```
51 Результат выражения — new(reader.GetString() ?? String.Empty)
```

<a id="sym-12395"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Acls/AclScopeName.cs, строка 54 · method

```
Write(Utf8JsonWriter writer, AclScopeName value, JsonSerializerOptions options)
```

AST · строки 54–54

```
54 Результат выражения — writer.WriteStringValue(value.Text)
```

<a id="sym-12396"></a>

## AgentId

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 30 · method

```
AgentId(string name)
```

Границы Ctags · строки 30–74

```
32 Если name.Length == 0
34   Выбрасывает исключение — throw new ArgumentException("Agent name may not be empty");
37 Объявляет — char[] result = new char[name.Length];
38 Цикл — for (int idx = 0; idx < name.Length; idx++)
40   Объявляет — char character = name[idx];
41   Если (character >= 'A' && character <= 'Z') || (character >= '0' && character <= '9') || character == '_' || character == '-'
43     Записывает в result[idx] значение character
45   Иначе
45     Если character >= 'a' && character <= 'z'
47       Записывает в result[idx] значение (char)('A' + (character - 'a'))
49     Иначе
49       Если character == '.'
51         Если idx == 0
53           Выбрасывает исключение — throw new ArgumentException("Agent name may not begin with the '.' character");
55         Иначе
55           Если idx == name.Length - 1
57             Выбрасывает исключение — throw new ArgumentException("Agent name may not end with the '.' character");
59           Иначе
59             Если name[idx - 1] == '.'
61               Выбрасывает исключение — throw new ArgumentException("Agent name may not contain two consecutive '.' characters");
64             Иначе
65               Записывает в result[idx] значение character
69       Иначе
70         Выбрасывает исключение — throw new ArgumentException($"Character '{character}' in agent '{name}' is invalid");
73 Записывает в _name значение new string(result)
```

<a id="sym-12397"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 83 · method

```
GetHashCode()
```

AST · строки 83–86

```
85 Возвращает (_name ?? String.Empty).GetHashCode(StringComparison.Ordinal)
```

<a id="sym-12398"></a>

## Equals

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 93 · method

```
Equals(AgentId other)
```

AST · строки 93–96

```
95 Возвращает String.Equals(_name, other._name, StringComparison.Ordinal)
```

<a id="sym-12399"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 99 · method

```
ToString()
```

AST · строки 99–102

```
101 Возвращает _name ?? String.Empty
```

<a id="sym-12400"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 105 · method

```
operator ==(AgentId left, AgentId right)
```

AST C# · строки 105–106

```
106 Результат выражения — left.Equals(right)
```

<a id="sym-12401"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 108 · method

```
operator !=(AgentId left, AgentId right)
```

AST C# · строки 108–109

```
109 Результат выражения — !left.Equals(right)
```

<a id="sym-12402"></a>

## operator <

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 111 · method

```
operator <(AgentId left, AgentId right)
```

AST C# · строки 111–112

```
112 Результат выражения — left.CompareTo(right) < 0
```

<a id="sym-12403"></a>

## operator >=

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 120 · method

```
operator >=(AgentId left, AgentId right)
```

AST C# · строки 120–121

```
121 Результат выражения — left.CompareTo(right) >= 0
```

<a id="sym-12404"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 168 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 168–168

```
168 Результат выражения — new(reader.GetString() ?? String.Empty)
```

<a id="sym-12405"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Agents/AgentId.cs, строка 171 · method

```
Write(Utf8JsonWriter writer, AgentId value, JsonSerializerOptions options)
```

AST · строки 171–171

```
171 Результат выражения — writer.WriteStringValue(value.ToString())
```

<a id="sym-12406"></a>

## GetAgentLeaseResponse

Source/Programs/Shared/EpicGames.Horde/Agents/AgentMessages.cs, строка 78 · method

```
GetAgentLeaseResponse(LeaseId Id, LeaseId? ParentId, AgentId? AgentId, double? AgentRate, string Name, LogId? LogId, DateTime StartTime, DateTime? FinishTime, bool Executing, Dictionary<string, string>? Details, LeaseOutcome? Outcome, string[] OutcomeReasons, long? OutcomeReasonsFlags, LeaseState? State)
```

Комментарий исходника

```
<summary>
Response for queries to find a particular lease within an agent
</summary>
<param name="Id"> Identifier for the lease </param>
<param name="ParentId"> Identifier for the parent lease. Used to terminate hierarchies of leases. </param>
<param name="AgentId"> The agent id </param>
<param name="AgentRate"> Cost of this agent, per hour </param>
<param name="Name"> Name of the lease </param>
<param name="LogId"> Log id for this lease </param>
<param name="StartTime"> Time at which the lease started (UTC) </param>
<param name="FinishTime"> Time at which the lease started (UTC) </param>
<param name="Executing"> Whether this lease has started executing on the agent yet </param>
<param name="Details"> Details of the payload being executed </param>
<param name="Outcome"> Outcome of the lease </param>
<param name="OutcomeReasons">List of outcome reasons, in string form</param>
<param name="OutcomeReasonsFlags">Outcome reasons as a uint64 (bit flags)</param>
<param name="State"> State of the lease (for AgentLeases) </param>
```

<a id="sym-12407"></a>

## GetAgentWorkspaceResponse

Source/Programs/Shared/EpicGames.Horde/Agents/AgentMessages.cs, строка 92 · method

```
GetAgentWorkspaceResponse(string? Cluster, string? UserName, string Identifier, string Stream, List<string>? View, bool BIncremental, string? Method, long? MinScratchSpace, long? ConformDiskFreeSpace)
```

Комментарий исходника

```
<summary>
Information about a workspace synced on an agent
</summary>
<param name="Cluster"> The Perforce server and port to connect to </param>
<param name="UserName"> User to log into Perforce with (eg. buildmachine) </param>
<param name="Identifier"> Identifier to distinguish this workspace from other workspaces </param>
<param name="Stream"> The stream to sync </param>
<param name="View"> Custom view for the workspace </param>
<param name="BIncremental"> Whether to use an incremental workspace </param>
<param name="Method"> Method to use when syncing/materializing data from Perforce </param>
<param name="MinScratchSpace">Minimum disk space that must be available *after* syncing this workspace (in megabytes)</param>
<param name="ConformDiskFreeSpace">Threshold for when to trigger an automatic conform of agent. Measured in megabytes free on disk</param>
```

<a id="sym-12408"></a>

## GetAgentResponse

Source/Programs/Shared/EpicGames.Horde/Agents/AgentMessages.cs, строка 124 · method

```
GetAgentResponse(AgentId Id, string Name, bool Enabled, AgentStatus Status, double? Rate, SessionId? SessionId, bool Ephemeral, bool Online, bool Deleted, bool PendingConform, bool PendingFullConform, bool PendingRestart, bool PendingShutdown, string LastShutdownReason, DateTime LastConformTime, int? ConformAttemptCount, DateTime? NextConformTime, string? Version, List<string> Properties, Dictionary<string, int> Resources, DateTime? UpdateTime, DateTime? LastOnlineTime, List<string>? Pools, object? Capabilities, List<GetAgentLeaseResponse> Leases, List<GetAgentWorkspaceResponse> Workspaces, string? Comment)
```

Комментарий исходника

```
<summary>
Information about an agent
</summary>
<param name="Id">The agent's unique ID</param>
<param name="Name">Friendly name of the agent</param>
<param name="Enabled">Whether the agent is currently enabled</param>
<param name="Status">Status of the agent</param>
<param name="Rate">Cost estimate per-hour for this agent</param>
<param name="SessionId">The current session id</param>
<param name="Ephemeral">Whether the agent is ephemeral</param>
<param name="Online">Whether the agent is currently online</param>
<param name="Deleted">Whether this agent has expired</param>
<param name="PendingConform">Whether a conform job is pending</param>
<param name="PendingFullConform">Whether a full conform job is pending</param>
<param name="PendingRestart">Whether a restart is pending</param>
<param name="PendingShutdown">Whether a shutdown is pending</param>
<param name="LastShutdownReason">The reason for the last shutdown</param>
<param name="LastConformTime">Last time a conform was attempted</param>
<param name="ConformAttemptCount">Number of times a conform has been attempted</param>
<param name="NextConformTime">Last time a conform was attempted</param>
<param name="Version">The current client version</param>
<param name="Properties">Properties for the agent</param>
<param name="Resources">Resources for the agent</param>
<param name="UpdateTime">Last update time of this agent</param>
<param name="LastOnlineTime">Last time that the agent was online</param>
<param name="Pools">Pools for this agent</param>
<param name="Capabilities">Capabilities of this agent</param>
<param name="Leases">Array of active leases.</param>
<param name="Workspaces">Current workspaces synced on the agent</param>
<param name="Comment">Comment for this agent</param>
```

<a id="sym-12409"></a>

## GetAgentTelemetryResponse

Source/Programs/Shared/EpicGames.Horde/Agents/AgentMessages.cs, строка 129 · method

```
GetAgentTelemetryResponse(List<GetAgentTelemetrySampleResponse> Samples)
```

Комментарий исходника

```
<summary>
Telemetry data for an agent
</summary>
```

<a id="sym-12410"></a>

## GetAgentTelemetrySampleResponse

Source/Programs/Shared/EpicGames.Horde/Agents/AgentMessages.cs, строка 134 · method

```
GetAgentTelemetrySampleResponse(DateTime Time, float UserCpu, float IdleCpu, float SystemCpu, int FreeRam, int UsedRam, int TotalRam, long WorkingFreeDisk, long WorkingTotalDisk, long SystemFreeDisk, long SystemTotalDisk)
```

Комментарий исходника

```
<summary>
Telemetry data sample
</summary>
```

<a id="sym-12411"></a>

## GetPendingAgentsResponse

Source/Programs/Shared/EpicGames.Horde/Agents/Enrollment/EnrollmentMessages.cs, строка 10 · method

```
GetPendingAgentsResponse(List<GetPendingAgentResponse> Agents)
```

Комментарий исходника

```
<summary>
Updates an existing lease
</summary>
```

<a id="sym-12412"></a>

## GetPendingAgentResponse

Source/Programs/Shared/EpicGames.Horde/Agents/Enrollment/EnrollmentMessages.cs, строка 18 · method

```
GetPendingAgentResponse(string Key, string HostName, string Description)
```

Комментарий исходника

```
<summary>
Information about an agent pending admission to the farm
</summary>
<param name="Key">Unique key used to identify this agent</param>
<param name="HostName">Agent host name</param>
<param name="Description">Description for the agent</param>
```

<a id="sym-12413"></a>

## ApproveAgentsRequest

Source/Programs/Shared/EpicGames.Horde/Agents/Enrollment/EnrollmentMessages.cs, строка 24 · method

```
ApproveAgentsRequest(List<ApproveAgentRequest> Agents)
```

Комментарий исходника

```
<summary>
Approve an agent for admission to the farm
</summary>
<param name="Agents">Agents to approve</param>
```

<a id="sym-12414"></a>

## ApproveAgentRequest

Source/Programs/Shared/EpicGames.Horde/Agents/Enrollment/EnrollmentMessages.cs, строка 31 · method

```
ApproveAgentRequest(string Key, AgentId? AgentId)
```

Комментарий исходника

```
<summary>
Approve an agent for admission to the farm
</summary>
<param name="Key">Unique key for identifying the machine</param>
<param name="AgentId">Agent id to use for the machine. Set to null to use the default.</param>
```

<a id="sym-12415"></a>

## LeaseId

Source/Programs/Shared/EpicGames.Horde/Agents/Leases/LeaseId.cs, строка 16 · method

```
LeaseId(BinaryId Id)
```

Границы Ctags · строки 16–39

```
19 Вложенное определение — public static bool TryParse(string text, out LeaseId leaseId)
35 Вложенное определение — public static LeaseId Parse(string text) => new(BinaryId.Parse(text));
38 Вложенное определение — public override string ToString() => Id.ToString();
```

<a id="sym-12416"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 28 · method

```
ToString()
```

AST · строки 28–31

```
30 Возвращает $"User={User,5:F1}% System={System,5:F1}% Idle={Idle,5:F1}%"
```

<a id="sym-12417"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 60 · method

```
ToString()
```

AST · строки 60–63

```
62 Возвращает $"Total={Total} kB, Available={Available} kB, Used={Used} kB, UsedPct={UsedPercentage * 100.0:F1} %"
```

<a id="sym-12418"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 82 · method

```
ToString()
```

AST · строки 82–85

```
84 Возвращает $"Total={TotalSize} kB, Free={FreeSpace}"
```

<a id="sym-12419"></a>

## Subtract

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 111 · method

```
Subtract(CpuTimeMetrics other)
```

AST · строки 111–114

```
113 Возвращает new CpuTimeMetrics { User = User - other.User, System = System - other.System, Idle = Idle - other.Idle }
```

<a id="sym-12420"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 117 · method

```
ToString()
```

AST · строки 117–120

```
119 Возвращает $"User={(int)User.TotalMilliseconds} System={(int)System.TotalMilliseconds} Idle={(int)Idle.TotalMilliseconds}"
```

<a id="sym-12421"></a>

## GetCpu

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 132 · method

```
GetCpu()
```

Комментарий исходника

```
<summary>
Get CPU usage metrics
</summary>
<returns>An object with CPU usage metrics</returns>
```

<a id="sym-12422"></a>

## GetCpuTime

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 138 · method

```
GetCpuTime()
```

Комментарий исходника

```
<summary>
Get cumulative CPU time spent since system start
</summary>
<returns>An object with CPU time metrics</returns>
```

<a id="sym-12423"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 144 · method

```
GetMemory()
```

Комментарий исходника

```
<summary>
Get memory usage metrics
</summary>
<returns>An object with memory usage metrics</returns>
```

<a id="sym-12424"></a>

## GetWorkingDisk

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 150 · method

```
GetWorkingDisk()
```

Комментарий исходника

```
<summary>
Gets Working HDD metrics
</summary>
<returns>An object with disk usage metrics</returns>
```

<a id="sym-12425"></a>

## GetSystemDisk

Source/Programs/Shared/EpicGames.Horde/Agents/Metrics/Metrics.cs, строка 156 · method

```
GetSystemDisk()
```

Комментарий исходника

```
<summary>
Gets System HDD metrics
</summary>
<returns>An object with disk usage metrics</returns>
```

<a id="sym-12426"></a>

## PoolId

Source/Programs/Shared/EpicGames.Horde/Agents/Pools/PoolId.cs, строка 18 · method

```
PoolId(StringId Id)
```

AST · строки 18–32

```
23 Инициализирует — : this(new StringId(id))
24 Пустое тело функции.
```

<a id="sym-12427"></a>

## SessionId

Source/Programs/Shared/EpicGames.Horde/Agents/Sessions/SessionId.cs, строка 16 · method

```
SessionId(BinaryId Id)
```

Границы Ctags с фрагментами · строки 16–43

```
21 Объявляет — public static SessionId Empty
21 Фрагмент с неоднозначным синтаксисом — { get; } = default;
24 Вложенное определение — public static SessionId Parse(string text) => new(BinaryId.Parse(text));
27 Вложенное определение — public static bool TryParse(string text, out SessionId id)
42 Вложенное определение — public override string ToString() => Id.ToString();
```

<a id="sym-12428"></a>

## GetSessionResponse

Source/Programs/Shared/EpicGames.Horde/Agents/Sessions/SessionMessages.cs, строка 14 · method

```
GetSessionResponse(SessionId Id, DateTime StartTime, DateTime? FinishTime, string? Version)
```

Комментарий исходника

```
<summary>
Information about a session
</summary>
<param name="Id">Unique id for this session</param>
<param name="StartTime">Start time for this session</param>
<param name="FinishTime">Finishing time for this session</param>
<param name="Version"> Version of the software running during this session </param>
```

<a id="sym-12429"></a>

## ArtifactDescriptor

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactDescriptor.cs, строка 98 · method

```
ArtifactDescriptor()
```

Границы Ctags · строки 98–102

```
100 Записывает в BaseUrl значение new Uri("http://horde")
101 Записывает в RefName значение new RefName("default")
```

<a id="sym-12430"></a>

## ArtifactDescriptor

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactDescriptor.cs, строка 107 · method

```
ArtifactDescriptor(Uri baseUrl, RefName refName, IReadOnlyCollection<string>? filter = null)
```

Границы Ctags · строки 107–115

```
109 Записывает в BaseUrl значение baseUrl
110 Записывает в RefName значение refName
111 Если filter != null && filter.Count > 0
113   Записывает в Filter значение [.. filter]
```

<a id="sym-12431"></a>

## Deserialize

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactDescriptor.cs, строка 122 · method

```
Deserialize(ReadOnlySpan<byte> data)
```

AST · строки 122–126

```
124 Возвращает JsonSerializer.Deserialize<ArtifactDescriptor>(data, HordeHttpClient.JsonSerializerOptions) ?? throw new InvalidOperationException("Cannot deserialize descriptor")
```

<a id="sym-12432"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactDescriptor.cs, строка 133 · method

```
ReadAsync(FileReference file, CancellationToken cancellationToken)
```

AST · строки 133–137

```
135 Объявляет — byte[] data = await FileReference.ReadAllBytesAsync(file, cancellationToken);
136 Возвращает Deserialize(data)
```

<a id="sym-12433"></a>

## Serialize

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactDescriptor.cs, строка 143 · method

```
Serialize()
```

AST · строки 143–149

```
145 Объявляет — JsonSerializerOptions serializerOptions = new(HordeHttpClient.JsonSerializerOptions);
146 Записывает в serializerOptions.WriteIndented значение true
148 Возвращает JsonSerializer.SerializeToUtf8Bytes<ArtifactDescriptor>(this, serializerOptions)
```

<a id="sym-12434"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactDescriptor.cs, строка 156 · method

```
WriteAsync(FileReference file, CancellationToken cancellationToken)
```

AST · строки 156–160

```
158 Объявляет — byte[] data = Serialize();
159 Операция — await FileReference.WriteAllBytesAsync(file, data, cancellationToken)
```

<a id="sym-12435"></a>

## ArtifactId

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactId.cs, строка 16 · method

```
ArtifactId(BinaryId Id)
```

Границы Ctags · строки 16–23

```
19 Вложенное определение — public static ArtifactId Parse(string text) => new(BinaryId.Parse(text));
22 Вложенное определение — public override readonly string ToString() => Id.ToString();
```

<a id="sym-12436"></a>

## CreateArtifactRequest

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactMessages.cs, строка 24 · method

```
CreateArtifactRequest(ArtifactName Name, ArtifactType Type, string? Description, StreamId? StreamId, List<string> Keys, List<string> Metadata)
```

Границы Ctags с фрагментами · строки 24–46

```
29 Фрагмент с неоднозначным синтаксисом — [Obsolete("Use CommitId instead")] public int Change
32 Фрагмент с неоднозначным синтаксисом — get => _change ?? _commitId?.TryGetPerforceChange() ?? -1
32 Операция — ;
33 Фрагмент с неоднозначным синтаксисом — set => _change = value
33 Операция — ;
35 Объявляет — int? _change;
40 Объявляет — public CommitId CommitId
41 Фрагмент с неоднозначным синтаксисом — { get => _commitId ?? CommitId.FromPerforceChange(_change) ?? CommitId.Empty; set => _commitId = value; }
45 Объявляет — CommitId? _commitId;
```

<a id="sym-12437"></a>

## CreateArtifactResponse

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactMessages.cs, строка 57 · method

```
CreateArtifactResponse(ArtifactId ArtifactId, CommitIdWithOrder CommitId, NamespaceId NamespaceId, RefName RefName, RefName? PrevRefName, string Token)
```

Комментарий исходника

```
<summary>
Information about a created artifact
</summary>
<param name="ArtifactId">Identifier for the new artifact</param>
<param name="CommitId">Resolved commit id for the artifact</param>
<param name="NamespaceId">Namespace that should be written to with artifact data</param>
<param name="RefName">Ref to write to</param>
<param name="PrevRefName">Ref for the artifact at the changelist prior to this one. Can be used to deduplicate against.</param>
<param name="Token">Token which can be used to upload blobs for the artifact, and read blobs from the previous artifact</param>
```

<a id="sym-12438"></a>

## GetArtifactResponse

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactMessages.cs, строка 133 · method

```
GetArtifactResponse()
```

Границы Ctags · строки 133–137

```
135 Записывает в Keys значение []
136 Записывает в Metadata значение []
```

<a id="sym-12439"></a>

## GetArtifactResponse

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactMessages.cs, строка 143 · method

```
GetArtifactResponse(IArtifact artifact)
```

Границы Ctags · строки 143–156

```
145 Записывает в Id значение artifact.Id
146 Записывает в Name значение artifact.Name
147 Записывает в Type значение artifact.Type
148 Записывает в Description значение artifact.Description
149 Записывает в StreamId значение artifact.StreamId
150 Записывает в CommitId значение artifact.CommitId
151 Записывает в Keys значение artifact.Keys
152 Записывает в Metadata значение artifact.Metadata
153 Записывает в NamespaceId значение artifact.NamespaceId
154 Записывает в RefName значение artifact.RefName
155 Записывает в CreatedAtUtc значение artifact.CreatedAtUtc
```

<a id="sym-12440"></a>

## GetArtifactFileEntryResponse

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactMessages.cs, строка 193 · method

```
GetArtifactFileEntryResponse(string name, long length, IoHash hash)
```

Границы Ctags · строки 193–198

```
195 Записывает в Name значение name
196 Записывает в Length значение length
197 Записывает в Hash значение hash
```

<a id="sym-12441"></a>

## GetArtifactDirectoryEntryResponse

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactMessages.cs, строка 224 · method

```
GetArtifactDirectoryEntryResponse(string name, long length, IoHash hash)
```

Границы Ctags · строки 224–229

```
226 Записывает в Name значение name
227 Записывает в Length значение length
228 Записывает в Hash значение hash
```

<a id="sym-12442"></a>

## ArtifactName

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactName.cs, строка 15 · method

```
ArtifactName(StringId Id)
```

AST · строки 15–25

```
21 Инициализирует — : this(new StringId(id))
21 Пустое тело функции.
```

<a id="sym-12443"></a>

## ArtifactType

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactType.cs, строка 17 · method

```
ArtifactType(StringId Id)
```

AST · строки 17–52

```
48 Инициализирует — : this(new StringId(id))
48 Пустое тело функции.
```

<a id="sym-12444"></a>

## ArtifactTypeNotFoundException

Source/Programs/Shared/EpicGames.Horde/Artifacts/ArtifactType.cs, строка 84 · method

```
ArtifactTypeNotFoundException(StreamId streamId, ArtifactType artifactType)
```

Границы Ctags · строки 84–89

```
87 Записывает в StreamId значение streamId
88 Записывает в ArtifactType значение artifactType
```

<a id="sym-12445"></a>

## Artifact

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 23 · method

```
Artifact(HttpArtifactCollection collection, GetArtifactResponse response)
```

Границы Ctags · строки 23–25

```
25 Пустое тело функции.
```

<a id="sym-12446"></a>

## Artifact

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 27 · method

```
Artifact(HttpArtifactCollection collection, ArtifactId id, ArtifactName name, ArtifactType type, string? description, StreamId streamId, CommitIdWithOrder commitId, IReadOnlyList<string> keys, IReadOnlyList<string> metadata, NamespaceId namespaceId, RefName refName, DateTime createdAtUtc)
```

Границы Ctags · строки 27–42

```
29 Записывает в _collection значение collection
31 Записывает в Id значение id
32 Записывает в Name значение name
33 Записывает в Type значение type
34 Записывает в Description значение description
35 Записывает в StreamId значение streamId
36 Записывает в CommitId значение commitId
37 Записывает в Keys значение keys
38 Записывает в Metadata значение metadata
39 Записывает в NamespaceId значение namespaceId
40 Записывает в RefName значение refName
41 Записывает в CreatedAtUtc значение createdAtUtc
```

<a id="sym-12447"></a>

## AliasInfo

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 65 · method

```
AliasInfo(string Name, IBlobRef BlobRef, int Rank, ReadOnlyMemory<byte> Data)
```

Явное объявление · строки 65–65

```
65 Первичный конструктор типа AliasInfo. При создании экземпляра передаются параметры (string Name, IBlobRef BlobRef, int Rank, ReadOnlyMemory<byte> Data). Вид объявления — record_declaration.
```

<a id="sym-12448"></a>

## ArtifactBuilder

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 83 · method

```
ArtifactBuilder(HttpArtifactCollection collection, Artifact artifact, CreateArtifactResponse response)
```

Границы Ctags · строки 83–88

```
85 Записывает в _artifact значение artifact
86 Записывает в _response значение response
87 Записывает в _namespace значение collection._hordeClient.GetStorageNamespace(response.NamespaceId, response.Token)
```

<a id="sym-12449"></a>

## AddAliasAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 91 · method

```
AddAliasAsync(string name, IBlobRef handle, int rank = 0, ReadOnlyMemory<byte> data = default, CancellationToken cancellationToken = default)
```

AST · строки 91–95

```
93 Вызывает _aliases.Add(new AliasInfo(name, handle, rank, data.ToArray()))
94 Возвращает Task.CompletedTask
```

<a id="sym-12450"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 98 · method

```
CompleteAsync(IHashedBlobRef blobRef, CancellationToken cancellationToken = default)
```

AST · строки 98–109

```
100 Область использования — await using (IStorageWriter writer = _namespace.CreateWriter(cancellationToken))
102   Перебор — foreach (AliasInfo aliasInfo in _aliases)
104     Операция — await writer.AddAliasAsync(aliasInfo.Name, aliasInfo.BlobRef, aliasInfo.Rank, aliasInfo.Data, cancellationToken)
106   Операция — await writer.AddRefAsync(_artifact.RefName, blobRef, cancellationToken: cancellationToken)
108 Возвращает _artifact
```

<a id="sym-12451"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 112 · method

```
CreateBlobWriter()
```

AST · строки 112–113

```
113 Результат выражения — _namespace.CreateBlobWriter(_response.RefName)
```

<a id="sym-12452"></a>

## Open

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 121 · method

```
Open(Artifact artifact)
```

AST · строки 121–125

```
123 Объявляет — IStorageNamespace store = _hordeClient.GetStorageNamespace(artifact.Id);
124 Возвращает store.CreateBlobRef<DirectoryNode>(new RefName("default"))
```

<a id="sym-12453"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 128 · method

```
CreateAsync(ArtifactName name, ArtifactType type, string? description, StreamId streamId, CommitId commitId, IEnumerable<string> keys, IEnumerable<string> metadata, CancellationToken cancellationToken = default)
```

AST · строки 128–134

```
130 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
131 Объявляет — CreateArtifactResponse response = await hordeHttpClient.CreateArtifactAsync(name, type, description, streamId, commitId, keys, metadata, cancellationToken);
132 Объявляет — Artifact artifact = new(this, response.ArtifactId, name, type, description, streamId, CommitIdWithOrder.FromPerforceChange(commitId.GetPerforceChange()), [.. keys], [.. metadata], response.NamespaceId, response.RefName, DateTime.UtcNow);
133 Возвращает new ArtifactBuilder(this, artifact, response)
```

<a id="sym-12454"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 148 · method

```
DeleteAsync(ArtifactId artifactId, CancellationToken cancellationToken = default)
```

AST · строки 148–152

```
150 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
151 Операция — await hordeHttpClient.DeleteArtifactAsync(artifactId, cancellationToken)
```

<a id="sym-12455"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/HttpArtifactCollection.cs, строка 155 · method

```
GetAsync(ArtifactId artifactId, CancellationToken cancellationToken = default)
```

AST · строки 155–160

```
157 Объявляет — HordeHttpClient hordeHttpClient = _hordeClient.CreateHttpClient();
158 Объявляет — GetArtifactResponse? response = await hordeHttpClient.GetArtifactAsync(artifactId, cancellationToken);
159 Возвращает new Artifact(this, response)
```

<a id="sym-12456"></a>

## DeleteAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/IArtifact.cs, строка 83 · method

```
DeleteAsync(CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Deletes this artifact
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-12457"></a>

## CreateBlobWriter

Source/Programs/Shared/EpicGames.Horde/Artifacts/IArtifact.cs, строка 124 · method

```
CreateBlobWriter()
```

Комментарий исходника

```
<summary>
Creates a writer for new artifact blobs
</summary>
```

<a id="sym-12458"></a>

## AddAliasAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/IArtifact.cs, строка 134 · method

```
AddAliasAsync(string name, IBlobRef handle, int rank = 0, ReadOnlyMemory<byte> data = default, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Adds an alias to a given blob
</summary>
<param name="name">Alias for the blob</param>
<param name="handle">Locator for the blob</param>
<param name="rank">Rank for this alias. In situations where an alias has multiple mappings, the alias with the highest rank will be returned by default.</param>
<param name="data">Additional data to be stored inline with the alias</param>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-12459"></a>

## CompleteAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/IArtifact.cs, строка 142 · method

```
CompleteAsync(IHashedBlobRef blobRef, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Finish writing the artifact data
</summary>
<param name="blobRef">Root blob for the artifact</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>The complete artifact</returns>
```

<a id="sym-12460"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/IArtifactCollection.cs, строка 28 · method

```
CreateAsync(ArtifactName name, ArtifactType type, string? description, StreamId streamId, CommitId commitId, IEnumerable<string> keys, IEnumerable<string> metadata, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Creates a new artifact
</summary>
<param name="name">Name of the artifact</param>
<param name="type">Type identifier for the artifact</param>
<param name="description">Description for the artifact</param>
<param name="streamId">Stream that the artifact was built from</param>
<param name="commitId">Commit that the artifact was built from</param>
<param name="keys">Keys for the artifact</param>
<param name="metadata">Metadata for the artifact</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>The new log file document</returns>
```

<a id="sym-12461"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/IArtifactCollection.cs, строка 51 · method

```
GetAsync(ArtifactId artifactId, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets an artifact by ID
</summary>
<param name="artifactId">Unique id of the artifact</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>The artifact document</returns>
```

<a id="sym-12462"></a>

## FindAsync

Source/Programs/Shared/EpicGames.Horde/Artifacts/IArtifactCollection.cs, строка 72 · method

```
FindAsync(this IArtifactCollection artifactCollection, StreamId? streamId = null, CommitId? minCommitId = null, CommitId? maxCommitId = null, ArtifactName? name = null, ArtifactType? type = null, IEnumerable<string>? keys = null, int maxResults = 100, CancellationToken cancellationToken = default)
```

AST · строки 72–73

```
73 Результат выражения — artifactCollection.FindAsync(null, streamId, minCommitId, maxCommitId, name, type, keys, maxResults, cancellationToken)
```

<a id="sym-12463"></a>

## services.AddScoped

Source/Programs/Shared/EpicGames.Horde/Auth/AuthExtensions.cs, строка 54 · method

```
services.AddScoped()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12463)

<a id="sym-12464"></a>

## services.AddHttpClient

Source/Programs/Shared/EpicGames.Horde/Auth/AuthExtensions.cs, строка 55 · method

```
services.AddHttpClient()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12464)

<a id="sym-12465"></a>

## services.AddScoped

Source/Programs/Shared/EpicGames.Horde/Auth/AuthExtensions.cs, строка 56 · method

```
services.AddScoped(serviceProvider => serviceProvider.GetRequiredService<OAuthHandlerFactory>().Create<TImplementation>(getOptions(serviceProvider)))
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12465)

<a id="sym-12466"></a>

## services.AddHttpClient

Source/Programs/Shared/EpicGames.Horde/Auth/AuthExtensions.cs, строка 58 · method

```
services.AddHttpClient
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12466)

<a id="sym-12467"></a>

## CreateMessageHandler

Source/Programs/Shared/EpicGames.Horde/Auth/AuthExtensions.cs, строка 70 · method

```
CreateMessageHandler(IServiceProvider serviceProvider, HttpServiceClientOptions options)
```

AST · строки 70–84

```
72 Если options.AuthUrl != null
74   Возвращает serviceProvider.GetRequiredService<OAuthHandler<TImplementation>>()
76 Иначе
76   Если !String.IsNullOrEmpty(options.Token)
78     Возвращает new TokenHandler<TImplementation>(options)
81   Иначе
82     Возвращает new HttpClientHandler()
```

<a id="sym-12468"></a>

## HordeAuthConfigProvider

Source/Programs/Shared/EpicGames.Horde/Auth/HordeAuthConfigProvider.cs, строка 18 · method

```
HordeAuthConfigProvider( HttpMessageHandler httpMessageHandler, Uri serverUri, ILogger<HordeAuthConfigProvider> logger )
```

Границы Ctags с фрагментами · строки 18–71

```
24 Вложенное определение — public async Task<string> GetOidcProviderAsync(CancellationToken cancellationToken)
30 Вложенное определение — public static string GetOidcProvider(GetAuthConfigResponse authConfig) => authConfig.ProfileName ?? "Horde";
32 Вложенное определение — public async Task<GetAuthConfigResponse> GetAuthConfigResponseAsync(CancellationToken cancellationToken)
61 Вложенное определение — public void Dispose()
66 Фрагмент с неоднозначным синтаксисом — [SuppressMessage("Usage", "CA2213:Disposable fields should be disposed", Justification = "Lifetime is managed by caller")] private readonly HttpMessageHandler _httpMessageHandler = httpMessageHandler; private readonly Uri _serverUri = serverUri; private readonly ILogger<HordeAuthConfigProvider> _logger = logger; private readonly MemoryCache _memoryCache = new(Options.Create(new MemoryCacheOptions()))
70 Операция — ;
```

<a id="sym-12469"></a>

## HordeOidcTokenManager

Source/Programs/Shared/EpicGames.Horde/Auth/HordeOidcTokenManager.cs, строка 16 · method

```
HordeOidcTokenManager( HordeAuthConfigProvider hordeAuthConfigProvider, ITokenStore tokenStore, ILogger<HordeOidcTokenManager>? logger = null, ILoggerFactory? loggerFactory = null )
```

Границы Ctags · строки 16–120

```
23 Вложенное определение — public async Task<IOidcTokenInfo> GetAccessToken(string providerIdentifier, CancellationToken cancellationToken)
36 Вложенное определение — public async Task<OidcStatus> GetStatusForProvider(string providerIdentifier, CancellationToken cancellationToken)
49 Вложенное определение — public async Task<IOidcTokenInfo> LoginAsync(string providerIdentifier, CancellationToken cancellationToken)
63 Вложенное определение — public async Task<IOidcTokenInfo?> TryGetAccessToken(string providerIdentifier, CancellationToken cancellationToken)
77 Объявляет — private readonly HordeAuthConfigProvider _hordeAuthConfigProvider = hordeAuthConfigProvider;
78 Объявляет — private readonly ITokenStore _tokenStore = tokenStore;
79 Объявляет — private readonly ILogger<HordeOidcTokenManager>? _logger = logger;
80 Объявляет — private readonly ILoggerFactory? _loggerFactory = loggerFactory;
81 Объявляет — private readonly ConcurrentDictionary<string, OidcTokenManager> _cachedManagers = new(StringComparer.OrdinalIgnoreCase);
83 Вложенное определение — private OidcTokenManager GetOrCreateOidcTokenManager(string providerIdentifier, GetAuthConfigResponse authConfig)
88 Вложенное определение — private OidcTokenManager CreateOidcTokenManager(string providerIdentifier, GetAuthConfigResponse authConfig)
```

<a id="sym-12470"></a>

## HordeStaticAccessTokenProvider

Source/Programs/Shared/EpicGames.Horde/Auth/HordeStaticAccessTokenProvider.cs, строка 9 · method

```
HordeStaticAccessTokenProvider(IOptionsSnapshot<HordeOptions> options)
```

Границы Ctags с фрагментами · строки 9–42

```
11 Объявляет — public string? AccessToken
13 Фрагмент с неоднозначным синтаксисом — get
16 Если _options.Value.AccessToken != null
18   Возвращает _options.Value.AccessToken
22 Объявляет — string? hordeUrlEnvVar = Environment.GetEnvironmentVariable(HordeHttpClient.HordeUrlEnvVarName);
23 Если !String.IsNullOrEmpty(hordeUrlEnvVar)
25   Объявляет — Uri hordeUrl = new(hordeUrlEnvVar);
26   Если _options.Value.ServerUrl == null || String.Equals(_options.Value.ServerUrl.Host, hordeUrl.Host, StringComparison.OrdinalIgnoreCase)
28     Объявляет — string? hordeToken = Environment.GetEnvironmentVariable(HordeHttpClient.HordeTokenEnvVarName);
29     Если !String.IsNullOrEmpty(hordeToken)
31       Возвращает hordeToken
37 Возвращает null
41 Объявляет — private readonly IOptionsSnapshot<HordeOptions> _options = options;
```

<a id="sym-12471"></a>

## AuthenticationException

Source/Programs/Shared/EpicGames.Horde/Auth/OAuthHandler.cs, строка 23 · method

```
AuthenticationException(string message, Exception? innerException)
```

Границы Ctags · строки 23–26

```
25 Пустое тело функции.
```

<a id="sym-12472"></a>

## OAuthHandler

Source/Programs/Shared/EpicGames.Horde/Auth/OAuthHandler.cs, строка 84 · method

```
OAuthHandler(HttpClient client, IOAuthOptions options)
```

Границы Ctags · строки 84–88

```
86 Записывает в _client значение client
87 Записывает в _options значение options
```

<a id="sym-12473"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Auth/OAuthHandler.cs, строка 91 · method

```
SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
```

AST · строки 91–100

```
93 Если DateTime.UtcNow > _expiresAt
95   Операция — await UpdateAccessTokenAsync(cancellationToken)
98 Вызывает request.Headers.Add("Authorization", $"Bearer {_cachedAccessToken}")
99 Возвращает await base.SendAsync(request, cancellationToken)
```

<a id="sym-12474"></a>

## UpdateAccessTokenAsync

Source/Programs/Shared/EpicGames.Horde/Auth/OAuthHandler.cs, строка 106 · method

```
UpdateAccessTokenAsync(CancellationToken cancellationToken)
```

AST · строки 106–143

```
108 Объявляет — KeyValuePair<string, string>[] content = [ new KeyValuePair<string, string>("grant_type", _options.GrantType), new KeyValuePair<string, string>("client_id", _options.ClientId), new KeyValuePair<string, string>("client_secret", _options.ClientSecret), new KeyValuePair<string, string>("scope", _options.Scope) ];
116 Защищённый блок — try
118   Объявляет — using HttpRequestMessage message = new(HttpMethod.Post, _options.AuthUrl);
119   Записывает в message.Content значение new FormUrlEncodedContent(content)
121   Объявляет — HttpResponseMessage response = await _client.SendAsync(message, cancellationToken);
122   Если !response.IsSuccessStatusCode
124     Выбрасывает исключение — throw new AuthenticationException($"Authentication failed. Response: {response.Content}", null);
127   Объявляет — byte[] responseData = await response.Content.ReadAsByteArrayAsync(cancellationToken);
128   Объявляет — ClientCredentialsResponse result = JsonSerializer.Deserialize<ClientCredentialsResponse>(responseData)!;
130   Объявляет — string? accessToken = result?.access_token;
131   Если String.IsNullOrEmpty(accessToken)
133     Выбрасывает исключение — throw new AuthenticationException("The authentication token received by the server is null or empty. Body received was: " + Encoding.UTF8.GetString(responseData), null);
135   Записывает в _cachedAccessToken значение accessToken
137   Записывает в _expiresAt значение DateTime.UtcNow + TimeSpan.FromSeconds((result?.expires_in ?? 3200) / 2.0)
139   Обработчик исключения — catch (WebException ex)
141     Выбрасывает исключение — throw new AuthenticationException("Unable to authenticate.", ex);
```

<a id="sym-12475"></a>

## OAuthHandlerFactory

Source/Programs/Shared/EpicGames.Horde/Auth/OAuthHandler.cs, строка 157 · method

```
OAuthHandlerFactory(HttpClient httpClient)
```

Границы Ctags · строки 157–160

```
159 Записывает в _httpClient значение httpClient
```

<a id="sym-12476"></a>

## TokenHandler

Source/Programs/Shared/EpicGames.Horde/Auth/TokenHandler.cs, строка 31 · method

```
TokenHandler(ITokenAuthOptions options)
```

Границы Ctags · строки 31–34

```
33 Записывает в _options значение options
```

<a id="sym-12477"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Auth/TokenHandler.cs, строка 37 · method

```
SendAsync(HttpRequestMessage request, CancellationToken cancellationToken)
```

AST · строки 37–41

```
39 Вызывает request.Headers.Add("Authorization", $"Bearer {_options.Token}")
40 Возвращает await base.SendAsync(request, cancellationToken)
```

<a id="sym-12478"></a>

## BinaryId

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 40 · method

```
BinaryId(ReadOnlySpan<byte> bytes)
```

Границы Ctags · строки 40–45

```
42 Записывает в _a значение BinaryPrimitives.ReadInt32LittleEndian(bytes)
43 Записывает в _b значение BinaryPrimitives.ReadInt32LittleEndian(bytes[4..])
44 Записывает в _c значение BinaryPrimitives.ReadInt32LittleEndian(bytes[8..])
```

<a id="sym-12479"></a>

## Parse

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 50 · method

```
Parse(string text)
```

AST · строки 50–58

```
52 Объявляет — BinaryId id;
53 Если !TryParse(text, out id)
55   Выбрасывает исключение — throw new FormatException($"Invalid BinaryId: {text}");
57 Возвращает id
```

<a id="sym-12480"></a>

## Parse

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 68 · method

```
Parse(ReadOnlySpan<byte> text)
```

AST · строки 68–76

```
70 Объявляет — BinaryId id;
71 Если !TryParse(text, out id)
73   Выбрасывает исключение — throw new FormatException($"Invalid BinaryId: {Encoding.UTF8.GetString(text)}");
75 Возвращает id
```

<a id="sym-12481"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 81 · method

```
TryParse(string text, out BinaryId result)
```

AST · строки 81–94

```
83 Объявляет — Span<byte> bytes = stackalloc byte[NumBytes];
84 Если StringUtils.TryParseHexString(text, bytes)
86   Записывает в result значение new BinaryId(bytes)
87   Возвращает true
90 Иначе
91   Записывает в result значение default
92   Возвращает false
```

<a id="sym-12482"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 99 · method

```
TryParse(Utf8String text, out BinaryId result)
```

AST · строки 99–99

```
99 Результат выражения — TryParse(text.Span, out result)
```

<a id="sym-12483"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 104 · method

```
TryParse(ReadOnlySpan<byte> text, out BinaryId result)
```

AST · строки 104–117

```
106 Объявляет — Span<byte> bytes = stackalloc byte[NumBytes];
107 Если StringUtils.TryParseHexString(text, bytes)
109   Записывает в result значение new BinaryId(bytes)
110   Возвращает true
113 Иначе
114   Записывает в result значение default
115   Возвращает false
```

<a id="sym-12484"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 122 · method

```
TryParse(ReadOnlySpan<char> text, out BinaryId result)
```

AST · строки 122–135

```
124 Объявляет — Span<byte> bytes = stackalloc byte[NumBytes];
125 Если StringUtils.TryParseHexString(text, bytes)
127   Записывает в result значение new BinaryId(bytes)
128   Возвращает true
131 Иначе
132   Записывает в result значение default
133   Возвращает false
```

<a id="sym-12485"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 146 · method

```
GetHashCode()
```

AST · строки 146–146

```
146 Результат выражения — HashCode.Combine(_a, _b, _c)
```

<a id="sym-12486"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 152 · method

```
ToString()
```

AST · строки 152–157

```
154 Объявляет — Span<byte> bytes = stackalloc byte[NumBytes];
155 Вызывает ToByteArray(bytes)
156 Возвращает StringUtils.FormatHexString(bytes)
```

<a id="sym-12487"></a>

## ToUtf8String

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 162 · method

```
ToUtf8String()
```

AST · строки 162–167

```
164 Объявляет — byte[] data = new byte[NumChars];
165 Вызывает ToUtf8String(data.AsSpan())
166 Возвращает new Utf8String(data)
```

<a id="sym-12488"></a>

## ToUtf8String

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 172 · method

```
ToUtf8String(Span<byte> chars)
```

AST · строки 172–177

```
174 Вызывает StringUtils.FormatLittleEndianUtf8HexString((uint)_a, chars)
175 Вызывает StringUtils.FormatLittleEndianUtf8HexString((uint)_b, chars[8..])
176 Вызывает StringUtils.FormatLittleEndianUtf8HexString((uint)_c, chars[16..])
```

<a id="sym-12489"></a>

## ToByteArray

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 182 · method

```
ToByteArray()
```

AST · строки 182–187

```
184 Объявляет — byte[] bytes = new byte[NumBytes];
185 Вызывает ToByteArray(bytes)
186 Возвращает bytes
```

<a id="sym-12490"></a>

## ToByteArray

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 192 · method

```
ToByteArray(Span<byte> bytes)
```

AST · строки 192–197

```
194 Вызывает BinaryPrimitives.WriteInt32LittleEndian(bytes, _a)
195 Вызывает BinaryPrimitives.WriteInt32LittleEndian(bytes[4..], _b)
196 Вызывает BinaryPrimitives.WriteInt32LittleEndian(bytes[8..], _c)
```

<a id="sym-12491"></a>

## CompareTo

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 200 · method

```
CompareTo(BinaryId other)
```

AST · строки 200–212

```
202 Объявляет — int result = _a.CompareTo(other._a);
203 Если result == 0
205   Записывает в result значение _b.CompareTo(other._b)
206   Если result == 0
208     Записывает в result значение _c.CompareTo(other._c)
211 Возвращает result
```

<a id="sym-12492"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 220 · method

```
operator ==(BinaryId left, BinaryId right)
```

Комментарий исходника

```
<summary>
Compares two binary ids for equality
</summary>
<param name="left">The first string id</param>
<param name="right">Second string id</param>
<returns>True if the two string ids are equal</returns>
```

<a id="sym-12493"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 228 · method

```
operator !=(BinaryId left, BinaryId right)
```

Комментарий исходника

```
<summary>
Compares two binary ids for inequality
</summary>
<param name="left">The first string id</param>
<param name="right">Second string id</param>
<returns>True if the two string ids are not equal</returns>
```

<a id="sym-12494"></a>

## operator <

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 231 · method

```
operator <(BinaryId left, BinaryId right)
```

AST C# · строки 231–231

```
231 Результат выражения — left.CompareTo(right) < 0
```

<a id="sym-12495"></a>

## operator >=

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 234 · method

```
operator >=(BinaryId left, BinaryId right)
```

AST C# · строки 234–234

```
234 Результат выражения — left.CompareTo(right) >= 0
```

<a id="sym-12496"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 244 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 244–244

```
244 Результат выражения — BinaryId.Parse(reader.GetUtf8String())
```

<a id="sym-12497"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/BinaryId.cs, строка 247 · method

```
Write(Utf8JsonWriter writer, BinaryId value, JsonSerializerOptions options)
```

AST · строки 247–252

```
249 Объявляет — Span<byte> bytes = stackalloc byte[BinaryId.NumChars];
250 Вызывает value.ToUtf8String(bytes)
251 Вызывает writer.WriteStringValue(bytes)
```

<a id="sym-12498"></a>

## ToBinaryId

Source/Programs/Shared/EpicGames.Horde/BinaryIdConverter.cs, строка 23 · method

```
ToBinaryId(T value)
```

Явное объявление · строки 23–23

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12499"></a>

## FromBinaryId

Source/Programs/Shared/EpicGames.Horde/BinaryIdConverter.cs, строка 28 · method

```
FromBinaryId(BinaryId id)
```

Явное объявление · строки 28–28

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12500"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/BinaryIdConverter.cs, строка 56 · method

```
Read(CbField field)
```

AST · строки 56–59

```
58 Возвращает _converter.FromBinaryId(BinaryId.Parse(field.AsUtf8String()))
```

<a id="sym-12501"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/BinaryIdConverter.cs, строка 62 · method

```
Write(CbWriter writer, TValue value)
```

AST · строки 62–65

```
64 Вызывает writer.WriteStringValue(_converter.ToBinaryId(value).ToString())
```

<a id="sym-12502"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Horde/BinaryIdConverter.cs, строка 68 · method

```
WriteNamed(CbWriter writer, CbFieldName name, TValue value)
```

AST · строки 68–71

```
70 Вызывает writer.WriteString(name, _converter.ToBinaryId(value).ToString())
```

<a id="sym-12503"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/BinaryIdConverter.cs, строка 127 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 127–127

```
127 Результат выражения — _converter.FromBinaryId(BinaryId.Parse(reader.GetUtf8String()))
```

<a id="sym-12504"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/BinaryIdConverter.cs, строка 130 · method

```
Write(Utf8JsonWriter writer, TValue value, JsonSerializerOptions options)
```

AST · строки 130–137

```
132 Объявляет — BinaryId binaryId = _converter.ToBinaryId(value);
134 Объявляет — Span<byte> span = stackalloc byte[12 * 2];
135 Вызывает binaryId.ToUtf8String(span)
136 Вызывает writer.WriteStringValue(span)
```

<a id="sym-12505"></a>

## CreateConverter

Source/Programs/Shared/EpicGames.Horde/BinaryIdConverter.cs, строка 149 · method

```
CreateConverter(Type type, JsonSerializerOptions options)
```

AST · строки 149–157

```
151 Объявляет — BinaryIdConverterAttribute? attribute = type.GetCustomAttribute<BinaryIdConverterAttribute>();
152 Если attribute == null
154   Возвращает null
156 Возвращает (JsonConverter?)Activator.CreateInstance(typeof(BinaryIdJsonConverter<,>).MakeGenericType(type, attribute.ConverterType))
```

<a id="sym-12506"></a>

## BuildHealthFilterId

Source/Programs/Shared/EpicGames.Horde/BuildHealth/BuildHealthFilterId.cs, строка 15 · method

```
BuildHealthFilterId(BinaryId Id)
```

Границы Ctags с фрагментами · строки 15–27

```
20 Объявляет — public static BuildHealthFilterId Empty
20 Фрагмент с неоднозначным синтаксисом — { get; } = default;
23 Вложенное определение — public static BuildHealthFilterId Parse(string text) => new(BinaryId.Parse(text));
26 Вложенное определение — public override string ToString() => Id.ToString();
```

<a id="sym-12507"></a>

## BuildHealthFilterResponse

Source/Programs/Shared/EpicGames.Horde/BuildHealth/BuildHealthFilterMessages.cs, строка 170 · method

```
BuildHealthFilterResponse(IBuildHealthFilter filter)
```

Границы Ctags · строки 170–179

```
172 Записывает в Id значение filter.Id
173 Записывает в Owner значение null
174 Записывает в FilterName значение filter.FilterName
175 Записывает в FilterProject значение filter.FilterProject
176 Записывает в FilterDescription значение filter.FilterDescription
177 Записывает в FilterQuery значение filter.FilterQuery
178 Записывает в UpdateTimeUtc значение filter.UpdateTimeUtc
```

<a id="sym-12508"></a>

## BuildHealthFilterResponse

Source/Programs/Shared/EpicGames.Horde/BuildHealth/BuildHealthFilterMessages.cs, строка 186 · method

```
BuildHealthFilterResponse(IBuildHealthFilter filter, GetThinUserInfoResponse owner)
```

Границы Ctags · строки 186–195

```
188 Записывает в Id значение filter.Id
189 Записывает в Owner значение owner
190 Записывает в FilterName значение filter.FilterName
191 Записывает в FilterProject значение filter.FilterProject
192 Записывает в FilterDescription значение filter.FilterDescription
193 Записывает в FilterQuery значение filter.FilterQuery
194 Записывает в UpdateTimeUtc значение filter.UpdateTimeUtc
```

<a id="sym-12509"></a>

## UpdateBuildHealthFilterAsync

Source/Programs/Shared/EpicGames.Horde/BuildHealth/IBuildHealthFilterCollection.cs, строка 34 · method

```
UpdateBuildHealthFilterAsync(BuildHealthFilterId filterId, UserId? owner, BuildHealthFilterUpdateRequest filterRequest, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Updates the build health filter with the provided updates.
</summary>
<param name="filterId">The id of the filter to update.</param>
<param name="owner">The owner of the filter.</param>
<param name="filterRequest">The update request.</param>
<param name="cancellationToken">The cancellation token to use throughout the operation.</param>
<returns>The updated filter, if applicable, null if no updates were enacted.</returns>
<remarks>The provided owner must be making the request.</remarks>
```

<a id="sym-12510"></a>

## GetBuildHealthFilterAsync

Source/Programs/Shared/EpicGames.Horde/BuildHealth/IBuildHealthFilterCollection.cs, строка 42 · method

```
GetBuildHealthFilterAsync(BuildHealthFilterId filterId, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Gets a filter.
</summary>
<param name="filterId">THe id of the filter to retrieve.</param>
<param name="cancellationToken">The cancellation token to use throughout the operation.</param>
<returns>The filter, if found.</returns>
```

<a id="sym-12511"></a>

## GetBuildHealthFiltersAsync

Source/Programs/Shared/EpicGames.Horde/BuildHealth/IBuildHealthFilterCollection.cs, строка 50 · method

```
GetBuildHealthFiltersAsync(ProjectId projectId, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Gets filters for a given project.
</summary>
<param name="projectId">The project id to search for filters.</param>
<param name="cancellationToken">The cancellation token to use throughout the operation.</param>
<returns>A list of filters, if applicable.</returns>
```

<a id="sym-12512"></a>

## DeleteBuildHealthFilterAsync

Source/Programs/Shared/EpicGames.Horde/BuildHealth/IBuildHealthFilterCollection.cs, строка 60 · method

```
DeleteBuildHealthFilterAsync(BuildHealthFilterId filterId, UserId? owner, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Deletes a filter.
</summary>
<param name="filterId">The id of the filter to delete.</param>
<param name="owner">The owner of the filter.</param>
<param name="cancellationToken">The cancellation token to use throughout the operation.</param>
<returns>True if the filter was deleted successfully, false otherwise.</returns>
<remarks>Only the owner of an owned filter can delete it. Unowned filters can be deleted by any user.</remarks>
```

<a id="sym-12513"></a>

## CommitId

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 34 · method

```
CommitId(string name)
```

AST файла · строки 34–35

```
35 Результат выражения — Name = name
```

<a id="sym-12514"></a>

## FromPerforceChange

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 40 · method

```
FromPerforceChange(int change)
```

AST · строки 40–41

```
41 Результат выражения — new($"{change}")
```

<a id="sym-12515"></a>

## FromPerforceChange

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 46 · method

```
FromPerforceChange(int? change)
```

AST · строки 46–47

```
47 Результат выражения — (change == null) ? null : FromPerforceChange(change.Value)
```

<a id="sym-12516"></a>

## GetPerforceChange

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 52 · method

```
GetPerforceChange()
```

AST · строки 52–53

```
53 Результат выражения — Int32.Parse(Name)
```

<a id="sym-12517"></a>

## GetPerforceChangeOrMinusOne

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 58 · method

```
GetPerforceChangeOrMinusOne()
```

AST · строки 58–59

```
59 Результат выражения — TryGetPerforceChange() ?? -1
```

<a id="sym-12518"></a>

## TryGetPerforceChange

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 64 · method

```
TryGetPerforceChange()
```

AST · строки 64–65

```
65 Результат выражения — Int32.TryParse(Name, out int value) ? value : null
```

<a id="sym-12519"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 76 · method

```
GetHashCode()
```

AST · строки 76–77

```
77 Результат выражения — Name.GetHashCode(StringComparison.OrdinalIgnoreCase)
```

<a id="sym-12520"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 80 · method

```
ToString()
```

AST · строки 80–81

```
81 Результат выражения — Name
```

<a id="sym-12521"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 99 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 99–105

```
100 Результат выражения — reader.TokenType switch { JsonTokenType.Number => CommitId.FromPerforceChange(reader.GetInt32()), JsonTokenType.String => new CommitId(reader.GetString()!), _ => throw new JsonException("Invalid commit id") }
```

<a id="sym-12522"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 108 · method

```
Write(Utf8JsonWriter writer, CommitId value, JsonSerializerOptions options)
```

AST · строки 108–109

```
109 Результат выражения — writer.WriteStringValue(value.Name)
```

<a id="sym-12523"></a>

## CommitIdWithOrder

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 150 · method

```
CommitIdWithOrder(string name, int order)
```

Границы Ctags · строки 150–154

```
153 Записывает в Order значение order
```

<a id="sym-12524"></a>

## FromPerforceChange

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 159 · method

```
FromPerforceChange(int change)
```

AST · строки 159–160

```
160 Результат выражения — new($"{change}", change)
```

<a id="sym-12525"></a>

## FromPerforceChange

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 165 · method

```
FromPerforceChange(int? change)
```

AST · строки 165–166

```
166 Результат выражения — (change == null) ? null : FromPerforceChange(change.Value)
```

<a id="sym-12526"></a>

## GetPerforceChangeOrOrder

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 172 · method

```
GetPerforceChangeOrOrder()
```

AST · строки 172–173

```
173 Результат выражения — TryGetPerforceChange() ?? Order
```

<a id="sym-12527"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 184 · method

```
GetHashCode()
```

AST · строки 184–185

```
185 Результат выражения — base.GetHashCode()
```

<a id="sym-12528"></a>

## operator <

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 207 · method

```
operator <(CommitIdWithOrder a, CommitIdWithOrder b)
```

AST C# · строки 207–208

```
208 Результат выражения — a.CompareTo(b) < 0
```

<a id="sym-12529"></a>

## operator >=

Source/Programs/Shared/EpicGames.Horde/Commits/CommitId.cs, строка 216 · method

```
operator >=(CommitIdWithOrder a, CommitIdWithOrder b)
```

AST C# · строки 216–217

```
217 Результат выражения — a.CompareTo(b) >= 0
```

<a id="sym-12530"></a>

## GetCommitResponse

Source/Programs/Shared/EpicGames.Horde/Commits/CommitMessages.cs, строка 70 · method

```
GetCommitResponse(GetThinUserInfoResponse authorInfo, string description, DateTime dateUtc)
```

Границы Ctags · строки 70–76

```
72 Записывает в Author значение authorInfo.Name
73 Записывает в AuthorInfo значение authorInfo
74 Записывает в Description значение description
75 Записывает в DateUtc значение dateUtc
```

<a id="sym-12531"></a>

## ValueOrNull

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 13 · method

```
ValueOrNull(this Group group)
```

AST · строки 13–16

```
15 Возвращает group.Success ? group.Value : null
```

<a id="sym-12532"></a>

## PresenceOf

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 18 · method

```
PresenceOf(this Group group)
```

AST · строки 18–21

```
20 Возвращает group.Success
```

<a id="sym-12533"></a>

## RobomergeOwnerRegex

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 33 · method

```
RobomergeOwnerRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12533)

<a id="sym-12534"></a>

## RobomergeSourceRegex

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 36 · method

```
RobomergeSourceRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12534)

<a id="sym-12535"></a>

## RobomergeAuthorRegex

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 39 · method

```
RobomergeAuthorRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12535)

<a id="sym-12536"></a>

## RobomergeBotRegex

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 42 · method

```
RobomergeBotRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12536)

<a id="sym-12537"></a>

## JiraRegex

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 45 · method

```
JiraRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12537)

<a id="sym-12538"></a>

## TestsRegex

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 48 · method

```
TestsRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12538)

<a id="sym-12539"></a>

## PreflightRegex

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 51 · method

```
PreflightRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12539)

<a id="sym-12540"></a>

## ReviewRegex

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 54 · method

```
ReviewRegex()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12540)

<a id="sym-12541"></a>

## Virtualized

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 57 · method

```
Virtualized()
```

Реализация для этой записи пока не установлена.

[Разбор неоднозначной записи по координатам](../Неоднозначные-определения.md#sym-12541)

<a id="sym-12542"></a>

## Create

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 121 · method

```
Create(string description)
```

AST · строки 121–136

```
123 Возвращает new CommitDescriptionTagContainer { Description = description, RobomergeOwnerTag = RobomergeOwnerRegex().Match(description).Groups[1].ValueOrNull()?.Trim(), RobomergeSourceTag = RobomergeSourceRegex().Match(description).Groups[1].ValueOrNull()?.Trim(), RobomergeAuthorTag = RobomergeAuthorRegex().Match(description).Groups[1].ValueOrNull()?.Trim(), RobomergeBotTag = RobomergeBotRegex().Match(description).Groups[1].ValueOrNull()?.Trim(), JiraTag = JiraRegex().Match(description).Groups[1].ValueOrNull()?.Trim(), PresubmitTag = PreflightRegex().Match(description).Groups[1].ValueOrNull()?.Trim(), TestTag = TestsRegex().Match(description).Groups[1].ValueOrNull()?.Trim(), ReviewTag = ReviewRegex().Match(description).Groups[1].ValueOrNull()?.Trim(), VirtualizedTag = Virtualized().Match(description).Groups[0].PresenceOf().ToString().ToLower() }
```

<a id="sym-12543"></a>

## CommitTag

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 165 · method

```
CommitTag(string text)
```

Границы Ctags · строки 165–172

```
167 Записывает в Text значение text
168 Если !StringId.TryParse(text, out _, out string? errorMessage)
170   Выбрасывает исключение — throw new ArgumentException(errorMessage, nameof(text));
```

<a id="sym-12544"></a>

## IsEmpty

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 177 · method

```
IsEmpty()
```

AST · строки 177–177

```
177 Результат выражения — Text == null
```

<a id="sym-12545"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 183 · method

```
GetHashCode()
```

AST · строки 183–183

```
183 Результат выражения — String.GetHashCode(Text, StringComparison.Ordinal)
```

<a id="sym-12546"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 189 · method

```
ToString()
```

AST · строки 189–189

```
189 Результат выражения — Text
```

<a id="sym-12547"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 197 · method

```
operator ==(CommitTag left, CommitTag right)
```

Комментарий исходника

```
<summary>
Compares two string ids for equality
</summary>
<param name="left">The first string id</param>
<param name="right">Second string id</param>
<returns>True if the two string ids are equal</returns>
```

<a id="sym-12548"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 205 · method

```
operator !=(CommitTag left, CommitTag right)
```

Комментарий исходника

```
<summary>
Compares two string ids for inequality
</summary>
<param name="left">The first string id</param>
<param name="right">Second string id</param>
<returns>True if the two string ids are not equal</returns>
```

<a id="sym-12549"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 214 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 214–217

```
216 Возвращает new CommitTag(reader.GetString() ?? String.Empty)
```

<a id="sym-12550"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Commits/CommitTag.cs, строка 220 · method

```
Write(Utf8JsonWriter writer, CommitTag value, JsonSerializerOptions options)
```

AST · строки 220–223

```
222 Вызывает writer.WriteStringValue(value.Text)
```

<a id="sym-12551"></a>

## GetTagsAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommit.cs, строка 63 · method

```
GetTagsAsync(CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Gets the list of tags for the commit
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>True if the commit has the given tag</returns>
```

<a id="sym-12552"></a>

## MatchesFilterAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommit.cs, строка 71 · method

```
MatchesFilterAsync(FileFilter filter, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Determine if this commit matches the given filter. Prefer using commit tags rather than this method; the results can be cached.
</summary>
<param name="filter">Filter to test</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns></returns>
```

<a id="sym-12553"></a>

## GetFilesAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommit.cs, строка 80 · method

```
GetFilesAsync(int? minFiles, int? maxFiles, CancellationToken cancellationToken)
```

Комментарий исходника

```
<summary>
Gets the files for this change, relative to the root of the stream
</summary>
<param name="minFiles">Minimum number of files to return. The response will include at least this number of files, unless the commit has fewer files.</param>
<param name="maxFiles">Maximum number of files to return. Querying large number of files may cause performance issues with merge commits.</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>List of files modified by this commit</returns>
```

<a id="sym-12554"></a>

## GetFilesAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommit.cs, строка 95 · method

```
GetFilesAsync(this ICommit commit, int files, CancellationToken cancellationToken)
```

AST · строки 95–96

```
96 Результат выражения — commit.GetFilesAsync(files, files, cancellationToken)
```

<a id="sym-12555"></a>

## CommitCollectionException

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 34 · method

```
CommitCollectionException(string? message, Exception? innerException)
```

Комментарий исходника

```
<summary>
Represents errors that occur during commit collection operations.
This exception is thrown when operations on a <see cref="ICommitCollection"/> fail.

Serves as a wrapper for underlying VCS-specific exceptions, providing consistent errors for each VCS implementation
</summary>
```

<a id="sym-12556"></a>

## CreateNewAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 48 · method

```
CreateNewAsync(string path, string description, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Creates a new change
</summary>
<param name="path">Path to modify in the change</param>
<param name="description">Description of the change</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>New commit information</returns>
```

<a id="sym-12557"></a>

## GetAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 56 · method

```
GetAsync(CommitId commitId, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets a commit by id
</summary>
<param name="commitId">Commit to query</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Commit details</returns>
```

<a id="sym-12558"></a>

## GetOrderedAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 64 · method

```
GetOrderedAsync(CommitId commitId, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Gets an ordered commit id
</summary>
<param name="commitId">The commit to query</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>Numbered commit id</returns>
```

<a id="sym-12559"></a>

## SubscribeAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 87 · method

```
SubscribeAsync(CommitId minCommitId, IReadOnlyList<CommitTag>? tags = null, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Subscribes to changes from this commit source
</summary>
<param name="minCommitId">Minimum changelist number (exclusive)</param>
<param name="tags">Tags for the commit to return</param>
<param name="cancellationToken">Cancellation token for the operation</param>
<returns>New change information</returns>
```

<a id="sym-12560"></a>

## CreateNewAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 102 · method

```
CreateNewAsync(this ICommitCollection commitCollection, ITemplate template, CancellationToken cancellationToken)
```

AST · строки 102–106

```
104 Объявляет — string description = (template.SubmitDescription ?? "[Horde] New change for $(TemplateName)").Replace("$(TemplateName)", template.Name, StringComparison.OrdinalIgnoreCase);
105 Возвращает commitCollection.CreateNewAsync(template.SubmitNewChange!, description, cancellationToken)
```

<a id="sym-12561"></a>

## FindAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 118 · method

```
FindAsync(this ICommitCollection commitCollection, CommitId? minCommitId, CommitId? maxCommitId, int? maxResults = null, IReadOnlyList<CommitTag>? tags = null, CancellationToken cancellationToken = default)
```

AST · строки 118–119

```
119 Результат выражения — commitCollection.FindAsync(minCommitId: minCommitId, maxCommitId: maxCommitId, maxResults: maxResults, tags: tags, cancellationToken: cancellationToken)
```

<a id="sym-12562"></a>

## GetLastCodeChangeAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 128 · method

```
GetLastCodeChangeAsync(this ICommitCollection commitCollection, CommitId? maxCommitId, CancellationToken cancellationToken = default)
```

AST · строки 128–131

```
130 Возвращает await commitCollection.FindAsync(minCommitId: null, maxCommitId: maxCommitId, maxResults: 1, tags: [CommitTag.Code], cancellationToken: cancellationToken).FirstOrDefaultAsync(cancellationToken)
```

<a id="sym-12563"></a>

## GetLatestAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 139 · method

```
GetLatestAsync(this ICommitCollection commitCollection, CancellationToken cancellationToken = default)
```

AST · строки 139–147

```
141 Объявляет — ICommit? commit = await commitCollection.FindAsync(null, null, maxResults: 1, cancellationToken: cancellationToken).FirstOrDefaultAsync(cancellationToken);
142 Если commit == null
144   Выбрасывает исключение — throw new Exception("No changes found for stream.");
146 Возвращает commit
```

<a id="sym-12564"></a>

## GetLastCommitIdAsync

Source/Programs/Shared/EpicGames.Horde/Commits/ICommitCollection.cs, строка 155 · method

```
GetLastCommitIdAsync(this ICommitCollection commitCollection, CancellationToken cancellationToken = default)
```

AST · строки 155–159

```
157 Объявляет — ICommit commit = await GetLatestAsync(commitCollection, cancellationToken);
158 Возвращает commit.Id
```

<a id="sym-12565"></a>

## TokenReader

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 50 · method

```
TokenReader(string input)
```

Границы Ctags · строки 50–54

```
52 Записывает в Input значение input
53 Вызывает MoveNext()
```

<a id="sym-12566"></a>

## SetCurrent

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 56 · method

```
SetCurrent(int length, TokenType type, string? scalar = null)
```

AST · строки 56–61

```
58 Записывает в Length значение length
59 Записывает в Type значение type
60 Записывает в Scalar значение scalar
```

<a id="sym-12567"></a>

## MoveNext

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 63 · method

```
MoveNext()
```

AST · строки 63–172

```
65 Обновляет Offset операцией += с Length
67 Цикл с условием — while (Offset < Input.Length)
69   Выбор ветви — switch (Input[Offset])
70     Операция — { case ' ': case '\t': Offset++; break; case '(': SetCurrent(1, TokenType.Lparen); return; case ')': SetCurrent(1, TokenType.Rparen); return; case '!': if (Offset + 1 < Input.Length && Input[Offset + 1] == '=') { SetCurrent(2, TokenType.Neq); } else { SetCurrent(1, TokenType.Not); } return; case '&': if (RequireCharacter(Input, Offset + 1, '&')) { SetCurrent(2, TokenType.LogicalAnd); } return; case '|': if (RequireCharacter(Input, Offset + 1, '|')) { SetCurrent(2, TokenType.LogicalOr); } return; case '=': if (RequireCharacter(Input, Offset + 1, '=')) { SetCurrent(2, TokenType.Eq); } return; case '~': if (RequireCharacter(Input, Offset + 1, '=')) { SetCurrent(2, TokenType.Regex); } return; case '>': if (Offset + 1 < Input.Length && Input[Offset + 1] == '=') { SetCurrent(2, TokenType.Gte); } else { SetCurrent(1, TokenType.Gt); } return; case '<': if (Offset + 1 < Input.Length && Input[Offset + 1] == '=') { SetCurrent(2, TokenType.Lte); } else { SetCurrent(1, TokenType.Lt); } return; case '\"': case '\'': ParseString(); return; case char character when IsNumber(character): ParseNumber(); return; case char character when IsIdentifier(character): int endIdx = Offset + 1; while (endIdx < Input.Length && IsIdentifierTail(Input[endIdx])) { endIdx++; } TokenType type; if (endIdx == Offset + 4 && String.Compare(Input, Offset, "true", 0, 4, StringComparison.OrdinalIgnoreCase) == 0) { type = TokenType.True; } else if (endIdx == Offset + 5 && String.Compare(Input, Offset, "false", 0, 5, StringComparison.OrdinalIgnoreCase) == 0) { type = TokenType.False; } else { type = TokenType.Identifier; } SetCurrent(endIdx - Offset, type); return; default: SetCurrent(1, TokenType.Error, $"Invalid character at offset {Offset}: '{Input[Offset]}'"); return; }
171 Вызывает SetCurrent(0, TokenType.End)
```

<a id="sym-12568"></a>

## ParseString

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 174 · method

```
ParseString()
```

AST · строки 174–219

```
176 Объявляет — char quoteChar = Input[Offset];
177 Если quoteChar != '\'' && quoteChar != '\"'
179   Вызывает SetCurrent(1, TokenType.Error, $"Invalid quote character '{(char)quoteChar}' at offset {Offset}")
180   Возвращает false
183 Объявляет — int numEscapeChars = 0;
185 Объявляет — int endIdx = Offset + 1;
186 Цикл — for (; ; endIdx++)
188   Если endIdx >= Input.Length
190     Вызывает SetCurrent(endIdx - Offset, TokenType.Error, "Unterminated string in expression")
191     Возвращает false
193   Иначе
193     Если Input[endIdx] == '\\'
195       Операция — numEscapeChars++
196       Операция — endIdx++
198     Иначе
198       Если Input[endIdx] == quoteChar
200         Выходит из ближайшего цикла или switch — break;
204 Объявляет — char[] copy = new char[endIdx - (Offset + 1) - numEscapeChars];
206 Объявляет — int inputIdx = Offset + 1;
207 Объявляет — int outputIdx = 0;
208 Цикл с условием — while (outputIdx < copy.Length)
210   Если Input[inputIdx] == '\\'
212     Операция — inputIdx++
214   Записывает в copy[outputIdx++] значение Input[inputIdx++]
217 Вызывает SetCurrent(endIdx + 1 - Offset, TokenType.Scalar, new string(copy))
218 Возвращает true
```

<a id="sym-12569"></a>

## ParseNumber

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 229 · method

```
ParseNumber()
```

AST · строки 229–261

```
231 Объявляет — ulong value = 0;
233 Объявляет — int endIdx = Offset;
234 Цикл с условием — while (endIdx < Input.Length && IsNumber(Input[endIdx]))
236   Записывает в value значение (value * 10) + (uint)(Input[endIdx] - '0')
237   Операция — endIdx++
240 Если endIdx < Input.Length && IsIdentifier(Input[endIdx])
242   Объявляет — int offset = endIdx++;
243   Цикл с условием — while (endIdx < Input.Length && IsIdentifierTail(Input[endIdx]))
245     Операция — endIdx++
248   Объявляет — StringView suffix = new(Input, offset, endIdx - offset);
250   Объявляет — ulong size;
251   Если !s_sizeSuffixes.TryGetValue(suffix, out size)
253     Вызывает SetCurrent((endIdx + 1) - offset, TokenType.Error, $"'{suffix}' is not a valid numerical suffix")
254     Возвращает false
256   Обновляет value операцией *= с size
259 Вызывает SetCurrent(endIdx - Offset, TokenType.Scalar, value.ToString(CultureInfo.InvariantCulture))
260 Возвращает true
```

<a id="sym-12570"></a>

## RequireCharacter

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 263 · method

```
RequireCharacter(string text, int idx, char character)
```

AST · строки 263–271

```
265 Если idx == text.Length || text[idx] != character
267   Вызывает SetCurrent(1, TokenType.Error, $"Invalid character at position {idx}; expected '{character}'.")
268   Возвращает false
270 Возвращает true
```

<a id="sym-12571"></a>

## IsNumber

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 273 · method

```
IsNumber(char character)
```

AST · строки 273–276

```
275 Возвращает character >= '0' && character <= '9'
```

<a id="sym-12572"></a>

## IsIdentifier

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 278 · method

```
IsIdentifier(char character)
```

AST · строки 278–281

```
280 Возвращает (character >= 'a' && character <= 'z') || (character >= 'A' && character <= 'Z') || character == '_'
```

<a id="sym-12573"></a>

## IsIdentifierTail

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 283 · method

```
IsIdentifierTail(char character)
```

AST · строки 283–286

```
285 Возвращает IsIdentifier(character) || IsNumber(character) || character == '-' || character == '.'
```

<a id="sym-12574"></a>

## ConditionException

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 298 · method

```
ConditionException(string error)
```

Границы Ctags · строки 298–301

```
300 Пустое тело функции.
```

<a id="sym-12575"></a>

## Token

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 319 · method

```
Token(TokenType type, int index)
```

Границы Ctags · строки 319–323

```
321 Записывает в Type значение type
322 Записывает в Index значение (byte)index
```

<a id="sym-12576"></a>

## Condition

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 342 · method

```
Condition(string text)
```

Границы Ctags · строки 342–360

```
344 Записывает в Text значение text
346 Объявляет — TokenReader reader = new(text);
347 Если reader.Type != TokenType.End
349   Записывает в Error значение ParseOrExpr(reader)
351   Если reader.Type == TokenType.Error
353     Записывает в Error значение reader.Scalar
355   Иначе
355     Если Error == null && reader.Type != TokenType.End
357       Записывает в Error значение $"Unexpected token at offset {reader.Offset}: {reader.Token}"
```

<a id="sym-12577"></a>

## IsEmpty

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 366 · method

```
IsEmpty()
```

AST · строки 366–366

```
366 Результат выражения — _tokens.Count == 0 && IsValid()
```

<a id="sym-12578"></a>

## IsValid

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 371 · method

```
IsValid()
```

AST · строки 371–371

```
371 Результат выражения — Error == null
```

<a id="sym-12579"></a>

## Parse

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 378 · method

```
Parse(string text)
```

AST · строки 378–386

```
380 Объявляет — Condition condition = new(text);
381 Если !condition.IsValid()
383   Выбрасывает исключение — throw new ConditionException(condition.Error!);
385 Возвращает condition
```

<a id="sym-12580"></a>

## TryParse

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 393 · method

```
TryParse(string text)
```

AST · строки 393–396

```
395 Возвращает new Condition(text)
```

<a id="sym-12581"></a>

## ParseOrExpr

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 398 · method

```
ParseOrExpr(TokenReader reader)
```

AST · строки 398–411

```
400 Объявляет — int startCount = _tokens.Count;
402 Объявляет — string? error = ParseAndExpr(reader);
403 Цикл с условием — while (error == null && reader.Type == TokenType.LogicalOr)
405   Вызывает _tokens.Insert(startCount++, new Token(TokenType.LogicalOr, 0))
406   Вызывает reader.MoveNext()
407   Записывает в error значение ParseAndExpr(reader)
410 Возвращает error
```

<a id="sym-12582"></a>

## ParseAndExpr

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 413 · method

```
ParseAndExpr(TokenReader reader)
```

AST · строки 413–426

```
415 Объявляет — int startCount = _tokens.Count;
417 Объявляет — string? error = ParseBooleanExpr(reader);
418 Цикл с условием — while (error == null && reader.Type == TokenType.LogicalAnd)
420   Вызывает _tokens.Insert(startCount++, new Token(TokenType.LogicalAnd, 0))
421   Вызывает reader.MoveNext()
422   Записывает в error значение ParseBooleanExpr(reader)
425 Возвращает error
```

<a id="sym-12583"></a>

## ParseBooleanExpr

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 428 · method

```
ParseBooleanExpr(TokenReader reader)
```

AST · строки 428–450

```
430 Выбор ветви — switch (reader.Type)
431   Операция — { case TokenType.Not: _tokens.Add(new Token(reader.Type, 0)); reader.MoveNext(); if (reader.Type != TokenType.Lparen) { return $"Expected '(' at offset {reader.Offset}"; } return ParseSubExpr(reader); case TokenType.Lparen: return ParseSubExpr(reader); case TokenType.True: case TokenType.False: _tokens.Add(new Token(reader.Type, 0)); reader.MoveNext(); return null; default: return ParseComparisonExpr(reader); }
```

<a id="sym-12584"></a>

## ParseSubExpr

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 452 · method

```
ParseSubExpr(TokenReader reader)
```

AST · строки 452–469

```
454 Вызывает reader.MoveNext()
456 Объявляет — string? error = ParseOrExpr(reader);
457 Если error == null
459   Если reader.Type == TokenType.Rparen
461     Вызывает reader.MoveNext()
464   Иначе
465     Записывает в error значение $"Missing ')' at offset {reader.Offset}"
468 Возвращает error
```

<a id="sym-12585"></a>

## ParseComparisonExpr

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 471 · method

```
ParseComparisonExpr(TokenReader reader)
```

AST · строки 471–495

```
473 Объявляет — int startCount = _tokens.Count;
475 Объявляет — string? error = ParseScalarExpr(reader);
476 Если error == null
478   Выбор ветви — switch (reader.Type)
479     Операция — { case TokenType.Lt: case TokenType.Lte: case TokenType.Gt: case TokenType.Gte: case TokenType.Eq: case TokenType.Neq: case TokenType.Regex: _tokens.Insert(startCount, new Token(reader.Type, 0)); reader.MoveNext(); error = ParseScalarExpr(reader); break; }
494 Возвращает error
```

<a id="sym-12586"></a>

## ParseScalarExpr

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 497 · method

```
ParseScalarExpr(TokenReader reader)
```

AST · строки 497–519

```
499 Выбор ветви — switch (reader.Type)
500   Операция — { case TokenType.True: case TokenType.False: _tokens.Add(new Token(reader.Type, 0)); reader.MoveNext(); return null; case TokenType.Identifier: _strings.Add(reader.Token.ToString()); _tokens.Add(new Token(TokenType.Identifier, _strings.Count - 1)); reader.MoveNext(); return null; case TokenType.Scalar: _strings.Add(reader.Scalar!); _tokens.Add(new Token(TokenType.Scalar, _strings.Count - 1)); reader.MoveNext(); return null; default: return $"Unexpected token '{reader.Token}' at offset {reader.Offset}"; }
```

<a id="sym-12587"></a>

## Evaluate

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 526 · method

```
Evaluate(Func<string, IEnumerable<string>> getPropertyValues)
```

AST · строки 526–535

```
528 Если IsEmpty()
530   Возвращает true
533 Объявляет — int idx = 0;
534 Возвращает IsValid() && EvaluateCondition(ref idx, getPropertyValues)
```

<a id="sym-12588"></a>

## EvaluateCondition

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 537 · method

```
EvaluateCondition(ref int idx, Func<string, IEnumerable<string>> getPropertyValues)
```

AST · строки 537–592

```
539 Объявляет — bool lhsBool;
540 Объявляет — bool rhsBool;
541 Объявляет — IEnumerable<string> lhsScalar;
542 Объявляет — IEnumerable<string> rhsScalar;
544 Объявляет — Token token = _tokens[idx++];
545 Выбор ветви — switch (token.Type)
546   Операция — { case TokenType.True: return true; case TokenType.False: return false; case TokenType.Not: return !EvaluateCondition(ref idx, getPropertyValues); case TokenType.Eq: lhsScalar = EvaluateScalar(ref idx, getPropertyValues); rhsScalar = EvaluateScalar(ref idx, getPropertyValues); return lhsScalar.Any(x => rhsScalar.Contains(x, StringComparer.OrdinalIgnoreCase)); case TokenType.Neq: lhsScalar = EvaluateScalar(ref idx, getPropertyValues); rhsScalar = EvaluateScalar(ref idx, getPropertyValues); return !lhsScalar.Any(x => rhsScalar.Contains(x, StringComparer.OrdinalIgnoreCase)); case TokenType.LogicalOr: lhsBool = EvaluateCondition(ref idx, getPropertyValues); rhsBool = EvaluateCondition(ref idx, getPropertyValues); return lhsBool || rhsBool; case TokenType.LogicalAnd: lhsBool = EvaluateCondition(ref idx, getPropertyValues); rhsBool = EvaluateCondition(ref idx, getPropertyValues); return lhsBool && rhsBool; case TokenType.Lt: lhsScalar = EvaluateScalar(ref idx, getPropertyValues); rhsScalar = EvaluateScalar(ref idx, getPropertyValues); return AsIntegers(lhsScalar).Any(x => AsIntegers(rhsScalar).Any(y => x < y)); case TokenType.Lte: lhsScalar = EvaluateScalar(ref idx, getPropertyValues); rhsScalar = EvaluateScalar(ref idx, getPropertyValues); return AsIntegers(lhsScalar).Any(x => AsIntegers(rhsScalar).Any(y => x <= y)); case TokenType.Gt: lhsScalar = EvaluateScalar(ref idx, getPropertyValues); rhsScalar = EvaluateScalar(ref idx, getPropertyValues); return AsIntegers(lhsScalar).Any(x => AsIntegers(rhsScalar).Any(y => x > y)); case TokenType.Gte: lhsScalar = EvaluateScalar(ref idx, getPropertyValues); rhsScalar = EvaluateScalar(ref idx, getPropertyValues); return AsIntegers(lhsScalar).Any(x => AsIntegers(rhsScalar).Any(y => x >= y)); case TokenType.Regex: lhsScalar = EvaluateScalar(ref idx, getPropertyValues); rhsScalar = EvaluateScalar(ref idx, getPropertyValues); return lhsScalar.Any(x => rhsScalar.Any(y => Regex.IsMatch(x, y, RegexOptions.IgnoreCase))); default: throw new InvalidOperationException("Invalid token type"); }
```

<a id="sym-12589"></a>

## EvaluateScalar

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 594 · method

```
EvaluateScalar(ref int idx, Func<string, IEnumerable<string>> getPropertyValues)
```

AST · строки 594–605

```
596 Объявляет — Token token = _tokens[idx++];
597 Возвращает token.Type switch { TokenType.True => s_trueScalar, TokenType.False => s_falseScalar, TokenType.Identifier => getPropertyValues(_strings[token.Index]), TokenType.Scalar => [_strings[token.Index]], _ => throw new InvalidOperationException("Invalid token type") }
```

<a id="sym-12590"></a>

## AsIntegers

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 607 · method

```
AsIntegers(IEnumerable<string> scalars)
```

AST · строки 607–616

```
609 Перебор — foreach (string scalar in scalars)
611   Если Int64.TryParse(scalar, out long value)
613     Передаёт управление итератору — yield return value;
```

<a id="sym-12591"></a>

## operator Condition?

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 623 · method

```
operator Condition?(string? text)
```

Границы Ctags · строки 623–633

```
625 Если text == null
627   Возвращает null
630 Иначе
631   Возвращает new Condition(text)
```

<a id="sym-12592"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 636 · method

```
ToString()
```

AST · строки 636–636

```
636 Результат выражения — (Error != null) ? $"[Error] {Text}" : Text
```

<a id="sym-12593"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 645 · method

```
Read(CbField field)
```

AST · строки 645–655

```
647 Если field.IsNull()
649   Возвращает null!
652 Иначе
653   Возвращает Condition.TryParse(field.AsUtf8String().ToString())
```

<a id="sym-12594"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 658 · method

```
Write(CbWriter writer, Condition value)
```

AST · строки 658–668

```
660 Если value == null
662   Вызывает writer.WriteNullValue()
665 Иначе
666   Вызывает writer.WriteUtf8StringValue(new Utf8String(value.Text))
```

<a id="sym-12595"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 671 · method

```
WriteNamed(CbWriter writer, CbFieldName name, Condition value)
```

AST · строки 671–677

```
673 Если value != null
675   Вызывает writer.WriteUtf8String(name, new Utf8String(value.Text))
```

<a id="sym-12596"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 706 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 706–714

```
708 Объявляет — string? text = reader.GetString();
709 Если text == null
711   Выбрасывает исключение — throw new InvalidOperationException();
713 Возвращает Condition.Parse(text)
```

<a id="sym-12597"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Common/Condition.cs, строка 716 · method

```
Write(Utf8JsonWriter writer, Condition value, JsonSerializerOptions options)
```

AST · строки 716–719

```
718 Вызывает writer.WriteStringValue(value.ToString())
```

<a id="sym-12598"></a>

## AgentManagedProcess

Source/Programs/Shared/EpicGames.Horde/Compute/AgentManagedProcess.cs, строка 30 · method

```
AgentManagedProcess(AgentMessageChannel channel)
```

Границы Ctags · строки 30–34

```
32 Записывает в _output значение Channel.CreateUnbounded<string>()
33 Записывает в _backgroundTask значение BackgroundTask.StartNew(ctx => RunAsync(channel, ctx))
```

<a id="sym-12599"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentManagedProcess.cs, строка 37 · method

```
DisposeAsync()
```

AST · строки 37–37

```
37 Результат выражения — _backgroundTask.DisposeAsync()
```

<a id="sym-12600"></a>

## ReadLineAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentManagedProcess.cs, строка 40 · method

```
ReadLineAsync(CancellationToken cancellationToken = default)
```

AST · строки 40–47

```
42 Если !await _output.Reader.WaitToReadAsync(cancellationToken)
44   Возвращает null
46 Возвращает await _output.Reader.ReadAsync(cancellationToken)
```

<a id="sym-12601"></a>

## RunAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentManagedProcess.cs, строка 52 · method

```
RunAsync(AgentMessageChannel channel, CancellationToken cancellationToken)
```

AST · строки 52–64

```
54 Защищённый блок — try
56   Операция — await RunInternalAsync(channel, cancellationToken)
57   Вызывает _output.Writer.TryComplete()
59   Обработчик исключения — catch (Exception ex)
61     Вызывает _result.TrySetException(ex)
62     Вызывает _output.Writer.TryComplete(ex)
```

<a id="sym-12602"></a>

## RunInternalAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentManagedProcess.cs, строка 66 · method

```
RunInternalAsync(AgentMessageChannel channel, CancellationToken cancellationToken)
```

AST · строки 66–89

```
68 Цикл — for (; ; )
70   Объявляет — using AgentMessage message = await channel.ReceiveAsync(cancellationToken);
71   Выбор ветви — switch (message.Type)
72     Операция — { case AgentMessageType.Exception: ExceptionMessage exception = message.ParseExceptionMessage(); ComputeExecutionCancelledException.TryThrow(exception); throw new ComputeException("Error while executing remote process", new ComputeRemoteException(exception)); case AgentMessageType.ExecuteOutput: AppendData(message.Data.Span); break; case AgentMessageType.ExecuteResult: ExecuteProcessResponseMessage executeProcessResponse = message.ParseExecuteProcessResponse(); _result.TrySetResult(executeProcessResponse.ExitCode); return; default: message.ThrowIfUnexpectedType(); return; }
```

<a id="sym-12603"></a>

## AppendData

Source/Programs/Shared/EpicGames.Horde/Compute/AgentManagedProcess.cs, строка 91 · method

```
AppendData(ReadOnlySpan<byte> data)
```

AST · строки 91–123

```
93 Цикл — for (; ; )
95   Объявляет — int lineEnd = data.IndexOf((byte)'\n');
96   Если lineEnd == -1
98     Вызывает AppendToBuffer(data)
99     Выходит из ближайшего цикла или switch — break;
102   Объявляет — int lineLen = lineEnd;
103   Если lineLen > 0 && data[lineLen - 1] == '\r'
105     Операция — lineLen--
108   Объявляет — string str;
109   Если _bufferLength == 0
111     Записывает в str значение Encoding.UTF8.GetString(data.Slice(0, lineLen))
114   Иначе
115     Вызывает AppendToBuffer(data.Slice(0, lineLen))
116     Записывает в str значение Encoding.UTF8.GetString(_buffer.AsSpan(0, _bufferLength))
117     Записывает в _bufferLength значение 0
120   Вызывает _output.Writer.TryWrite(str)
121   Записывает в data значение data.Slice(lineEnd + 1)
```

<a id="sym-12604"></a>

## AppendToBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/AgentManagedProcess.cs, строка 125 · method

```
AppendToBuffer(ReadOnlySpan<byte> data)
```

AST · строки 125–135

```
127 Если _bufferLength + data.Length > _buffer.Length
129   Объявляет — byte[] newBuffer = new byte[_bufferLength + data.Length + 256];
130   Вызывает _buffer.AsSpan(0, _bufferLength).CopyTo(newBuffer)
131   Записывает в _buffer значение newBuffer
133 Вызывает data.CopyTo(_buffer.AsSpan(_bufferLength))
134 Обновляет _bufferLength операцией += с data.Length
```

<a id="sym-12605"></a>

## AgentMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 166 · method

```
AgentMessage(AgentMessageType type, ReadOnlyMemory<byte> data)
```

Границы Ctags · строки 166–173

```
168 Записывает в _memoryOwner значение MemoryPool<byte>.Shared.Rent(data.Length)
169 Вызывает data.CopyTo(_memoryOwner.Memory)
171 Записывает в Type значение type
172 Записывает в Data значение _memoryOwner.Memory.Slice(0, data.Length)
```

<a id="sym-12606"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 176 · method

```
Dispose()
```

AST · строки 176–179

```
178 Вызывает _memoryOwner.Dispose()
```

<a id="sym-12607"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 182 · method

```
GetMemory(int minSize = 1)
```

AST · строки 182–182

```
182 Результат выражения — Data.Slice(_position)
```

<a id="sym-12608"></a>

## Advance

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 185 · method

```
Advance(int length)
```

AST · строки 185–185

```
185 Результат выражения — _position += length
```

<a id="sym-12609"></a>

## InvalidAgentMessageException

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 196 · method

```
InvalidAgentMessageException(AgentMessage actualMessage, AgentMessageType? expectedType, ComputeRemoteException? remoteException)
```

Границы Ctags · строки 196–199

```
198 Пустое тело функции.
```

<a id="sym-12610"></a>

## ComputeExecutionCancelledException

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 212 · method

```
ComputeExecutionCancelledException()
```

Границы Ctags · строки 212–214

```
213 Пустое тело функции.
```

<a id="sym-12611"></a>

## ComputeExecutionCancelledException

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 216 · method

```
ComputeExecutionCancelledException(Exception innerException)
```

Границы Ctags · строки 216–218

```
217 Пустое тело функции.
```

<a id="sym-12612"></a>

## TryThrow

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 225 · method

```
TryThrow(ExceptionMessage em)
```

AST · строки 225–231

```
227 Если em.Message == Text
229   Выбрасывает исключение — throw new ComputeExecutionCancelledException(new ComputeRemoteException(em));
```

<a id="sym-12613"></a>

## Send

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 242 · method

```
Send()
```

Комментарий исходника

```
<summary>
Sends the current message
</summary>
```

<a id="sym-12614"></a>

## ExceptionMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 248 · method

```
ExceptionMessage(string Message, string Description)
```

Комментарий исходника

```
<summary>
Message for reporting an error
</summary>
```

<a id="sym-12615"></a>

## ForkMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 255 · method

```
ForkMessage(int ChannelId, int BufferSize)
```

Комментарий исходника

```
<summary>
Message requesting that the message loop be forked
</summary>
<param name="ChannelId">New channel to communicate on</param>
<param name="BufferSize">Size of the buffer</param>
```

<a id="sym-12616"></a>

## UploadFilesMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 262 · method

```
UploadFilesMessage(string Name, BlobLocator Locator)
```

Комментарий исходника

```
<summary>
Extract files from a bundle to a path in the remote sandbox
</summary>
<param name="Name">Path to extract the files to</param>
<param name="Locator">Locator for the tree to extract</param>
```

<a id="sym-12617"></a>

## DeleteFilesMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 268 · method

```
DeleteFilesMessage(IReadOnlyList<string> Filter)
```

Комментарий исходника

```
<summary>
Deletes files or directories in the remote
</summary>
<param name="Filter">Filter for files to delete</param>
```

<a id="sym-12618"></a>

## ExecuteProcessMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 279 · method

```
ExecuteProcessMessage(string Executable, IReadOnlyList<string> Arguments, string? WorkingDir, IReadOnlyDictionary<string, string?> EnvVars, ExecuteProcessFlags Flags, string? ContainerImageUrl)
```

Комментарий исходника

```
<summary>
Message to execute a new child process
</summary>
<param name="Executable">Executable path</param>
<param name="Arguments">Arguments for the executable</param>
<param name="WorkingDir">Working directory to execute in</param>
<param name="EnvVars">Environment variables for the child process. Null values unset variables.</param>
<param name="Flags">Additional execution flags</param>
<param name="ContainerImageUrl">URL to container image. If specified, process will be executed inside this container</param>
```

<a id="sym-12619"></a>

## ExecuteProcessResponseMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 285 · method

```
ExecuteProcessResponseMessage(int ExitCode)
```

Комментарий исходника

```
<summary>
Response from executing a child process
</summary>
<param name="ExitCode">Exit code for the process</param>
```

<a id="sym-12620"></a>

## ReadBlobMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 290 · method

```
ReadBlobMessage(BlobLocator Locator, int Offset, int Length)
```

Комментарий исходника

```
<summary>
Creates a blob read request
</summary>
```

<a id="sym-12621"></a>

## XorRequestMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 297 · method

```
XorRequestMessage(ReadOnlyMemory<byte> Data, byte Value)
```

Комментарий исходника

```
<summary>
Message for running an XOR command
</summary>
<param name="Data">Data to xor</param>
<param name="Value">Value to XOR with</param>
```

<a id="sym-12622"></a>

## CloseAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 307 · method

```
CloseAsync(this AgentMessageChannel channel, CancellationToken cancellationToken = default)
```

AST · строки 307–311

```
309 Объявляет — using IAgentMessageBuilder message = await channel.CreateMessageAsync(AgentMessageType.None, cancellationToken);
310 Вызывает message.Send()
```

<a id="sym-12623"></a>

## PingAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 316 · method

```
PingAsync(this AgentMessageChannel channel, CancellationToken cancellationToken = default)
```

AST · строки 316–320

```
318 Объявляет — using IAgentMessageBuilder message = await channel.CreateMessageAsync(AgentMessageType.Ping, cancellationToken);
319 Вызывает message.Send()
```

<a id="sym-12624"></a>

## SendExceptionAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 325 · method

```
SendExceptionAsync(this AgentMessageChannel channel, Exception ex, CancellationToken cancellationToken = default)
```

AST · строки 325–325

```
325 Результат выражения — SendExceptionAsync(channel, ex.Message, ex.ToString(), cancellationToken)
```

<a id="sym-12625"></a>

## SendExceptionAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 330 · method

```
SendExceptionAsync(this AgentMessageChannel channel, string description, string trace, CancellationToken cancellationToken = default)
```

AST · строки 330–336

```
332 Объявляет — using IAgentMessageBuilder message = await channel.CreateMessageAsync(AgentMessageType.Exception, cancellationToken);
333 Вызывает message.WriteString(description)
334 Вызывает message.WriteString(trace)
335 Вызывает message.Send()
```

<a id="sym-12626"></a>

## ParseExceptionMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 341 · method

```
ParseExceptionMessage(this AgentMessage message)
```

AST · строки 341–346

```
343 Объявляет — string msg = message.ReadString();
344 Объявляет — string description = message.ReadString();
345 Возвращает new ExceptionMessage(msg, description)
```

<a id="sym-12627"></a>

## ForkAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 351 · method

```
ForkAsync(this AgentMessageChannel channel, int channelId, int bufferSize, CancellationToken cancellationToken = default)
```

AST · строки 351–357

```
353 Объявляет — using IAgentMessageBuilder message = await channel.CreateMessageAsync(AgentMessageType.Fork, cancellationToken);
354 Вызывает message.WriteInt32(channelId)
355 Вызывает message.WriteInt32(bufferSize)
356 Вызывает message.Send()
```

<a id="sym-12628"></a>

## ParseForkMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 362 · method

```
ParseForkMessage(this AgentMessage message)
```

AST · строки 362–367

```
364 Объявляет — int channelId = message.ReadInt32();
365 Объявляет — int bufferSize = message.ReadInt32();
366 Возвращает new ForkMessage(channelId, bufferSize)
```

<a id="sym-12629"></a>

## AttachAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 372 · method

```
AttachAsync(this AgentMessageChannel channel, CancellationToken cancellationToken = default)
```

AST · строки 372–376

```
374 Объявляет — using IAgentMessageBuilder message = await channel.CreateMessageAsync(AgentMessageType.Attach, cancellationToken);
375 Вызывает message.Send()
```

<a id="sym-12630"></a>

## WaitForAttachAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 384 · method

```
WaitForAttachAsync(this AgentMessageChannel channel, CancellationToken cancellationToken = default)
```

AST · строки 384–388

```
386 Объявляет — using AgentMessage message = await channel.ReceiveAsync(cancellationToken);
387 Вызывает message.ThrowIfUnexpectedType(AgentMessageType.Attach)
```

<a id="sym-12631"></a>

## ThrowIfUnexpectedType

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 395 · method

```
ThrowIfUnexpectedType(this AgentMessage message, AgentMessageType? expectedType = null)
```

AST · строки 395–407

```
397 Если message.Type == expectedType
399   Завершает вызов без значения
402 Объявляет — ComputeRemoteException? cre = message.Type == AgentMessageType.Exception ? new ComputeRemoteException(message.ParseExceptionMessage()) : null;
406 Выбрасывает исключение — throw new InvalidAgentMessageException(message, expectedType, cre);
```

<a id="sym-12632"></a>

## RunStorageServerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 411 · method

```
RunStorageServerAsync(this AgentMessageChannel channel, IStorageBackend storage, CancellationToken cancellationToken = default)
```

AST · строки 411–431

```
413 Цикл — for (; ; )
415   Объявляет — AgentMessage message = await channel.ReceiveAsync(cancellationToken);
416   Если message.Type != AgentMessageType.ReadBlob
418     Возвращает message
421   Защищённый блок — try
423     Объявляет — ReadBlobMessage readBlob = message.ParseReadBlobRequest();
424     Операция — await SendBlobDataAsync(channel, readBlob, storage, cancellationToken)
426   finally
428     Вызывает message.Dispose()
```

<a id="sym-12633"></a>

## UploadFilesAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 436 · method

```
UploadFilesAsync(this AgentMessageChannel channel, string path, BlobLocator locator, IStorageBackend storage, CancellationToken cancellationToken = default)
```

AST · строки 436–447

```
438 Область использования — using (IAgentMessageBuilder request = await channel.CreateMessageAsync(AgentMessageType.WriteFiles, cancellationToken))
440   Вызывает request.WriteString(path)
441   Вызывает request.WriteString($"{IoHash.Zero}@{locator}")
442   Вызывает request.Send()
445 Объявляет — using AgentMessage response = await RunStorageServerAsync(channel, storage, cancellationToken);
446 Вызывает response.ThrowIfUnexpectedType(AgentMessageType.WriteFilesResponse)
```

<a id="sym-12634"></a>

## ParseUploadFilesMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 452 · method

```
ParseUploadFilesMessage(this AgentMessage message)
```

AST · строки 452–465

```
454 Объявляет — string name = message.ReadString();
455 Объявляет — string path = message.ReadString();
457 Объявляет — int atIdx = path.IndexOf('@', StringComparison.Ordinal);
458 Если atIdx != -1
460   Записывает в path значение path.Substring(atIdx + 1)
463 Объявляет — BlobLocator locator = new(path);
464 Возвращает new UploadFilesMessage(name, locator)
```

<a id="sym-12635"></a>

## DeleteFilesAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 473 · method

```
DeleteFilesAsync(this AgentMessageChannel channel, IReadOnlyList<string> paths, CancellationToken cancellationToken)
```

AST · строки 473–478

```
475 Объявляет — using IAgentMessageBuilder request = await channel.CreateMessageAsync(AgentMessageType.DeleteFiles, cancellationToken);
476 Вызывает request.WriteList(paths, MemoryWriterExtensions.WriteString)
477 Вызывает request.Send()
```

<a id="sym-12636"></a>

## ParseDeleteFilesMessage

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 483 · method

```
ParseDeleteFilesMessage(this AgentMessage message)
```

AST · строки 483–487

```
485 Объявляет — List<string> files = message.ReadList(MemoryReaderExtensions.ReadString);
486 Возвращает new DeleteFilesMessage(files)
```

<a id="sym-12637"></a>

## ExecuteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 498 · method

```
ExecuteAsync(this AgentMessageChannel channel, string executable, IReadOnlyList<string> arguments, string? workingDir, IReadOnlyDictionary<string, string?>? envVars, CancellationToken cancellationToken = default)
```

AST · строки 498–509

```
500 Область использования — using (IAgentMessageBuilder request = await channel.CreateMessageAsync(AgentMessageType.ExecuteV1, cancellationToken))
502   Вызывает request.WriteString(executable)
503   Вызывает request.WriteList(arguments, MemoryWriterExtensions.WriteString)
504   Вызывает request.WriteOptionalString(workingDir)
505   Вызывает request.WriteDictionary(envVars ?? new Dictionary<string, string?>(), MemoryWriterExtensions.WriteString, MemoryWriterExtensions.WriteOptionalString)
506   Вызывает request.Send()
508 Возвращает new AgentManagedProcess(channel)
```

<a id="sym-12638"></a>

## ExecuteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 521 · method

```
ExecuteAsync(this AgentMessageChannel channel, string executable, IReadOnlyList<string> arguments, string? workingDir, IReadOnlyDictionary<string, string?>? envVars, ExecuteProcessFlags flags = ExecuteProcessFlags.None, CancellationToken cancellationToken = default)
```

AST · строки 521–533

```
523 Область использования — using (IAgentMessageBuilder request = await channel.CreateMessageAsync(AgentMessageType.ExecuteV2, cancellationToken))
525   Вызывает request.WriteString(executable)
526   Вызывает request.WriteList(arguments, MemoryWriterExtensions.WriteString)
527   Вызывает request.WriteOptionalString(workingDir)
528   Вызывает request.WriteDictionary(envVars ?? new Dictionary<string, string?>(), MemoryWriterExtensions.WriteString, MemoryWriterExtensions.WriteOptionalString)
529   Вызывает request.WriteInt32((int)flags)
530   Вызывает request.Send()
532 Возвращает new AgentManagedProcess(channel)
```

<a id="sym-12639"></a>

## ExecuteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 546 · method

```
ExecuteAsync(this AgentMessageChannel channel, string executable, IReadOnlyList<string> arguments, string? workingDir, IReadOnlyDictionary<string, string?>? envVars, ExecuteProcessFlags flags, string? containerImageUrl, CancellationToken cancellationToken = default)
```

AST · строки 546–559

```
548 Область использования — using (IAgentMessageBuilder request = await channel.CreateMessageAsync(AgentMessageType.ExecuteV3, cancellationToken))
550   Вызывает request.WriteString(executable)
551   Вызывает request.WriteList(arguments, MemoryWriterExtensions.WriteString)
552   Вызывает request.WriteOptionalString(workingDir)
553   Вызывает request.WriteDictionary(envVars ?? new Dictionary<string, string?>(), MemoryWriterExtensions.WriteString, MemoryWriterExtensions.WriteOptionalString)
554   Вызывает request.WriteInt32((int)flags)
555   Вызывает request.WriteString(containerImageUrl ?? "")
556   Вызывает request.Send()
558 Возвращает new AgentManagedProcess(channel)
```

<a id="sym-12640"></a>

## ParseExecuteProcessV1Message

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 564 · method

```
ParseExecuteProcessV1Message(this AgentMessage message)
```

AST · строки 564–571

```
566 Объявляет — string executable = message.ReadString();
567 Объявляет — List<string> arguments = message.ReadList(MemoryReaderExtensions.ReadString);
568 Объявляет — string? workingDir = message.ReadOptionalString();
569 Объявляет — Dictionary<string, string?> envVars = message.ReadDictionary(MemoryReaderExtensions.ReadString, MemoryReaderExtensions.ReadOptionalString);
570 Возвращает new ExecuteProcessMessage(executable, arguments, workingDir, envVars, ExecuteProcessFlags.None, null)
```

<a id="sym-12641"></a>

## ParseExecuteProcessV2Message

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 576 · method

```
ParseExecuteProcessV2Message(this AgentMessage message)
```

AST · строки 576–584

```
578 Объявляет — string executable = message.ReadString();
579 Объявляет — List<string> arguments = message.ReadList(MemoryReaderExtensions.ReadString);
580 Объявляет — string? workingDir = message.ReadOptionalString();
581 Объявляет — Dictionary<string, string?> envVars = message.ReadDictionary(MemoryReaderExtensions.ReadString, MemoryReaderExtensions.ReadOptionalString);
582 Объявляет — ExecuteProcessFlags flags = (ExecuteProcessFlags)message.ReadInt32();
583 Возвращает new ExecuteProcessMessage(executable, arguments, workingDir, envVars, flags, null)
```

<a id="sym-12642"></a>

## ParseExecuteProcessV3Message

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 589 · method

```
ParseExecuteProcessV3Message(this AgentMessage message)
```

AST · строки 589–598

```
591 Объявляет — string executable = message.ReadString();
592 Объявляет — List<string> arguments = message.ReadList(MemoryReaderExtensions.ReadString);
593 Объявляет — string? workingDir = message.ReadOptionalString();
594 Объявляет — Dictionary<string, string?> envVars = message.ReadDictionary(MemoryReaderExtensions.ReadString, MemoryReaderExtensions.ReadOptionalString);
595 Объявляет — ExecuteProcessFlags flags = (ExecuteProcessFlags)message.ReadInt32();
596 Объявляет — string containerImageUrl = message.ReadString();
597 Возвращает new ExecuteProcessMessage(executable, arguments, workingDir, envVars, flags, String.IsNullOrEmpty(containerImageUrl) ? null : containerImageUrl)
```

<a id="sym-12643"></a>

## SendExecuteOutputAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 603 · method

```
SendExecuteOutputAsync(this AgentMessageChannel channel, ReadOnlyMemory<byte> data, CancellationToken cancellationToken = default)
```

AST · строки 603–608

```
605 Объявляет — using IAgentMessageBuilder message = await channel.CreateMessageAsync(AgentMessageType.ExecuteOutput, data.Length + 20, cancellationToken);
606 Вызывает message.WriteFixedLengthBytes(data.Span)
607 Вызывает message.Send()
```

<a id="sym-12644"></a>

## SendExecuteResultAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 616 · method

```
SendExecuteResultAsync(this AgentMessageChannel channel, int exitCode, CancellationToken cancellationToken = default)
```

AST · строки 616–621

```
618 Объявляет — using IAgentMessageBuilder builder = await channel.CreateMessageAsync(AgentMessageType.ExecuteResult, cancellationToken);
619 Вызывает builder.WriteInt32(exitCode)
620 Вызывает builder.Send()
```

<a id="sym-12645"></a>

## ParseExecuteProcessResponse

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 626 · method

```
ParseExecuteProcessResponse(this AgentMessage message)
```

AST · строки 626–630

```
628 Объявляет — int exitCode = message.ReadInt32();
629 Возвращает new ExecuteProcessResponseMessage(exitCode)
```

<a id="sym-12646"></a>

## ParseReadBlobRequest

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 641 · method

```
ParseReadBlobRequest(this AgentMessage message)
```

AST · строки 641–647

```
643 Объявляет — BlobLocator locator = new(message.ReadUtf8String());
644 Объявляет — int offset = (int)message.ReadUnsignedVarInt();
645 Объявляет — int length = (int)message.ReadUnsignedVarInt();
646 Возвращает new ReadBlobMessage(locator, offset, length)
```

<a id="sym-12647"></a>

## BlobDataStream

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 656 · method

```
BlobDataStream(AgentMessage message)
```

Границы Ctags · строки 656–660

```
659 Записывает в _message значение message
```

<a id="sym-12648"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 662 · method

```
Dispose(bool disposing)
```

AST · строки 662–670

```
664 Вызывает base.Dispose(disposing)
666 Если disposing
668   Вызывает _message.Dispose()
```

<a id="sym-12649"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 682 · method

```
ReadBlobAsync(this AgentMessageChannel channel, string path, int offset, int length, CancellationToken cancellationToken = default)
```

AST · строки 682–721

```
684 Область использования — using (IAgentMessageBuilder request = await channel.CreateMessageAsync(AgentMessageType.ReadBlob, cancellationToken))
686   Вызывает request.WriteString(path)
687   Вызывает request.WriteUnsignedVarInt(offset)
688   Вызывает request.WriteUnsignedVarInt(length)
689   Вызывает request.Send()
692 Объявляет — byte[]? buffer = null;
693 Цикл — for (; ; )
695   Объявляет — AgentMessage? response = null;
696   Защищённый блок — try
698     Записывает в response значение await channel.ReceiveAsync(cancellationToken)
699     Вызывает response.ThrowIfUnexpectedType(AgentMessageType.ReadBlobResponse)
701     Объявляет — int chunkOffset = BinaryPrimitives.ReadInt32LittleEndian(response.Data.Span.Slice(0, 4));
702     Объявляет — int chunkLength = response.Data.Length - 8;
703     Объявляет — int totalLength = BinaryPrimitives.ReadInt32LittleEndian(response.Data.Span.Slice(4, 4));
705     Обновляет buffer операцией ??= с new byte[totalLength]
706     Вызывает response.Data.Slice(8).CopyTo(buffer.AsMemory(chunkOffset))
708     Если chunkOffset + chunkLength == totalLength
710       Выходит из ближайшего цикла или switch — break;
713     Обработчик исключения — catch
715       Вызывает response?.Dispose()
716       Выбрасывает исключение — throw;
720 Возвращает buffer
```

<a id="sym-12650"></a>

## SendBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 730 · method

```
SendBlobDataAsync(this AgentMessageChannel channel, ReadBlobMessage message, IStorageBackend storage, CancellationToken cancellationToken = default)
```

AST · строки 730–733

```
732 Возвращает SendBlobDataAsync(channel, message.Locator, message.Offset, message.Length, storage, cancellationToken)
```

<a id="sym-12651"></a>

## SendBlobDataAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 744 · method

```
SendBlobDataAsync(this AgentMessageChannel channel, BlobLocator locator, int offset, int length, IStorageBackend storage, CancellationToken cancellationToken = default)
```

AST · строки 744–769

```
746 Объявляет — using Stream stream = await storage.OpenBlobAsync(locator, offset, (length == 0) ? null : length, cancellationToken);
748 Объявляет — const int MaxChunkSize = 512 * 1024;
749 Цикл — for (int chunkOffset = 0; ;)
751   Объявляет — int chunkLength = (int)Math.Min(stream.Length - chunkOffset, MaxChunkSize);
752   Область использования — using (IAgentMessageBuilder response = await channel.CreateMessageAsync(AgentMessageType.ReadBlobResponse, chunkLength + 128, cancellationToken))
754     Вызывает response.WriteInt32(chunkOffset)
755     Вызывает response.WriteInt32((int)stream.Length)
757     Объявляет — Memory<byte> memory = response.GetMemoryAndAdvance(chunkLength);
758     Операция — await stream.ReadFixedLengthBytesAsync(memory, cancellationToken)
760     Вызывает response.Send()
763   Обновляет chunkOffset операцией += с chunkLength
764   Если chunkOffset == stream.Length
766     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-12652"></a>

## SendXorRequestAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 778 · method

```
SendXorRequestAsync(this AgentMessageChannel channel, ReadOnlyMemory<byte> data, byte value, CancellationToken cancellationToken = default)
```

AST · строки 778–784

```
780 Объявляет — using IAgentMessageBuilder message = await channel.CreateMessageAsync(AgentMessageType.XorRequest, cancellationToken);
781 Вызывает message.WriteFixedLengthBytes(data.Span)
782 Вызывает message.WriteUInt8(value)
783 Вызывает message.Send()
```

<a id="sym-12653"></a>

## AsXorRequest

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessage.cs, строка 789 · method

```
AsXorRequest(this AgentMessage message)
```

AST · строки 789–793

```
791 Объявляет — ReadOnlyMemory<byte> data = message.Data;
792 Возвращает new XorRequestMessage(data[0..^1], data.Span[^1])
```

<a id="sym-12654"></a>

## MessageBuilder

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 36 · method

```
MessageBuilder(AgentMessageChannel channel, ComputeBufferWriter sendBufferWriter, AgentMessageType type)
```

Границы Ctags · строки 36–42

```
38 Записывает в _channel значение channel
39 Записывает в _sendBufferWriter значение sendBufferWriter
40 Записывает в _type значение type
41 Записывает в _length значение 0
```

<a id="sym-12655"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 44 · method

```
Dispose()
```

AST · строки 44–50

```
46 Если _channel._currentBuilder == this
48   Записывает в _channel._currentBuilder значение null
```

<a id="sym-12656"></a>

## Send

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 52 · method

```
Send()
```

AST · строки 52–65

```
54 Объявляет — Span<byte> header = _sendBufferWriter.GetWriteBuffer().Span;
55 Записывает в header[0] значение (byte)_type
56 Вызывает BinaryPrimitives.WriteInt32LittleEndian(header.Slice(1, 4), _length)
63 Вызывает _sendBufferWriter.AdvanceWritePosition(HeaderLength + _length)
64 Записывает в _length значение 0
```

<a id="sym-12657"></a>

## Advance

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 68 · method

```
Advance(int count)
```

AST · строки 68–68

```
68 Результат выражения — _length += count
```

<a id="sym-12658"></a>

## GetMemory

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 71 · method

```
GetMemory(int sizeHint = 0)
```

AST · строки 71–71

```
71 Результат выражения — _sendBufferWriter.GetWriteBuffer().Slice(HeaderLength + _length)
```

<a id="sym-12659"></a>

## GetSpan

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 74 · method

```
GetSpan(int sizeHint = 0)
```

AST · строки 74–74

```
74 Результат выражения — GetMemory(sizeHint).Span
```

<a id="sym-12660"></a>

## AgentMessageChannel

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 100 · method

```
AgentMessageChannel(int channelId, ComputeProtocol protocol, ComputeBufferReader recvBufferReader, ComputeBufferWriter sendBufferWriter, ILogger logger)
```

Границы Ctags · строки 100–107

```
102 Записывает в _channelId значение channelId
103 Записывает в _protocol значение protocol
104 Записывает в _recvBufferReader значение recvBufferReader.AddRef()
105 Записывает в _sendBufferWriter значение sendBufferWriter.AddRef()
106 Записывает в _logger значение logger
```

<a id="sym-12661"></a>

## AgentMessageChannel

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 117 · method

```
AgentMessageChannel(ComputeSocket socket, int channelId, ComputeBuffer recvBuffer, ComputeBuffer sendBuffer, ILogger logger)
```

Границы Ctags · строки 117–126

```
119 Вызывает socket.AttachRecvBuffer(channelId, recvBuffer)
120 Вызывает socket.AttachSendBuffer(channelId, sendBuffer)
121 Записывает в _channelId значение channelId
122 Записывает в _protocol значение socket.Protocol
123 Записывает в _recvBufferReader значение recvBuffer.CreateReader()
124 Записывает в _sendBufferWriter значение sendBuffer.CreateWriter()
125 Записывает в _logger значение logger
```

<a id="sym-12662"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 131 · method

```
Dispose()
```

AST · строки 131–137

```
133 Вызывает _currentBuilder?.Dispose()
135 Вызывает _sendBufferWriter.Dispose()
136 Вызывает _recvBufferReader.Dispose()
```

<a id="sym-12663"></a>

## MarkComplete

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 142 · method

```
MarkComplete()
```

AST · строки 142–145

```
144 Вызывает _sendBufferWriter.MarkComplete()
```

<a id="sym-12664"></a>

## ReceiveAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 148 · method

```
ReceiveAsync(CancellationToken cancellationToken)
```

AST · строки 148–177

```
150 Цикл с условием — while (!_recvBufferReader.IsComplete)
152   Объявляет — ReadOnlyMemory<byte> memory = _recvBufferReader.GetReadBuffer();
153   Если memory.Length < HeaderLength
155     Операция — await _recvBufferReader.WaitToReadAsync(HeaderLength, cancellationToken)
156     Переходит к следующей итерации — continue;
159   Объявляет — int messageLength = BinaryPrimitives.ReadInt32LittleEndian(memory.Span.Slice(1, 4));
160   Если memory.Length < HeaderLength + messageLength
162     Операция — await _recvBufferReader.WaitToReadAsync(HeaderLength + messageLength, cancellationToken)
163     Переходит к следующей итерации — continue;
166   Объявляет — AgentMessageType type = (AgentMessageType)memory.Span[0];
167   Объявляет — AgentMessage message = new(type, memory.Slice(HeaderLength, messageLength));
173   Вызывает _recvBufferReader.AdvanceReadPosition(HeaderLength + messageLength)
174   Возвращает message
176 Возвращает new AgentMessage(AgentMessageType.None, ReadOnlyMemory<byte>.Empty)
```

<a id="sym-12665"></a>

## LogMessageInfo

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 180 · method

```
LogMessageInfo(string verb, AgentMessageType type, ReadOnlySpan<byte> data)
```

AST · строки 180–192

```
182 Объявляет — StringBuilder bytes = new();
183 Цикл — for (int offset = 0; offset < 16 && offset < data.Length; offset++)
185   Вызывает bytes.Append($" {data[offset]:X2}")
187 Если data.Length > 16
189   Вызывает bytes.Append("..")
191 Вызывает _logger.LogTrace("{Verb} {ChannelId} {Type,-18} [{Length,10:n0}] = {Bytes}", verb, _channelId, type, data.Length, bytes.ToString())
```

<a id="sym-12666"></a>

## CreateMessageAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 195 · method

```
CreateMessageAsync(AgentMessageType type, int maxSize, CancellationToken cancellationToken)
```

AST · строки 195–206

```
197 Если _currentBuilder != null
199   Выбрасывает исключение — throw new InvalidOperationException("Only one writer can be active at a time. Dispose of the previous writer first.");
202 Операция — await _sendBufferWriter.WaitToWriteAsync(maxSize, cancellationToken)
204 Записывает в _currentBuilder значение new MessageBuilder(this, _sendBufferWriter, type)
205 Возвращает _currentBuilder
```

<a id="sym-12667"></a>

## CreateAgentMessageChannel

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 219 · method

```
CreateAgentMessageChannel(this ComputeSocket socket, int channelId)
```

AST · строки 219–220

```
220 Результат выражения — socket.CreateAgentMessageChannel(channelId, 65536)
```

<a id="sym-12668"></a>

## CreateAgentMessageChannel

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 228 · method

```
CreateAgentMessageChannel(this ComputeSocket socket, int channelId, int bufferSize)
```

AST · строки 228–229

```
229 Результат выражения — socket.CreateAgentMessageChannel(channelId, bufferSize, bufferSize)
```

<a id="sym-12669"></a>

## CreateAgentMessageChannel

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 238 · method

```
CreateAgentMessageChannel(this ComputeSocket socket, int channelId, int sendBufferSize, int recvBufferSize)
```

AST · строки 238–243

```
240 Объявляет — using ComputeBuffer sendBuffer = new PooledBuffer(sendBufferSize);
241 Объявляет — using ComputeBuffer recvBuffer = new PooledBuffer(recvBufferSize);
242 Возвращает new AgentMessageChannel(socket, channelId, sendBuffer, recvBuffer, socket.Logger)
```

<a id="sym-12670"></a>

## ReceiveAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 252 · method

```
ReceiveAsync(this AgentMessageChannel channel, AgentMessageType type, CancellationToken cancellationToken = default)
```

AST · строки 252–257

```
254 Объявляет — AgentMessage message = await channel.ReceiveAsync(cancellationToken);
255 Вызывает message.ThrowIfUnexpectedType(type)
256 Возвращает message
```

<a id="sym-12671"></a>

## CreateMessageAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 266 · method

```
CreateMessageAsync(this AgentMessageChannel channel, AgentMessageType type, CancellationToken cancellationToken)
```

AST · строки 266–269

```
268 Возвращает channel.CreateMessageAsync(type, 1024, cancellationToken)
```

<a id="sym-12672"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageChannel.cs, строка 277 · method

```
SendAsync(this AgentMessageChannel channel, AgentMessage message, CancellationToken cancellationToken)
```

AST · строки 277–284

```
279 Область использования — using (IAgentMessageBuilder builder = await channel.CreateMessageAsync(message.Type, message.Data.Length, cancellationToken))
281   Вызывает builder.WriteFixedLengthBytes(message.Data.Span)
282   Вызывает builder.Send()
```

<a id="sym-12673"></a>

## AgentMessageHandler

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 43 · method

```
AgentMessageHandler(DirectoryReference sandboxDir, Dictionary<string, string?>? envVars, bool executeInProcess, string? wineExecutablePath, string? containerEngineExecutable, ILogger logger)
```

Границы Ctags · строки 43–51

```
45 Записывает в _sandboxDir значение sandboxDir
46 Записывает в _envVars значение envVars ?? []
47 Записывает в _executeInProcess значение executeInProcess
48 Записывает в _wineExecutablePath значение wineExecutablePath
49 Записывает в _containerEngineExecutable значение containerEngineExecutable
50 Записывает в _logger значение logger
```

<a id="sym-12674"></a>

## RunAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 58 · method

```
RunAsync(ComputeSocket socket, CancellationToken cancellationToken)
```

AST · строки 58–82

```
63 Объявляет — using CancellationTokenSource cancellationSource = CancellationTokenSource.CreateLinkedTokenSource(cancellationToken);
64 Объявляет — ExceptionDispatchInfo? exceptionInfo = null;
66 Вложенное определение — async Task PostExceptionAsync(Exception ex)
73 Операция — await RunAsync(socket, 0, 4 * 1024 * 1024, PostExceptionAsync, cancellationSource.Token)
76 Вызывает cancellationToken.ThrowIfCancellationRequested()
79 Операция — #pragma warning disable CA1508 // Static analyzer doesn't understand how this can be non-null
80 Вызывает exceptionInfo?.Throw()
81 Операция — #pragma warning restore CA1508
```

<a id="sym-12675"></a>

## RunAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 84 · method

```
RunAsync(ComputeSocket socket, int channelId, int bufferSize, Func<Exception, Task> postException, CancellationToken cancellationToken)
```

AST · строки 84–167

```
86 Объявляет — List<Task> childTasks = [];
87 Объявляет — using AgentMessageChannel channel = socket.CreateAgentMessageChannel(channelId, bufferSize);
88 Защищённый блок — try
90   Операция — await channel.AttachAsync(cancellationToken)
92   Цикл — for (; ; )
94     Объявляет — using AgentMessage message = await channel.ReceiveAsync(cancellationToken);
95     Вызывает _logger.LogDebug("Compute Channel {ChannelId}: {MessageType}", channelId, message.Type)
97     Выбор ветви — switch (message.Type)
98       Операция — { case AgentMessageType.None: return; case AgentMessageType.Ping: await channel.PingAsync(cancellationToken); break; case AgentMessageType.Fork: { ForkMessage fork = message.ParseForkMessage(); childTasks.Add(Task.Run(() => RunAsync(socket, fork.ChannelId, fork.BufferSize, postException, cancellationToken), cancellationToken)); } break; case AgentMessageType.WriteFiles: { UploadFilesMessage writeFiles = message.ParseUploadFilesMessage(); await WriteFilesAsync(channel, writeFiles.Name, writeFiles.Locator, cancellationToken: cancellationToken); } break; case AgentMessageType.DeleteFiles: { DeleteFilesMessage deleteFiles = message.ParseDeleteFilesMessage(); DeleteFiles(deleteFiles.Filter); } break; case AgentMessageType.ExecuteV1: { ExecuteProcessMessage ep = message.ParseExecuteProcessV1Message(); await ExecuteProcessAsync(socket, channel, ep.Executable, ep.Arguments, ep.WorkingDir, ep.ContainerImageUrl, ep.EnvVars, ep.Flags, cancellationToken); } break; case AgentMessageType.ExecuteV2: { ExecuteProcessMessage ep = message.ParseExecuteProcessV2Message(); await ExecuteProcessAsync(socket, channel, ep.Executable, ep.Arguments, ep.WorkingDir, ep.ContainerImageUrl, ep.EnvVars, ep.Flags, cancellationToken); } break; case AgentMessageType.ExecuteV3: { ExecuteProcessMessage ep = message.ParseExecuteProcessV3Message(); await ExecuteProcessAsync(socket, channel, ep.Executable, ep.Arguments, ep.WorkingDir, ep.ContainerImageUrl, ep.EnvVars, ep.Flags, cancellationToken); } break; case AgentMessageType.XorRequest: { XorRequestMessage xorRequest = message.AsXorRequest(); await RunXorAsync(channel, xorRequest.Data, xorRequest.Value, cancellationToken); } break; default: message.ThrowIfUnexpectedType(); return; }
152   Обработчик исключения — catch (OperationCanceledException ex)
155     Вызывает _logger.LogDebug(ex, "Compute Channel {ChannelId}: Cancelled.", channelId)
157   Обработчик исключения — catch (Exception ex)
159     Вызывает _logger.LogInformation(ex, "Compute Channel {ChannelId}: Exception: {Message}", channelId, ex.Message)
160     Операция — await channel.SendExceptionAsync(ex, cancellationToken)
161     Операция — await postException(ex)
163 finally
165   Операция — await Task.WhenAll(childTasks)
```

<a id="sym-12676"></a>

## RunXorAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 169 · method

```
RunXorAsync(AgentMessageChannel channel, ReadOnlyMemory<byte> source, byte value, CancellationToken cancellationToken)
```

AST · строки 169–174

```
171 Объявляет — using IAgentMessageBuilder response = await channel.CreateMessageAsync(AgentMessageType.XorResponse, source.Length, cancellationToken);
172 Вызывает XorData(source.Span, response.GetSpanAndAdvance(source.Length), value)
173 Вызывает response.Send()
```

<a id="sym-12677"></a>

## XorData

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 176 · method

```
XorData(ReadOnlySpan<byte> source, Span<byte> target, byte value)
```

AST · строки 176–182

```
178 Цикл — for (int idx = 0; idx < source.Length; idx++)
180   Записывает в target[idx] значение (byte)(source[idx] ^ value)
```

<a id="sym-12678"></a>

## WriteFilesAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 184 · method

```
WriteFilesAsync(AgentMessageChannel channel, string path, BlobLocator locator, BlobSerializerOptions? options = null, CancellationToken cancellationToken = default)
```

AST · строки 184–207

```
186 Объявляет — using AgentStorageBackend innerStore = new(channel);
187 Объявляет — await using BundleCache cache = new(new BundleCacheOptions { HeaderCacheSize = 10 * 1024 * 1024, PacketCacheSize = 128 * 1024 * 1024 });
189 Объявляет — BundleOptions bundleOptions = ComputeProtocolUtilities.GetBundleOptions(channel.Protocol);
190 Объявляет — BundleStorageNamespace store = new(innerStore, cache, bundleOptions, _logger);
192 Объявляет — IBlobRef<DirectoryNode> directoryRef = store.CreateBlobRef<DirectoryNode>(locator, options);
194 Объявляет — DirectoryReference outputDir = DirectoryReference.Combine(_sandboxDir, path);
195 Если !outputDir.IsUnderDirectory(_sandboxDir)
197   Выбрасывает исключение — throw new InvalidOperationException("Cannot write files outside sandbox");
200 Операция — await directoryRef.ExtractAsync(outputDir.ToDirectoryInfo(), new ExtractOptions(), _logger, cancellationToken)
201 Операция — await VerifyFilesAsync(outputDir, directoryRef, cancellationToken)
203 Область использования — using (IAgentMessageBuilder message = await channel.CreateMessageAsync(AgentMessageType.WriteFilesResponse, cancellationToken))
205   Вызывает message.Send()
```

<a id="sym-12679"></a>

## VerifyFilesAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 209 · method

```
VerifyFilesAsync(DirectoryReference outputDir, IBlobRef<DirectoryNode> directoryRef, CancellationToken cancellationToken = default)
```

AST · строки 209–245

```
211 Объявляет — bool result = true;
213 Объявляет — DirectoryNode directoryNode = await directoryRef.ReadBlobAsync(cancellationToken);
214 Перебор — foreach (FileEntry fileEntry in directoryNode.Files)
216   Объявляет — FileReference file = FileReference.Combine(outputDir, fileEntry.Name);
217   Если !FileReference.Exists(file)
219     Вызывает _logger.LogError("Extracted file {File} does not exist", file)
220     Записывает в result значение false
223   Иначе
224     Объявляет — await using FileStream stream = FileReference.Open(file, FileMode.Open, FileAccess.Read);
225     Объявляет — IoHash hash = await IoHash.ComputeAsync(stream, cancellationToken);
227     Если hash == fileEntry.Hash
229       Вызывает _logger.LogInformation("Hash of {File} is correct ({Hash})", file, hash)
231     Если hash != fileEntry.Hash
233       Вызывает _logger.LogError("Hash mismatch for {File}; expected {ExpectedHash}, got {ActualHash}", file, fileEntry.Hash, hash)
234       Записывает в result значение false
239 Перебор — foreach (DirectoryEntry directoryEntry in directoryNode.Directories)
241   Обновляет result операцией &= с await VerifyFilesAsync(DirectoryReference.Combine(outputDir, directoryEntry.Name), directoryEntry.Handle, cancellationToken)
244 Возвращает result
```

<a id="sym-12680"></a>

## DeleteFiles

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 247 · method

```
DeleteFiles(IReadOnlyList<string> deleteFiles)
```

AST · строки 247–256

```
249 Объявляет — FileFilter filter = new(deleteFiles);
251 Объявляет — List<FileReference> files = filter.ApplyToDirectory(_sandboxDir, false);
252 Перебор — foreach (FileReference file in files)
254   Вызывает FileUtils.ForceDeleteFile(file)
```

<a id="sym-12681"></a>

## ExecuteProcessAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 258 · method

```
ExecuteProcessAsync( ComputeSocket socket, AgentMessageChannel channel, string executable, IReadOnlyList<string> arguments, string? workingDir, string? containerImageUrl, IReadOnlyDictionary<string, string?>? envVars, ExecuteProcessFlags flags, CancellationToken cancellationToken)
```

AST · строки 258–293

```
269 Защищённый блок — try
271   Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
273     Операция — await ExecuteProcessWindowsAsync(socket, channel, executable, arguments, workingDir, envVars, flags, cancellationToken)
275   Иначе
275     Если containerImageUrl != null
277       Операция — await ExecuteProcessInContainerAsync(channel, executable, arguments, workingDir, containerImageUrl, envVars, flags, cancellationToken)
280     Иначе
281       Операция — await ExecuteProcessInternalAsync(channel, executable, arguments, workingDir, envVars, flags, cancellationToken)
284   Обработчик исключения — catch (OperationCanceledException) when (cancellationToken.IsCancellationRequested)
286     Вызывает _logger.LogInformation("Compute process execution cancelled")
287     Операция — await channel.SendExceptionAsync(new ComputeExecutionCancelledException(), cancellationToken)
289   Обработчик исключения — catch (Exception ex)
291     Операция — await channel.SendExceptionAsync(ex, cancellationToken)
```

<a id="sym-12682"></a>

## ExecuteProcessWindowsAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 295 · method

```
ExecuteProcessWindowsAsync(ComputeSocket socket, AgentMessageChannel channel, string executable, IReadOnlyList<string> arguments, string? workingDir, IReadOnlyDictionary<string, string?>? envVars, ExecuteProcessFlags flags, CancellationToken cancellationToken)
```

AST · строки 295–317

```
297 Объявляет — Dictionary<string, string?> newEnvVars = new(_envVars);
298 Если envVars != null
300   Перебор — foreach ((string name, string? value) in envVars)
302     Вызывает newEnvVars.Add(name, value)
306 Область использования — await using (WorkerComputeSocketBridge server = await WorkerComputeSocketBridge.CreateAsync(socket, _logger))
308   Записывает в newEnvVars[WorkerComputeSocket.IpcEnvVar] значение server.BufferName
310   Вызывает _logger.LogInformation("Launching {Executable} {Arguments}", CommandLineArguments.Quote(executable), CommandLineArguments.Join(arguments))
312   Операция — await ExecuteProcessInternalAsync(channel, executable, arguments, workingDir, newEnvVars, flags, cancellationToken)
313   Вызывает _logger.LogInformation("Finished executing process")
316 Вызывает _logger.LogInformation("Child process has shut down")
```

<a id="sym-12683"></a>

## ProcessIpcMessagesAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 319 · method

```
ProcessIpcMessagesAsync(ComputeSocket socket, ComputeBufferReader ipcReader, CancellationToken[] cancellationTokens, ILogger logger)
```

AST · строки 319–385

```
321 Объявляет — using CancellationTokenSource cancellationTokenSource = CancellationTokenSource.CreateLinkedTokenSource(cancellationTokens);
322 Объявляет — CancellationToken cancellationToken = cancellationTokenSource.Token;
324 Объявляет — List<SharedMemoryBuffer> buffers = [];
325 Защищённый блок — try
327   Объявляет — List<(int, ComputeBufferWriter)> writers = [];
328   Цикл с условием — while (await ipcReader.WaitToReadAsync(1, cancellationToken))
330     Объявляет — ReadOnlyMemory<byte> memory = ipcReader.GetReadBuffer();
331     Объявляет — MemoryReader reader = new(memory);
333     Объявляет — IpcMessage message = (IpcMessage)reader.ReadUnsignedVarInt();
334     Защищённый блок — try
336       Выбор ветви — switch (message)
337         Операция — { case IpcMessage.AttachSendBuffer: { int channelId = (int)reader.ReadUnsignedVarInt(); string name = reader.ReadString(); logger.LogDebug("Attaching send buffer for channel {ChannelId} to {Name}", channelId, name); SharedMemoryBuffer buffer = SharedMemoryBuffer.OpenExisting(name); buffers.Add(buffer); socket.AttachSendBuffer(channelId, buffer); } break; case IpcMessage.AttachRecvBuffer: { int channelId = (int)reader.ReadUnsignedVarInt(); string name = reader.ReadString(); logger.LogDebug("Attaching recv buffer for channel {ChannelId} to {Name}", channelId, name); SharedMemoryBuffer buffer = SharedMemoryBuffer.OpenExisting(name); buffers.Add(buffer); socket.AttachRecvBuffer(channelId, buffer); } break; default: throw new InvalidOperationException($"Invalid IPC message: {message}"); }
366       Обработчик исключения — catch (Exception ex)
368         Вызывает logger.LogError(ex, "Exception while processing messages from child process: {Message}", ex.Message)
371     Вызывает ipcReader.AdvanceReadPosition(memory.Length - reader.RemainingMemory.Length)
374   Обработчик исключения — catch (OperationCanceledException)
376     Вызывает logger.LogDebug("Ipc message loop cancelled")
378 finally
380   Перебор — foreach (SharedMemoryBuffer buffer in buffers)
382     Вызывает buffer.Dispose()
```

<a id="sym-12684"></a>

## ProcessOutputWriter

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 394 · method

```
ProcessOutputWriter(string prefix, ILogger logger)
```

Границы Ctags · строки 394–398

```
396 Записывает в _prefix значение prefix
397 Записывает в _logger значение logger
```

<a id="sym-12685"></a>

## WriteBytes

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 400 · method

```
WriteBytes(ReadOnlySpan<byte> span)
```

AST · строки 400–430

```
402 Цикл — for (; ; )
404   Объявляет — int newlineIdx = span.IndexOf((byte)'\n');
405   Если newlineIdx == -1
407     Вызывает _lineBuffer.WriteFixedLengthBytes(span)
408     Выходит из ближайшего цикла или switch — break;
411   Объявляет — ReadOnlySpan<byte> line = span.Slice(0, newlineIdx);
412   Если line.Length > 0 && line[^1] == (byte)'\r'
414     Записывает в line значение line.Slice(0, line.Length - 1)
417   Если _lineBuffer.Length > 0
419     Вызывает _lineBuffer.WriteFixedLengthBytes(line)
420     Вызывает _logger.LogInformation("{Prefix}: {Line}", _prefix, Encoding.UTF8.GetString(_lineBuffer.AsMemory().Span))
421     Вызывает _lineBuffer.Clear()
424   Иначе
425     Вызывает _logger.LogInformation("{Prefix}: {Line}", _prefix, Encoding.UTF8.GetString(line))
428   Записывает в span значение span.Slice(newlineIdx + 1)
```

<a id="sym-12686"></a>

## ExecuteProcessAssemblyAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 433 · method

```
ExecuteProcessAssemblyAsync(AgentMessageChannel channel, IReadOnlyList<string> arguments, string? workingDir, IReadOnlyDictionary<string, string?>? envVars, CancellationToken cancellationToken)
```

AST · строки 433–471

```
435 Объявляет — List<(string, string?)> prevEnvVars = [];
436 Если envVars != null
438   Перебор — foreach ((string key, string? value) in envVars)
440     Вызывает prevEnvVars.Add((key, Environment.GetEnvironmentVariable(key)))
441     Вызывает Environment.SetEnvironmentVariable(key, value)
445 Объявляет — string prevWorkingDir = Directory.GetCurrentDirectory();
446 Вызывает Directory.SetCurrentDirectory(GetWorkingDirAbsPath(workingDir))
448 Защищённый блок — try
450   Объявляет — string assemblyPath = FileReference.Combine(_sandboxDir, arguments[0]).FullName;
451   Объявляет — string[] mainArgs = [.. arguments.Skip(1)];
453   Вызывает _logger.LogWarning("Note: Loading and running {Assembly} in process", assemblyPath)
455   Объявляет — TaskCompletionSource<int> resultTcs = new(TaskCreationOptions.RunContinuationsAsynchronously);
457   Объявляет — Thread thread = new(() => resultTcs.SetResult(AppDomain.CurrentDomain.ExecuteAssembly(assemblyPath, mainArgs)));
458   Вызывает thread.Start()
460   Объявляет — int result = await resultTcs.Task;
461   Операция — await channel.SendExecuteResultAsync(result, cancellationToken)
463 finally
465   Вызывает Directory.SetCurrentDirectory(prevWorkingDir)
466   Перебор — foreach ((string key, string? value) in prevEnvVars)
468     Вызывает Environment.SetEnvironmentVariable(key, value)
```

<a id="sym-12687"></a>

## ExecuteProcessInContainerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 473 · method

```
ExecuteProcessInContainerAsync(AgentMessageChannel channel, string executable, IReadOnlyList<string> arguments, string? workingDir, string containerImageUrl, IReadOnlyDictionary<string, string?>? envVars, ExecuteProcessFlags flags, CancellationToken cancellationToken)
```

AST · строки 473–526

```
475 Если !RuntimeInformation.IsOSPlatform(OSPlatform.Linux)
477   Выбрасывает исключение — throw new Exception("Only Linux is supported for executing a process inside a container");
480 Если _containerEngineExecutable == null
482   Выбрасывает исключение — throw new Exception("Container execution requested but agent has no container engine configured");
485 Объявляет — string resolvedExecutable = FileReference.Combine(_sandboxDir, executable).FullName;
486 Объявляет — uint linuxUid = getuid();
487 Объявляет — uint linuxGid = getgid();
491 Объявляет — Dictionary<string, string> resolvedEnvVars = ResolveEnvVars(envVars);
492 Объявляет — string envFilePath = Path.GetTempFileName();
493 Объявляет — StringBuilder sb = new();
494 Перебор — foreach ((string key, string value) in resolvedEnvVars)
496   Вызывает sb.AppendLine($"{key}={value}")
498 Операция — await File.WriteAllTextAsync(envFilePath, sb.ToString(), cancellationToken)
500 Объявляет — List<string> resolvedArguments = [ "run", "--tty", // Allocate a pseudo-TTY "--rm", // Ensure container is removed after run $"--user={linuxUid}:{linuxGid}", // Run container as current user (important for mounted dirs) $"--volume={_sandboxDir}:{_sandboxDir}:rw", "--env-file=" + envFilePath, ];
510 Если flags.HasFlag(ExecuteProcessFlags.ReplaceContainerEntrypoint)
512   Вызывает resolvedArguments.Add("--entrypoint=" + resolvedExecutable)
513   Вызывает resolvedArguments.Add(containerImageUrl)
516 Иначе
517   Вызывает resolvedArguments.Add(containerImageUrl)
518   Вызывает resolvedArguments.Add(resolvedExecutable)
521 Вызывает resolvedArguments.AddRange(arguments)
522 Вызывает _logger.LogInformation("Executing {File} {Arguments} in container", _containerEngineExecutable, arguments)
525 Операция — await ExecuteProcessInternalAsync(channel, _containerEngineExecutable, resolvedArguments, workingDir, new Dictionary<string, string?>(), flags, cancellationToken)
```

<a id="sym-12688"></a>

## ExecuteProcessInternalAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 528 · method

```
ExecuteProcessInternalAsync(AgentMessageChannel channel, string executable, IReadOnlyList<string> arguments, string? workingDir, IReadOnlyDictionary<string, string?>? envVars, ExecuteProcessFlags flags, CancellationToken cancellationToken)
```

AST · строки 528–581

```
530 Объявляет — string resolvedExecutable = GetExecutableAbsPath(executable);
531 Объявляет — string resolvedWorkingDir = GetWorkingDirAbsPath(workingDir);
533 Если _executeInProcess && Path.GetFileNameWithoutExtension(resolvedExecutable).Equals("dotnet", StringComparison.OrdinalIgnoreCase)
535   Операция — await ExecuteProcessAssemblyAsync(channel, arguments, workingDir, envVars, cancellationToken)
538 Иначе
539   Объявляет — string resolvedCommandLine = CommandLineArguments.Join(arguments);
541   Если flags.HasFlag(ExecuteProcessFlags.UseWine) && _wineExecutablePath != null
544     Записывает в resolvedCommandLine значение CommandLineArguments.Join([resolvedExecutable, .. arguments])
545     Записывает в resolvedExecutable значение _wineExecutablePath
548   Объявляет — Dictionary<string, string> resolvedEnvVars = ResolveEnvVars(envVars);
549   Если !File.Exists(resolvedExecutable)
551     Вызывает _logger.LogWarning("Executable {Path} does not exist", resolvedExecutable)
554   Если !Directory.Exists(resolvedWorkingDir)
556     Вызывает _logger.LogWarning("Working dir {Path} does not exist", resolvedWorkingDir)
559   Объявляет — using ManagedProcessGroup group = new();
560   Объявляет — using ManagedProcess process = new(group, resolvedExecutable, resolvedCommandLine, resolvedWorkingDir, resolvedEnvVars, null, ProcessPriorityClass.Normal);
561   Объявляет — byte[] buffer = new byte[1024];
563   Объявляет — ProcessOutputWriter outputWriter = new($"{Path.GetFileNameWithoutExtension(resolvedExecutable)}> ", _logger);
564   Цикл — for (; ; )
567     Объявляет — int length = await process.ReadAsync(buffer, 0, buffer.Length, cancellationToken).AsTask().WaitAsync(cancellationToken);
568     Если length == 0
570       Операция — await process.WaitForExitAsync(cancellationToken)
571       Операция — await channel.SendExecuteResultAsync(process.ExitCode, cancellationToken)
572       Завершает вызов без значения
575     Объявляет — ReadOnlyMemory<byte> output = buffer.AsMemory(0, length);
576     Операция — await channel.SendExecuteOutputAsync(output, cancellationToken)
578     Вызывает outputWriter.WriteBytes(output.Span)
```

<a id="sym-12689"></a>

## GetExecutableAbsPath

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 583 · method

```
GetExecutableAbsPath(string relPath)
```

AST · строки 583–586

```
585 Возвращает FileReference.Combine(_sandboxDir, relPath).FullName
```

<a id="sym-12690"></a>

## GetWorkingDirAbsPath

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 588 · method

```
GetWorkingDirAbsPath(string? relPath)
```

AST · строки 588–591

```
590 Возвращает DirectoryReference.Combine(_sandboxDir, relPath ?? String.Empty).FullName
```

<a id="sym-12691"></a>

## getuid

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 633 · method

```
getuid()
```

Явное объявление · строки 633–633

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-12692"></a>

## getgid

Source/Programs/Shared/EpicGames.Horde/Compute/AgentMessageHandler.cs, строка 640 · method

```
getgid()
```

Явное объявление · строки 640–640

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-12693"></a>

## AgentStorageBackend

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 28 · method

```
AgentStorageBackend(AgentMessageChannel channel)
```

Границы Ctags · строки 28–32

```
30 Записывает в _channel значение channel
31 Записывает в _semaphore значение new SemaphoreSlim(1)
```

<a id="sym-12694"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 35 · method

```
Dispose()
```

AST · строки 35–38

```
37 Вызывает _semaphore.Dispose()
```

<a id="sym-12695"></a>

## OpenBlobAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 43 · method

```
OpenBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 43–47

```
45 Объявляет — ReadOnlyMemory<byte> data = await ReadBlobInternalAsync(locator, offset, length, cancellationToken);
46 Возвращает new ReadOnlyMemoryStream(data)
```

<a id="sym-12696"></a>

## ReadBlobAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 50 · method

```
ReadBlobAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 50–54

```
52 Объявляет — ReadOnlyMemory<byte> data = await ReadBlobInternalAsync(locator, offset, length, cancellationToken);
53 Возвращает ReadOnlyMemoryOwner.Create(data)
```

<a id="sym-12697"></a>

## ReadBlobInternalAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 56 · method

```
ReadBlobInternalAsync(BlobLocator locator, int offset, int? length, CancellationToken cancellationToken = default)
```

AST · строки 56–68

```
58 Операция — await _semaphore.WaitAsync(cancellationToken)
59 Защищённый блок — try
62   Возвращает await _channel.ReadBlobAsync(locator.ToString(), offset, length ?? 128 * 1024 * 1024, cancellationToken)
64 finally
66   Вызывает _semaphore.Release()
```

<a id="sym-12698"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 71 · method

```
WriteBlobAsync(BlobLocator locator, Stream stream, IReadOnlyCollection<BlobLocator>? imports, CancellationToken cancellationToken = default)
```

AST · строки 71–72

```
72 Результат выражения — throw new NotSupportedException()
```

<a id="sym-12699"></a>

## WriteBlobAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 75 · method

```
WriteBlobAsync(Stream stream, IReadOnlyCollection<BlobLocator>? imports, string? basePath = null, CancellationToken cancellationToken = default)
```

AST · строки 75–76

```
76 Результат выражения — throw new NotSupportedException()
```

<a id="sym-12700"></a>

## TryGetBlobReadRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 79 · method

```
TryGetBlobReadRedirectAsync(BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 79–80

```
80 Результат выражения — default
```

<a id="sym-12701"></a>

## TryGetBlobWriteRedirectAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 83 · method

```
TryGetBlobWriteRedirectAsync(BlobLocator locator, IReadOnlyCollection<BlobLocator>? imports = null, CancellationToken cancellationToken = default)
```

AST · строки 83–84

```
84 Результат выражения — default
```

<a id="sym-12702"></a>

## AddAliasAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 95 · method

```
AddAliasAsync(string name, BlobLocator locator, int rank, ReadOnlyMemory<byte> data, CancellationToken cancellationToken = default)
```

AST · строки 95–95

```
95 Результат выражения — throw new NotSupportedException()
```

<a id="sym-12703"></a>

## RemoveAliasAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 98 · method

```
RemoveAliasAsync(string name, BlobLocator locator, CancellationToken cancellationToken = default)
```

AST · строки 98–98

```
98 Результат выражения — throw new NotSupportedException()
```

<a id="sym-12704"></a>

## FindAliasesAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 101 · method

```
FindAliasesAsync(string name, int? maxResults, CancellationToken cancellationToken = default)
```

AST · строки 101–101

```
101 Результат выражения — throw new NotSupportedException()
```

<a id="sym-12705"></a>

## DeleteRefAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 108 · method

```
DeleteRefAsync(RefName name, CancellationToken cancellationToken = default)
```

AST · строки 108–108

```
108 Результат выражения — throw new NotSupportedException()
```

<a id="sym-12706"></a>

## TryReadRefAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 111 · method

```
TryReadRefAsync(RefName name, RefCacheTime cacheTime = default, CancellationToken cancellationToken = default)
```

AST · строки 111–111

```
111 Результат выражения — throw new NotSupportedException()
```

<a id="sym-12707"></a>

## WriteRefAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 114 · method

```
WriteRefAsync(RefName name, HashedBlobRefValue value, RefOptions? options = null, CancellationToken cancellationToken = default)
```

AST · строки 114–114

```
114 Результат выражения — throw new NotSupportedException()
```

<a id="sym-12708"></a>

## UpdateMetadataAsync

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 119 · method

```
UpdateMetadataAsync(UpdateMetadataRequest request, CancellationToken cancellationToken = default)
```

AST · строки 119–137

```
121 Перебор — foreach (AddAliasRequest addAlias in request.AddAliases)
123   Операция — await AddAliasAsync(addAlias.Name, addAlias.Target, addAlias.Rank, addAlias.Data, cancellationToken)
125 Перебор — foreach (RemoveAliasRequest removeAlias in request.RemoveAliases)
127   Операция — await RemoveAliasAsync(removeAlias.Name, removeAlias.Target, cancellationToken)
129 Перебор — foreach (AddRefRequest addRef in request.AddRefs)
131   Операция — await WriteRefAsync(addRef.RefName, new HashedBlobRefValue(addRef.Hash, addRef.Target), addRef.Options, cancellationToken)
133 Перебор — foreach (RemoveRefRequest removeRef in request.RemoveRefs)
135   Операция — await DeleteRefAsync(removeRef.RefName, cancellationToken)
```

<a id="sym-12709"></a>

## GetStats

Source/Programs/Shared/EpicGames.Horde/Compute/AgentStorageClient.cs, строка 140 · method

```
GetStats(StorageStats stats)
```

AST · строки 140–142

```
141 Пустое тело функции.
```

<a id="sym-12710"></a>

## PooledBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 21 · method

```
PooledBuffer(int capacity)
```

Границы Ctags · строки 21–24

```
23 Пустое тело функции.
```

<a id="sym-12711"></a>

## PooledBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 32 · method

```
PooledBuffer(int numChunks, int chunkLength, int numReaders = 1)
```

Границы Ctags · строки 32–35

```
34 Пустое тело функции.
```

<a id="sym-12712"></a>

## PooledBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 37 · method

```
PooledBuffer(ComputeBufferDetail resources)
```

Границы Ctags · строки 37–40

```
39 Пустое тело функции.
```

<a id="sym-12713"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 43 · method

```
AddRef()
```

AST · строки 43–47

```
45 Вызывает _detail.AddRef()
46 Возвращает new PooledBuffer(_detail)
```

<a id="sym-12714"></a>

## PooledBufferDetail

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 61 · method

```
PooledBufferDetail(HeaderPtr headerPtr, GCHandle headerHandle, Memory<byte>[] chunks, IMemoryOwner<byte>[] chunkOwners)
```

Границы Ctags · строки 61–66

```
64 Записывает в _headerHandle значение headerHandle
65 Записывает в _chunkOwners значение chunkOwners
```

<a id="sym-12715"></a>

## Create

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 68 · method

```
Create(int numChunks, int chunkLength, int numReaders)
```

AST · строки 68–84

```
70 Объявляет — byte[] header = new byte[HeaderSize];
71 Объявляет — GCHandle headerHandle = GCHandle.Alloc(header, GCHandleType.Pinned);
72 Объявляет — HeaderPtr headerPtr = new((ulong*)headerHandle.AddrOfPinnedObject().ToPointer(), numReaders, numChunks, chunkLength);
74 Объявляет — Memory<byte>[] chunks = new Memory<byte>[numChunks];
75 Объявляет — IMemoryOwner<byte>[] chunkOwners = new IMemoryOwner<byte>[numChunks];
77 Цикл — for (int idx = 0; idx < numChunks; idx++)
79   Записывает в chunkOwners[idx] значение MemoryPool<byte>.Shared.Rent(chunkLength)
80   Записывает в chunks[idx] значение chunkOwners[idx].Memory.Slice(0, chunkLength)
83 Возвращает new PooledBufferDetail(headerPtr, headerHandle, chunks, chunkOwners)
```

<a id="sym-12716"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 87 · method

```
Dispose(bool disposing)
```

AST · строки 87–102

```
89 Вызывает base.Dispose(disposing)
91 Если disposing
93   Цикл — for (int idx = 0; idx < _chunkOwners.Length; idx++)
95     Вызывает _chunkOwners[idx].Dispose()
97   Записывает в _chunkOwners значение []
99   Вызывает _headerHandle.Free()
100   Записывает в _headerHandle значение default
```

<a id="sym-12717"></a>

## SetReadEvent

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 105 · method

```
SetReadEvent(int readerIdx)
```

AST · строки 105–105

```
105 Результат выражения — _readerEvent.Set()
```

<a id="sym-12718"></a>

## WaitToReadAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 108 · method

```
WaitToReadAsync(int readerIdx, CancellationToken cancellationToken)
```

AST · строки 108–108

```
108 Результат выражения — _readerEvent.Task.WaitAsync(cancellationToken)
```

<a id="sym-12719"></a>

## SetWriteEvent

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/PooledBuffer.cs, строка 111 · method

```
SetWriteEvent()
```

AST · строки 111–111

```
111 Результат выражения — _writerEvent.Set()
```

<a id="sym-12720"></a>

## SharedMemoryBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 24 · method

```
SharedMemoryBuffer(ComputeBufferDetail resources)
```

Границы Ctags · строки 24–27

```
26 Пустое тело функции.
```

<a id="sym-12721"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 30 · method

```
AddRef()
```

AST · строки 30–34

```
32 Вызывает _detail.AddRef()
33 Возвращает new SharedMemoryBuffer(_detail)
```

<a id="sym-12722"></a>

## CreateNew

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 41 · method

```
CreateNew(string? name, long capacity)
```

AST · строки 41–45

```
43 Объявляет — int numChunks = (int)Math.Max(4, capacity / Int32.MaxValue);
44 Возвращает CreateNew(name, numChunks, (int)(capacity / numChunks))
```

<a id="sym-12723"></a>

## CreateNew

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 53 · method

```
CreateNew(string? name, int numChunks, int chunkLength)
```

AST · строки 53–53

```
53 Результат выражения — new(SharedMemoryBufferDetail.CreateNew(name, numChunks, chunkLength))
```

<a id="sym-12724"></a>

## OpenExisting

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 59 · method

```
OpenExisting(string name)
```

AST · строки 59–59

```
59 Результат выражения — new(SharedMemoryBufferDetail.OpenExisting(name))
```

<a id="sym-12725"></a>

## SharedMemoryBufferDetail

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 76 · method

```
SharedMemoryBufferDetail(string name, HeaderPtr headerPtr, Memory<byte>[] chunks, MemoryMappedFile memoryMappedFile, MemoryMappedViewAccessor memoryMappedViewAccessor, MemoryMappedView memoryMappedView, Native.EventHandle readerEvent, Native.EventHandle writerEvent)
```

Границы Ctags · строки 76–87

```
79 Записывает в Name значение name
81 Записывает в _memoryMappedFile значение memoryMappedFile
82 Записывает в _memoryMappedViewAccessor значение memoryMappedViewAccessor
83 Записывает в _memoryMappedView значение memoryMappedView
85 Записывает в _readerEvent значение readerEvent
86 Записывает в _writerEvent значение writerEvent
```

<a id="sym-12726"></a>

## CreateNew

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 95 · method

```
CreateNew(string? name, int numChunks, int chunkLength)
```

AST · строки 95–112

```
97 Объявляет — long capacity = HeaderSize + (numChunks * sizeof(ulong)) + (numChunks * chunkLength);
99 Обновляет name операцией ??= с $"Local\\COMPUTE_{Guid.NewGuid()}"
101 Объявляет — MemoryMappedFile memoryMappedFile = MemoryMappedFile.CreateNew($"{name}_M", capacity, MemoryMappedFileAccess.ReadWrite, MemoryMappedFileOptions.None, HandleInheritability.Inheritable);
102 Объявляет — MemoryMappedViewAccessor memoryMappedViewAccessor = memoryMappedFile.CreateViewAccessor();
103 Объявляет — MemoryMappedView memoryMappedView = new(memoryMappedViewAccessor);
105 Объявляет — Native.EventHandle writerEvent = Native.EventHandle.CreateNew($"{name}_W", EventResetMode.AutoReset, true, HandleInheritability.Inheritable);
106 Объявляет — Native.EventHandle readerEvent = Native.EventHandle.CreateNew($"{name}_R0", EventResetMode.AutoReset, true, HandleInheritability.Inheritable);
108 Объявляет — HeaderPtr headerPtr = new((ulong*)memoryMappedView.GetPointer(), 1, numChunks, chunkLength);
109 Объявляет — Memory<byte>[] chunks = CreateChunks(headerPtr.NumChunks, headerPtr.ChunkLength, memoryMappedView);
111 Возвращает new SharedMemoryBufferDetail(name, headerPtr, chunks, memoryMappedFile, memoryMappedViewAccessor, memoryMappedView, readerEvent, writerEvent)
```

<a id="sym-12727"></a>

## OpenExisting

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 118 · method

```
OpenExisting(string name)
```

AST · строки 118–136

```
120 Если !RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
122   Выбрасывает исключение — throw new NotSupportedException();
125 Объявляет — MemoryMappedFile memoryMappedFile = MemoryMappedFile.OpenExisting($"{name}_M");
126 Объявляет — MemoryMappedViewAccessor memoryMappedViewAccessor = memoryMappedFile.CreateViewAccessor();
127 Объявляет — MemoryMappedView memoryMappedView = new(memoryMappedViewAccessor);
129 Объявляет — Native.EventHandle readerEvent = Native.EventHandle.OpenExisting($"{name}_R0");
130 Объявляет — Native.EventHandle writerEvent = Native.EventHandle.OpenExisting($"{name}_W");
132 Объявляет — HeaderPtr headerPtr = new((ulong*)memoryMappedView.GetPointer());
133 Объявляет — Memory<byte>[] chunks = CreateChunks(headerPtr.NumChunks, headerPtr.ChunkLength, memoryMappedView);
135 Возвращает new SharedMemoryBufferDetail(name, headerPtr, chunks, memoryMappedFile, memoryMappedViewAccessor, memoryMappedView, readerEvent, writerEvent)
```

<a id="sym-12728"></a>

## CreateChunks

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 138 · method

```
CreateChunks(int numChunks, int chunkLength, MemoryMappedView memoryMappedView)
```

AST · строки 138–147

```
140 Объявляет — Memory<byte>[] chunks = new Memory<byte>[numChunks];
141 Цикл — for (int chunkIdx = 0; chunkIdx < numChunks; chunkIdx++)
143   Объявляет — int chunkOffset = HeaderSize + (chunkLength * chunkIdx);
144   Записывает в chunks[chunkIdx] значение memoryMappedView.GetMemory(chunkOffset, chunkLength)
146 Возвращает chunks
```

<a id="sym-12729"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 150 · method

```
Dispose(bool disposing)
```

AST · строки 150–163

```
152 Вызывает base.Dispose(disposing)
154 Если disposing
156   Вызывает _readerEvent.Dispose()
157   Вызывает _writerEvent.Dispose()
159   Вызывает _memoryMappedView.Dispose()
160   Вызывает _memoryMappedViewAccessor.Dispose()
161   Вызывает _memoryMappedFile.Dispose()
```

<a id="sym-12730"></a>

## SetReadEvent

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 166 · method

```
SetReadEvent(int readerIdx)
```

AST · строки 166–166

```
166 Результат выражения — _readerEvent.Set()
```

<a id="sym-12731"></a>

## WaitToReadAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 169 · method

```
WaitToReadAsync(int readerIdx, CancellationToken cancellationToken)
```

AST · строки 169–169

```
169 Результат выражения — _readerEvent.WaitOneAsync(cancellationToken)
```

<a id="sym-12732"></a>

## SetWriteEvent

Source/Programs/Shared/EpicGames.Horde/Compute/Buffers/SharedMemoryBuffer.cs, строка 172 · method

```
SetWriteEvent()
```

AST · строки 172–172

```
172 Результат выражения — _writerEvent.Set()
```

<a id="sym-12733"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/AgentComputeClient.cs, строка 55 · method

```
DisposeAsync()
```

AST · строки 55–59

```
57 Операция — await _source.MoveNextAsync()
58 Операция — await _source.DisposeAsync()
```

<a id="sym-12734"></a>

## AgentComputeClient

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/AgentComputeClient.cs, строка 75 · method

```
AgentComputeClient(string hordeAgentAssembly, int port, ILogger logger)
```

Границы Ctags · строки 75–80

```
77 Записывает в _hordeAgentAssembly значение hordeAgentAssembly
78 Записывает в _port значение port
79 Записывает в _logger значение logger
```

<a id="sym-12735"></a>

## DeclareResourceNeedsAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/AgentComputeClient.cs, строка 106 · method

```
DeclareResourceNeedsAsync(ClusterId clusterId, string pool, Dictionary<string, int> resourceNeeds, CancellationToken cancellationToken = default)
```

AST · строки 106–109

```
108 Возвращает Task.CompletedTask
```

<a id="sym-12736"></a>

## AllocateUbaCacheServerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/AgentComputeClient.cs, строка 112 · method

```
AllocateUbaCacheServerAsync(ClusterId clusterId, CancellationToken cancellationToken = default)
```

AST · строки 112–115

```
114 Выбрасывает исключение — throw new System.NotImplementedException();
```

<a id="sym-12737"></a>

## ConnectAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/AgentComputeClient.cs, строка 117 · method

```
ConnectAsync(ILogger logger, [EnumeratorCancellation] CancellationToken cancellationToken)
```

AST · строки 117–131

```
119 Объявляет — using Socket listener = new(SocketType.Stream, ProtocolType.IP);
120 Вызывает listener.Bind(new IPEndPoint(IPAddress.Loopback, _port))
121 Вызывает listener.Listen()
123 Объявляет — await using BackgroundTask agentTask = BackgroundTask.StartNew(ctx => RunAgentAsync(_hordeAgentAssembly, _port, logger, ctx));
124 Объявляет — using Socket tcpSocket = await listener.AcceptAsync(cancellationToken);
126 Объявляет — await using TcpTransport tcpTransport = new(tcpSocket);
127 Объявляет — await using RemoteComputeSocket socket = new(tcpTransport, ComputeProtocol.Latest, _logger);
128 Передаёт управление итератору — yield return socket;
130 Операция — await socket.CloseAsync(cancellationToken)
```

<a id="sym-12738"></a>

## RunAgentAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/AgentComputeClient.cs, строка 133 · method

```
RunAgentAsync(string hordeAgentAssembly, int port, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 133–162

```
135 Объявляет — using ManagedProcessGroup group = new();
136 Если RuntimeInformation.IsOSPlatform(OSPlatform.Windows)
138   Объявляет — List<string> arguments = [hordeAgentAssembly, "computeworker", $"-port={port}"];
140   Объявляет — using ManagedProcess process = new(group, "dotnet", CommandLineArguments.Join(arguments), null, null, ProcessPriorityClass.Normal);
142   Объявляет — string? line;
143   Цикл с условием — while ((line = await process.ReadLineAsync(cancellationToken)) != null)
145     Вызывает logger.LogInformation("Output: {Line}", line)
148   Операция — await process.WaitForExitAsync(cancellationToken)
151 Иначе
152   Объявляет — using Process process = new();
153   Записывает в process.StartInfo.FileName значение "dotnet"
154   Вызывает process.StartInfo.ArgumentList.Add(hordeAgentAssembly)
155   Вызывает process.StartInfo.ArgumentList.Add("computeworker")
156   Вызывает process.StartInfo.ArgumentList.Add($"-port={port}")
157   Записывает в process.StartInfo.UseShellExecute значение true
158   Вызывает process.Start()
160   Операция — await process.WaitForExitAsync(cancellationToken)
```

<a id="sym-12739"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/LocalComputeClient.cs, строка 38 · method

```
DisposeAsync()
```

AST · строки 38–38

```
38 Результат выражения — _socket.DisposeAsync()
```

<a id="sym-12740"></a>

## LocalComputeClient

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/LocalComputeClient.cs, строка 56 · method

```
LocalComputeClient(int port, DirectoryReference sandboxDir, bool executeInProcess, ILogger logger)
```

Границы Ctags · строки 56–68

```
58 Записывает в _executeInProcess значение executeInProcess
60 Записывает в _listener значение new Socket(SocketType.Stream, ProtocolType.IP)
61 Вызывает _listener.Bind(new IPEndPoint(IPAddress.Loopback, port))
62 Вызывает _listener.Listen()
64 Записывает в _listenerTask значение BackgroundTask.StartNew(ctx => RunListenerAsync(_listener, sandboxDir, _executeInProcess, logger, ctx))
66 Записывает в _socket значение new Socket(SocketType.Stream, ProtocolType.IP)
67 Вызывает _socket.Connect(IPAddress.Loopback, port)
```

<a id="sym-12741"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/LocalComputeClient.cs, строка 71 · method

```
DisposeAsync()
```

AST · строки 71–76

```
73 Вызывает _socket.Dispose()
74 Операция — await _listenerTask.DisposeAsync()
75 Вызывает _listener.Dispose()
```

<a id="sym-12742"></a>

## RunListenerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/LocalComputeClient.cs, строка 81 · method

```
RunListenerAsync(Socket listener, DirectoryReference sandboxDir, bool executeInProcess, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 81–89

```
83 Объявляет — using Socket tcpSocket = await listener.AcceptAsync(cancellationToken);
84 Объявляет — await using TcpTransport tcpTransport = new(tcpSocket);
85 Объявляет — await using RemoteComputeSocket socket = new(tcpTransport, ComputeProtocol.Latest, logger);
86 Объявляет — AgentMessageHandler worker = new(sandboxDir, null, executeInProcess, null, null, logger);
87 Операция — await worker.RunAsync(socket, cancellationToken)
88 Операция — await socket.CloseAsync(cancellationToken)
```

<a id="sym-12743"></a>

## DeclareResourceNeedsAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/LocalComputeClient.cs, строка 107 · method

```
DeclareResourceNeedsAsync(ClusterId clusterId, string pool, Dictionary<string, int> resourceNeeds, CancellationToken cancellationToken = default)
```

AST · строки 107–110

```
109 Возвращает Task.CompletedTask
```

<a id="sym-12744"></a>

## AllocateUbaCacheServerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/LocalComputeClient.cs, строка 113 · method

```
AllocateUbaCacheServerAsync(ClusterId clusterId, CancellationToken cancellationToken = default)
```

AST · строки 113–116

```
115 Выбрасывает исключение — throw new NotImplementedException();
```

<a id="sym-12745"></a>

## TunnelHandshakeRequest

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 25 · method

```
TunnelHandshakeRequest(string Host, int Port)
```

Границы Ctags · строки 25–54

```
27 Объявляет — const int Version = 1;
28 Объявляет — const string Name = "HANDSHAKE-REQ";
34 Вложенное определение — public string Serialize()
45 Вложенное определение — public static TunnelHandshakeRequest Deserialize(string? text)
```

<a id="sym-12746"></a>

## TunnelHandshakeResponse

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 61 · method

```
TunnelHandshakeResponse(bool IsSuccess, string Message)
```

Границы Ctags · строки 61–90

```
63 Объявляет — const int Version = 1;
64 Объявляет — const string Name = "HANDSHAKE-RES";
70 Вложенное определение — public string Serialize()
81 Вложенное определение — public static TunnelHandshakeResponse Deserialize(string? text)
```

<a id="sym-12747"></a>

## ServerComputeClientException

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 98 · method

```
ServerComputeClientException(string message)
```

Границы Ctags · строки 98–100

```
99 Пустое тело функции.
```

<a id="sym-12748"></a>

## ServerComputeClientException

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 103 · method

```
ServerComputeClientException(string? message, Exception? innerException)
```

Границы Ctags · строки 103–105

```
104 Пустое тело функции.
```

<a id="sym-12749"></a>

## LeaseInfo

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 118 · method

```
LeaseInfo( ClusterId Cluster, IReadOnlyList<string> Properties, IReadOnlyDictionary<string, int> AssignedResources, RemoteComputeSocket Socket, string Ip, UbaConfig? Uba, ConnectionMode ConnectionMode, IReadOnlyDictionary<string, ConnectionMetadataPort> Ports)
```

Явное объявление · строки 118–118

```
118 Первичный конструктор типа LeaseInfo. При создании экземпляра передаются параметры ( ClusterId Cluster, IReadOnlyList<string> Properties, IReadOnlyDictionary<string, int> AssignedResources, RemoteComputeSocket Socket, string Ip, UbaConfig? Uba, ConnectionMode ConnectionMode, IReadOnlyDictionary<string, ConnectionMetadataPort> Ports). Вид объявления — record_declaration.
```

<a id="sym-12750"></a>

## LeaseImpl

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 142 · method

```
LeaseImpl(IAsyncEnumerator<LeaseInfo> source)
```

Границы Ctags · строки 142–146

```
144 Записывает в _source значение source
145 Записывает в _pingTask значение BackgroundTask.StartNew(PingAsync)
```

<a id="sym-12751"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 149 · method

```
DisposeAsync()
```

AST · строки 149–159

```
151 Если _pingTask != null
153   Операция — await _pingTask.DisposeAsync()
154   Записывает в _pingTask значение null
157 Операция — await _source.MoveNextAsync()
158 Операция — await _source.DisposeAsync()
```

<a id="sym-12752"></a>

## CloseAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 162 · method

```
CloseAsync(CancellationToken cancellationToken)
```

AST · строки 162–171

```
164 Если _pingTask != null
166   Операция — await _pingTask.DisposeAsync()
167   Записывает в _pingTask значение null
170 Операция — await Socket.CloseAsync(cancellationToken)
```

<a id="sym-12753"></a>

## PingAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 173 · method

```
PingAsync(CancellationToken cancellationToken)
```

AST · строки 173–180

```
175 Цикл с условием — while (!cancellationToken.IsCancellationRequested)
177   Операция — await Socket.SendKeepAliveMessageAsync(cancellationToken)
178   Операция — await Task.Delay(TimeSpan.FromSeconds(5.0), cancellationToken)
```

<a id="sym-12754"></a>

## ServerComputeClient

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 193 · method

```
ServerComputeClient(HttpClient httpClient, ILogger logger)
```

Границы Ctags · строки 193–195

```
194 Пустое тело функции.
```

<a id="sym-12755"></a>

## ServerComputeClient

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 203 · method

```
ServerComputeClient(HttpClient httpClient, string? sessionId, ILogger logger)
```

Границы Ctags · строки 203–208

```
205 Записывает в _httpClient значение httpClient
206 Записывает в _sessionId значение sessionId ?? Guid.NewGuid().ToString()
207 Записывает в _logger значение logger
```

<a id="sym-12756"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 211 · method

```
Dispose()
```

AST · строки 211–214

```
213 Вызывает _cancellationSource.Dispose()
```

<a id="sym-12757"></a>

## DeclareResourceNeedsAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 264 · method

```
DeclareResourceNeedsAsync(ClusterId clusterId, string pool, Dictionary<string, int> resourceNeeds, CancellationToken cancellationToken = default)
```

AST · строки 264–269

```
266 Объявляет — ResourceNeedsMessage request = new() { SessionId = _sessionId, Pool = pool, ResourceNeeds = resourceNeeds };
267 Объявляет — using HttpResponseMessage response = await HordeHttpRequest.PostAsync(_httpClient, $"api/v2/compute/{clusterId}/resource-needs", request, _cancellationSource.Token);
268 Вызывает response.EnsureSuccessStatusCode()
```

<a id="sym-12758"></a>

## AllocateUbaCacheServerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 272 · method

```
AllocateUbaCacheServerAsync(ClusterId clusterId, CancellationToken cancellationToken = default)
```

AST · строки 272–298

```
274 Объявляет — AllocateUbaCacheServerRequest request = new();
275 Объявляет — using HttpResponseMessage httpResponse = await HordeHttpRequest.PostAsync(_httpClient, $"api/v2/compute/{clusterId}/uba-cache", request, _cancellationSource.Token);
276 Если httpResponse.StatusCode == HttpStatusCode.InternalServerError
278   Объявляет — string? content;
279   Защищённый блок — try
281     Записывает в content значение await httpResponse.Content.ReadAsStringAsync(cancellationToken)
283     Обработчик исключения — catch
285       Записывает в content значение "None"
287   Выбрасывает исключение — throw new ComputeClientException($"Error allocating UBA cache server: {content}");
290 Вызывает httpResponse.EnsureSuccessStatusCode()
291 Объявляет — UbaConfig? response = await httpResponse.Content.ReadFromJsonAsync<UbaConfig>(HordeHttpClient.JsonSerializerOptions, cancellationToken);
292 Если response == null
294   Выбрасывает исключение — throw new InvalidOperationException();
297 Возвращает response
```

<a id="sym-12759"></a>

## ConnectWithRetryAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 441 · method

```
ConnectWithRetryAsync(Socket socket, string host, int port, TimeSpan timeout, int maxRetries, CancellationToken cancellationToken)
```

AST · строки 441–472

```
443 Объявляет — TimeSpan retryDelay = TimeSpan.FromSeconds(1);
444 Цикл — for (int attempt = 1; attempt <= maxRetries; attempt++)
446   Защищённый блок — try
448     Объявляет — using CancellationTokenSource timeoutCts = new(timeout);
449     Объявляет — using CancellationTokenSource linkedCts = CancellationTokenSource.CreateLinkedTokenSource(timeoutCts.Token, cancellationToken);
450     Операция — await socket.ConnectAsync(host, port, linkedCts.Token)
451     Завершает вызов без значения
453     Обработчик исключения — catch (OperationCanceledException)
455       Если attempt == maxRetries
457         Выбрасывает исключение — throw new TimeoutException($"Failed to connect {host}:{port} after {maxRetries} attempts");
460     Обработчик исключения — catch (SocketException se)
462       Если attempt == maxRetries
464         Выбрасывает исключение — throw;
466       Вызывает _logger.LogInformation("Unable to connect to {Host}:{Port} within {Timeout} ms. Error code: {Error}. Waiting {RetryDelay} ms before retrying...", host, port, (int)timeout.TotalMilliseconds, se.SocketErrorCode, (int)retryDelay.TotalMilliseconds)
470   Операция — await Task.Delay(retryDelay, cancellationToken)
```

<a id="sym-12760"></a>

## CreateTransportAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 474 · method

```
CreateTransportAsync(Socket socket, AssignComputeResponse response, CancellationToken cancellationToken)
```

AST · строки 474–494

```
476 Выбор ветви — switch (response.Encryption)
477   Операция — { case Encryption.Ssl: case Encryption.SslEcdsaP256: TcpSslTransport sslTransport = new(socket, StringUtils.ParseHexString(response.Certificate), false); await sslTransport.AuthenticateAsync(cancellationToken); return sslTransport; case Encryption.Aes: #pragma warning disable CA2000 // Dispose objects before losing scope TcpTransport tcpTransport = new(socket); return new AesTransport(tcpTransport, StringUtils.ParseHexString(response.Key)); #pragma warning restore CA2000 // Restore CA2000 case Encryption.None: default: return new TcpTransport(socket); }
```

<a id="sym-12761"></a>

## ParseHostPort

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 496 · method

```
ParseHostPort(string address)
```

AST · строки 496–509

```
498 Защищённый блок — try
500   Объявляет — string[] parts = address.Split(":");
501   Объявляет — string host = parts[0];
502   Объявляет — int port = Int32.Parse(parts[1]);
503   Возвращает (host, port)
505   Обработчик исключения — catch (Exception e)
507     Выбрасывает исключение — throw new Exception($"Unable to parse host and port for address: {address}", e);
```

<a id="sym-12762"></a>

## TunnelHandshakeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 511 · method

```
TunnelHandshakeAsync(Socket socket, AssignComputeResponse response, CancellationToken cancellationToken)
```

AST · строки 511–535

```
513 Объявляет — await using NetworkStream ns = new(socket, false);
514 Объявляет — using StreamReader reader = new(ns);
515 Объявляет — await using StreamWriter writer = new(ns) { AutoFlush = true };
517 Объявляет — string request = new TunnelHandshakeRequest(response.Ip, response.Port).Serialize();
518 Операция — await writer.WriteLineAsync(request.ToCharArray(), cancellationToken)
520 Объявляет — string exceptionMetadata = $"Connection: {response.ConnectionAddress} Target: {response.Ip}:{response.Port}";
521 Операция — #pragma warning disable CA2016 // Forward the 'CancellationToken' parameter to methods
522 Объявляет — Task<string?> readTask = reader.ReadLineAsync();
523 Операция — #pragma warning restore CA2016 // Forward the 'CancellationToken' parameter to methods
524 Объявляет — Task timeoutTask = Task.Delay(15000, cancellationToken);
525 Если await Task.WhenAny(readTask, timeoutTask) == timeoutTask
527   Выбрасывает исключение — throw new TimeoutException($"Timed out reading tunnel handshake response. {exceptionMetadata}");
530 Объявляет — TunnelHandshakeResponse handshakeResponse = TunnelHandshakeResponse.Deserialize(await readTask);
531 Если !handshakeResponse.IsSuccess
533   Выбрасывает исключение — throw new Exception($"Tunnel handshake failed! Reason: {handshakeResponse.Message} {exceptionMetadata}");
```

<a id="sym-12763"></a>

## NoComputeAgentsFoundException

Source/Programs/Shared/EpicGames.Horde/Compute/Clients/ServerComputeClient.cs, строка 556 · method

```
NoComputeAgentsFoundException(ClusterId clusterId, Requirements? requirements)
```

Границы Ctags · строки 556–561

```
559 Записывает в ClusterId значение clusterId
560 Записывает в Requirements значение requirements
```

<a id="sym-12764"></a>

## ClusterId

Source/Programs/Shared/EpicGames.Horde/Compute/ClusterId.cs, строка 32 · method

```
ClusterId(string input)
```

Границы Ctags · строки 32–35

```
34 Записывает в _inner значение new StringId(input)
```

<a id="sym-12765"></a>

## GetHashCode

Source/Programs/Shared/EpicGames.Horde/Compute/ClusterId.cs, строка 41 · method

```
GetHashCode()
```

AST · строки 41–41

```
41 Результат выражения — _inner.GetHashCode()
```

<a id="sym-12766"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Compute/ClusterId.cs, строка 47 · method

```
ToString()
```

AST · строки 47–47

```
47 Результат выражения — _inner.ToString()
```

<a id="sym-12767"></a>

## operator ==

Source/Programs/Shared/EpicGames.Horde/Compute/ClusterId.cs, строка 50 · method

```
operator ==(ClusterId left, ClusterId right)
```

Комментарий исходника

```
<inheritdoc cref="StringId.op_Equality"/>
```

<a id="sym-12768"></a>

## operator !=

Source/Programs/Shared/EpicGames.Horde/Compute/ClusterId.cs, строка 53 · method

```
operator !=(ClusterId left, ClusterId right)
```

Комментарий исходника

```
<inheritdoc cref="StringId.op_Inequality"/>
```

<a id="sym-12769"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Compute/ClusterId.cs, строка 65 · method

```
Write(CbWriter writer, ClusterId value)
```

AST · строки 65–65

```
65 Результат выражения — writer.WriteStringValue(value.ToString())
```

<a id="sym-12770"></a>

## WriteNamed

Source/Programs/Shared/EpicGames.Horde/Compute/ClusterId.cs, строка 68 · method

```
WriteNamed(CbWriter writer, CbFieldName name, ClusterId value)
```

AST · строки 68–68

```
68 Результат выражения — writer.WriteString(name, value.ToString())
```

<a id="sym-12771"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/Compute/ClusterId.cs, строка 77 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 77–77

```
77 Результат выражения — new(reader.GetString() ?? String.Empty)
```

<a id="sym-12772"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/Compute/ClusterId.cs, строка 80 · method

```
Write(Utf8JsonWriter writer, ClusterId value, JsonSerializerOptions options)
```

AST · строки 80–80

```
80 Результат выражения — writer.WriteStringValue(value.ToString())
```

<a id="sym-12773"></a>

## ComputeBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 31 · method

```
ComputeBuffer(ComputeBufferDetail detail)
```

Границы Ctags · строки 31–34

```
33 Записывает в _detail значение detail
```

<a id="sym-12774"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 37 · method

```
Dispose()
```

AST · строки 37–41

```
39 Вызывает Dispose(true)
40 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-12775"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 46 · method

```
Dispose(bool disposing)
```

AST · строки 46–53

```
48 Если _detail != null
50   Вызывает _detail.Release()
51   Записывает в _detail значение null!
```

<a id="sym-12776"></a>

## CreateReader

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 58 · method

```
CreateReader()
```

AST · строки 58–63

```
60 Объявляет — int readerIdx = _detail.CreateReader();
61 Вызывает _detail.AddRef()
62 Возвращает new ComputeBufferReader(_detail, readerIdx)
```

<a id="sym-12777"></a>

## CreateWriter

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 68 · method

```
CreateWriter()
```

AST · строки 68–73

```
70 Вызывает _detail.CreateWriter()
71 Вызывает _detail.AddRef()
72 Возвращает new ComputeBufferWriter(_detail)
```

<a id="sym-12778"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 78 · method

```
AddRef()
```

Явное объявление · строки 78–78

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12779"></a>

## ComputeBufferReader

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 91 · method

```
ComputeBufferReader(ComputeBufferDetail buffer, int readerIdx)
```

Границы Ctags · строки 91–95

```
93 Записывает в _buffer значение buffer
94 Записывает в _readerIdx значение readerIdx
```

<a id="sym-12780"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 100 · method

```
AddRef()
```

AST · строки 100–105

```
102 Вызывает _buffer.AddRef()
103 Вызывает _buffer.AddReaderRef(_readerIdx)
104 Возвращает new ComputeBufferReader(_buffer, _readerIdx)
```

<a id="sym-12781"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 108 · method

```
Dispose()
```

AST · строки 108–116

```
110 Если _buffer != null
112   Вызывает _buffer.ReleaseReaderRef(_readerIdx)
113   Вызывает _buffer.Release()
114   Записывает в _buffer значение null!
```

<a id="sym-12782"></a>

## Detach

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 121 · method

```
Detach()
```

AST · строки 121–121

```
121 Результат выражения — _buffer.DetachReader(_readerIdx)
```

<a id="sym-12783"></a>

## AdvanceReadPosition

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 132 · method

```
AdvanceReadPosition(int length)
```

AST · строки 132–132

```
132 Результат выражения — _buffer.AdvanceReadPosition(_readerIdx, length)
```

<a id="sym-12784"></a>

## GetReadBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 138 · method

```
GetReadBuffer()
```

AST · строки 138–138

```
138 Результат выражения — _buffer.GetReadBuffer(_readerIdx)
```

<a id="sym-12785"></a>

## ReadAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 146 · method

```
ReadAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 146–160

```
148 Цикл — for (; ; )
150   Объявляет — ReadOnlyMemory<byte> readMemory = GetReadBuffer();
151   Если IsComplete || readMemory.Length > 0
153     Объявляет — int length = Math.Min(readMemory.Length, buffer.Length);
154     Вызывает readMemory.Slice(0, length).CopyTo(buffer)
155     Вызывает AdvanceReadPosition(length)
156     Возвращает length
158   Операция — await WaitToReadAsync(1, cancellationToken)
```

<a id="sym-12786"></a>

## WaitToReadAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 168 · method

```
WaitToReadAsync(int minLength, CancellationToken cancellationToken = default)
```

AST · строки 168–168

```
168 Результат выражения — _buffer.WaitToReadAsync(_readerIdx, minLength, cancellationToken)
```

<a id="sym-12787"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 185 · method

```
AddRef()
```

AST · строки 185–190

```
187 Вызывает _detail.AddRef()
188 Вызывает _detail.AddWriterRef()
189 Возвращает new ComputeBufferWriter(_detail)
```

<a id="sym-12788"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 193 · method

```
Dispose()
```

AST · строки 193–201

```
195 Если _detail != null
197   Вызывает _detail.ReleaseWriterRef()
198   Вызывает _detail.Release()
199   Записывает в _detail значение null!
```

<a id="sym-12789"></a>

## AdvanceWritePosition

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 204 · method

```
AdvanceWritePosition(int size)
```

AST · строки 204–204

```
204 Результат выражения — _detail.AdvanceWritePosition(size)
```

<a id="sym-12790"></a>

## GetWriteBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 210 · method

```
GetWriteBuffer()
```

AST · строки 210–210

```
210 Результат выражения — _detail.GetWriteBuffer()
```

<a id="sym-12791"></a>

## MarkComplete

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 216 · method

```
MarkComplete()
```

AST · строки 216–216

```
216 Результат выражения — _detail.MarkComplete()
```

<a id="sym-12792"></a>

## WriteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 223 · method

```
WriteAsync(ReadOnlyMemory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 223–236

```
225 Цикл с условием — while (buffer.Length > 0)
227   Объявляет — Memory<byte> writeMemory = GetWriteBuffer();
228   Если writeMemory.Length >= buffer.Length
230     Вызывает buffer.CopyTo(writeMemory)
231     Вызывает AdvanceWritePosition(buffer.Length)
232     Выходит из ближайшего цикла или switch — break;
234   Операция — await WaitToWriteAsync(buffer.Length, cancellationToken)
```

<a id="sym-12793"></a>

## WaitToWriteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 244 · method

```
WaitToWriteAsync(int minLength, CancellationToken cancellationToken = default)
```

AST · строки 244–244

```
244 Результат выражения — _detail.WaitToWriteAsync(minLength, cancellationToken)
```

<a id="sym-12794"></a>

## ChunkState

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 279 · method

```
ChunkState(ulong Value)
```

AST · строки 279–298

```
291 Инициализирует — : this(((ulong)writerState << 62) | ((ulong)readerFlags << 31) | (uint)length)
291 Пустое тело функции.
```

<a id="sym-12795"></a>

## ChunkStatePtr

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 307 · method

```
ChunkStatePtr(ulong* data)
```

AST файла · строки 307–307

```
307 Результат выражения — _data = data
```

<a id="sym-12796"></a>

## Get

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 310 · method

```
Get()
```

AST · строки 310–310

```
310 Результат выражения — new(Interlocked.CompareExchange(ref *_data, 0, 0))
```

<a id="sym-12797"></a>

## TryUpdate

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 316 · method

```
TryUpdate(ChunkState prevState, ChunkState nextState)
```

AST · строки 316–316

```
316 Результат выражения — Interlocked.CompareExchange(ref *_data, nextState.Value, prevState.Value) == prevState.Value
```

<a id="sym-12798"></a>

## Append

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 319 · method

```
Append(int length)
```

AST · строки 319–319

```
319 Результат выражения — Interlocked.Add(ref *_data, (ulong)length)
```

<a id="sym-12799"></a>

## MarkComplete

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 322 · method

```
MarkComplete()
```

AST · строки 322–322

```
322 Результат выражения — Interlocked.Or(ref *_data, new ChunkState(WriteState.Complete, 0, 0).Value)
```

<a id="sym-12800"></a>

## StartReading

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 325 · method

```
StartReading(int readerIdx)
```

AST · строки 325–325

```
325 Результат выражения — Interlocked.Or(ref *_data, new ChunkState(0, 1 << readerIdx, 0).Value)
```

<a id="sym-12801"></a>

## FinishReading

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 328 · method

```
FinishReading(int readerIdx)
```

AST · строки 328–328

```
328 Результат выражения — Interlocked.And(ref *_data, ~new ChunkState(0, 1 << readerIdx, 0).Value)
```

<a id="sym-12802"></a>

## FinishWriting

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 331 · method

```
FinishWriting()
```

AST · строки 331–331

```
331 Результат выражения — Interlocked.And(ref *_data, ~new ChunkState(WriteState.Writing, 0, 0).Value)
```

<a id="sym-12803"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 334 · method

```
ToString()
```

AST · строки 334–334

```
334 Результат выражения — Get().ToString()
```

<a id="sym-12804"></a>

## ReaderState

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 340 · method

```
ReaderState(ulong Value)
```

AST · строки 340–353

```
343 Инициализирует — : this((ulong)(uint)offset | ((ulong)(uint)chunkIdx << 32) | ((ulong)(uint)refCount << 40) | ((ulong)((detached ? (1UL << 63) : 0))))
344 Пустое тело функции.
```

<a id="sym-12805"></a>

## ReaderStatePtr

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 362 · method

```
ReaderStatePtr(ulong* data)
```

AST файла · строки 362–362

```
362 Результат выражения — _data = data
```

<a id="sym-12806"></a>

## Get

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 365 · method

```
Get()
```

AST · строки 365–365

```
365 Результат выражения — new(Interlocked.CompareExchange(ref *_data, 0, 0))
```

<a id="sym-12807"></a>

## TryUpdate

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 371 · method

```
TryUpdate(ReaderState prevState, ReaderState nextState)
```

AST · строки 371–371

```
371 Результат выражения — Interlocked.CompareExchange(ref *_data, nextState.Value, prevState.Value) == prevState.Value
```

<a id="sym-12808"></a>

## WriterState

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 377 · method

```
WriterState(ulong Value)
```

AST · строки 377–390

```
380 Инициализирует — : this((ulong)(uint)chunkIdx | ((ulong)(uint)readerFlags << 32) | ((ulong)(uint)refCount << 48) | (hasWrapped ? (1UL << 63) : 0))
381 Пустое тело функции.
```

<a id="sym-12809"></a>

## WriterStatePtr

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 399 · method

```
WriterStatePtr(ulong* data)
```

AST файла · строки 399–399

```
399 Результат выражения — _data = data
```

<a id="sym-12810"></a>

## Get

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 402 · method

```
Get()
```

AST · строки 402–402

```
402 Результат выражения — new(Interlocked.CompareExchange(ref *_data, 0, 0))
```

<a id="sym-12811"></a>

## TryUpdate

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 408 · method

```
TryUpdate(WriterState prevState, WriterState nextState)
```

AST · строки 408–408

```
408 Результат выражения — Interlocked.CompareExchange(ref *_data, nextState.Value, prevState.Value) == prevState.Value
```

<a id="sym-12812"></a>

## HeaderPtr

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 418 · method

```
HeaderPtr(ulong* data)
```

AST файла · строки 418–418

```
418 Результат выражения — _data = data
```

<a id="sym-12813"></a>

## HeaderPtr

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 420 · method

```
HeaderPtr(ulong* data, int numReaders, int numChunks, int chunkLength)
```

Границы Ctags · строки 420–426

```
422 Записывает в _data значение data
423 Записывает в data[0] значение ((ulong)(uint)chunkLength << 32) | ((ulong)(uint)numChunks << 16) | (uint)numReaders
425 Вызывает GetChunkStatePtr(0).Set(new ChunkState(WriteState.Writing, 0, 0))
```

<a id="sym-12814"></a>

## GetWriterStatePtr

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 432 · method

```
GetWriterStatePtr()
```

AST · строки 432–432

```
432 Результат выражения — new(_data + 1)
```

<a id="sym-12815"></a>

## GetReaderStatePtr

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 434 · method

```
GetReaderStatePtr(int readerIdx)
```

AST · строки 434–434

```
434 Результат выражения — new(_data + 2 + readerIdx)
```

<a id="sym-12816"></a>

## GetChunkStatePtr

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 436 · method

```
GetChunkStatePtr(int chunkIdx)
```

AST · строки 436–436

```
436 Результат выражения — new(_data + 2 + ComputeBuffer.MaxReaders + chunkIdx)
```

<a id="sym-12817"></a>

## BufferDebugProxy

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 447 · method

```
BufferDebugProxy(ComputeBufferDetail buffer)
```

Границы Ctags · строки 447–467

```
449 Записывает в RefCount значение buffer._refCount
451 Объявляет — HeaderPtr headerPtr = buffer._headerPtr;
452 Записывает в ChunkLength значение headerPtr.ChunkLength
454 Записывает в Writer значение headerPtr.GetWriterStatePtr().Get()
456 Записывает в Chunks значение new ChunkState[headerPtr.NumChunks]
457 Цикл — for (int chunkIdx = 0; chunkIdx < headerPtr.NumChunks; chunkIdx++)
459   Записывает в Chunks[chunkIdx] значение headerPtr.GetChunkStatePtr(chunkIdx).Get()
462 Записывает в Readers значение new ReaderState[headerPtr.NumReaders]
463 Цикл — for (int readerIdx = 0; readerIdx < headerPtr.NumReaders; readerIdx++)
465   Записывает в Readers[readerIdx] значение headerPtr.GetReaderStatePtr(readerIdx).Get()
```

<a id="sym-12818"></a>

## ComputeBufferDetail

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 477 · method

```
ComputeBufferDetail(HeaderPtr headerPtr, Memory<byte>[] chunks)
```

Границы Ctags · строки 477–481

```
479 Записывает в _headerPtr значение headerPtr
480 Записывает в _chunks значение chunks
```

<a id="sym-12819"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 486 · method

```
AddRef()
```

AST · строки 486–489

```
488 Вызывает Interlocked.Increment(ref _refCount)
```

<a id="sym-12820"></a>

## Release

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 494 · method

```
Release()
```

AST · строки 494–500

```
496 Если Interlocked.Decrement(ref _refCount) == 0
498   Вызывает Dispose()
```

<a id="sym-12821"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 503 · method

```
Dispose()
```

AST · строки 503–507

```
505 Вызывает Dispose(true)
506 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-12822"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 512 · method

```
Dispose(bool disposing)
```

AST · строки 512–516

```
514 Записывает в _headerPtr значение default
515 Записывает в _chunks значение []
```

<a id="sym-12823"></a>

## SetReadEvent

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 521 · method

```
SetReadEvent(int readerIdx)
```

Явное объявление · строки 521–521

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12824"></a>

## SetAllReadEvents

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 526 · method

```
SetAllReadEvents()
```

AST · строки 526–532

```
528 Цикл — for (int readerIdx = 0; readerIdx < _headerPtr.NumReaders; readerIdx++)
530   Вызывает SetReadEvent(readerIdx)
```

<a id="sym-12825"></a>

## WaitToReadAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 537 · method

```
WaitToReadAsync(int readerIdx, CancellationToken cancellationToken)
```

Явное объявление · строки 537–537

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12826"></a>

## SetWriteEvent

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 542 · method

```
SetWriteEvent()
```

Явное объявление · строки 542–542

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12827"></a>

## WaitToWriteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 547 · method

```
WaitToWriteAsync(CancellationToken cancellationToken)
```

Явное объявление · строки 547–547

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12828"></a>

## CreateReader

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 552 · method

```
CreateReader()
```

AST · строки 552–587

```
554 Цикл — for (int readerIdx = 0; readerIdx < _headerPtr.NumReaders; readerIdx++)
556   Объявляет — ReaderStatePtr readerStatePtr = _headerPtr.GetReaderStatePtr(readerIdx);
557   Цикл — for (; ; )
559     Объявляет — ReaderState readerState = readerStatePtr.Get();
560     Если readerState.RefCount > 0
562       Выходит из ближайшего цикла или switch — break;
564     Если readerStatePtr.TryUpdate(readerState, new ReaderState(0, 0, 1, false))
566       Объявляет — WriterStatePtr writerStatePtr = _headerPtr.GetWriterStatePtr();
567       Цикл — for (; ; )
569         Объявляет — WriterState writerState = writerStatePtr.Get();
570         Если writerState.HasWrapped
572           Выбрасывает исключение — throw new InvalidOperationException("Cannot create a new reader after writer has wrapped back to the first chunk");
574         Если writerStatePtr.TryUpdate(writerState, new WriterState(writerState.ChunkIdx, writerState.ReaderFlags | (1 << readerIdx), writerState.RefCount, writerState.HasWrapped))
576           Цикл — for (int writeChunkIdx = 0; writeChunkIdx <= writerState.ChunkIdx; writeChunkIdx++)
578             Вызывает _headerPtr.GetChunkStatePtr(writeChunkIdx).StartReading(readerIdx)
580           Возвращает readerIdx
586 Выбрасывает исключение — throw new InvalidOperationException("Unable to allocate reader; all available readers are in use.");
```

<a id="sym-12829"></a>

## AddReaderRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 589 · method

```
AddReaderRef(int readerIdx)
```

AST · строки 589–604

```
591 Объявляет — ReaderStatePtr readerStatePtr = _headerPtr.GetReaderStatePtr(readerIdx);
592 Цикл — for (; ; )
594   Объявляет — ReaderState readerState = readerStatePtr.Get();
595   Если readerState.RefCount == 0
597     Выбрасывает исключение — throw new InvalidOperationException("Refcount for reader is zero");
599   Если readerStatePtr.TryUpdate(readerState, new ReaderState(readerState.ChunkIdx, readerState.Offset, readerState.RefCount + 1, readerState.Detached))
601     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-12830"></a>

## ReleaseReaderRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 606 · method

```
ReleaseReaderRef(int readerIdx)
```

AST · строки 606–630

```
608 Объявляет — ReaderStatePtr readerStatePtr = _headerPtr.GetReaderStatePtr(readerIdx);
609 Цикл — for (; ; )
611   Объявляет — ReaderState readerState = readerStatePtr.Get();
612   Если readerState.RefCount == 0
614     Выбрасывает исключение — throw new InvalidOperationException("Refcount for reader is already zero");
617   Если readerState.RefCount == 1
619     Цикл — for (int idx = 0; idx < _headerPtr.NumChunks; idx++)
621       Вызывает _headerPtr.GetChunkStatePtr(idx).FinishReading(readerIdx)
625   Если readerStatePtr.TryUpdate(readerState, new ReaderState(readerState.ChunkIdx, readerState.Offset, readerState.RefCount - 1, readerState.Detached))
627     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-12831"></a>

## CreateWriter

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 632 · method

```
CreateWriter()
```

AST · строки 632–656

```
634 Объявляет — WriterStatePtr writerStatePtr = _headerPtr.GetWriterStatePtr();
635 Цикл — for (; ; )
637   Объявляет — WriterState writerState = writerStatePtr.Get();
638   Если writerState.RefCount > 0
640     Выбрасывает исключение — throw new InvalidOperationException("Writer has already been created for this buffer");
642   Если writerStatePtr.TryUpdate(writerState, new WriterState(writerState.ChunkIdx, writerState.ReaderFlags, 1, writerState.HasWrapped))
644     Объявляет — ChunkStatePtr chunkStatePtr = _headerPtr.GetChunkStatePtr(writerState.ChunkIdx);
645     Цикл — for (; ; )
647       Объявляет — ChunkState chunkState = chunkStatePtr.Get();
648       Если chunkStatePtr.TryUpdate(chunkState, new ChunkState(WriteState.Writing, chunkState.ReaderFlags, chunkState.Length))
650         Выходит из ближайшего цикла или switch — break;
653     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-12832"></a>

## AddWriterRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 658 · method

```
AddWriterRef()
```

AST · строки 658–673

```
660 Объявляет — WriterStatePtr writerStatePtr = _headerPtr.GetWriterStatePtr();
661 Цикл — for (; ; )
663   Объявляет — WriterState writerState = writerStatePtr.Get();
664   Если writerState.RefCount == 0
666     Выбрасывает исключение — throw new InvalidOperationException("Writer does not exist for this buffer");
668   Если writerStatePtr.TryUpdate(writerState, new WriterState(writerState.ChunkIdx, writerState.ReaderFlags, writerState.RefCount + 1, writerState.HasWrapped))
670     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-12833"></a>

## ReleaseWriterRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 675 · method

```
ReleaseWriterRef()
```

AST · строки 675–696

```
677 Объявляет — WriterStatePtr writerStatePtr = _headerPtr.GetWriterStatePtr();
678 Цикл — for (; ; )
680   Объявляет — WriterState writerState = writerStatePtr.Get();
681   Если writerState.RefCount == 0
683     Выбрасывает исключение — throw new InvalidOperationException("Writer does not exist for this buffer");
686   Если writerState.RefCount == 1
688     Вызывает MarkComplete()
691   Если writerStatePtr.TryUpdate(writerState, new WriterState(writerState.ChunkIdx, writerState.ReaderFlags, writerState.RefCount - 1, writerState.HasWrapped))
693     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-12834"></a>

## IsComplete

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 699 · method

```
IsComplete(int readerIdx)
```

AST · строки 699–709

```
701 Объявляет — ReaderState readerState = _headerPtr.GetReaderStatePtr(readerIdx).Get();
702 Если readerState.Detached
704   Возвращает true
707 Объявляет — ChunkState chunkState = _headerPtr.GetChunkStatePtr(readerState.ChunkIdx).Get();
708 Возвращает chunkState.WriteState == WriteState.Complete && readerState.Offset == chunkState.Length
```

<a id="sym-12835"></a>

## DetachReader

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 712 · method

```
DetachReader(int readerIdx)
```

AST · строки 712–724

```
714 Объявляет — ReaderStatePtr readerStatePtr = _headerPtr.GetReaderStatePtr(readerIdx);
715 Цикл — for (; ; )
717   Объявляет — ReaderState readerState = readerStatePtr.Get();
718   Если readerStatePtr.TryUpdate(readerState, new ReaderState(readerState.ChunkIdx, readerState.Offset, readerState.RefCount, true))
720     Вызывает SetReadEvent(readerIdx)
721     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-12836"></a>

## AdvanceReadPosition

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 727 · method

```
AdvanceReadPosition(int readerIdx, int offset)
```

AST · строки 727–739

```
729 Объявляет — ReaderStatePtr readerStatePtr = _headerPtr.GetReaderStatePtr(readerIdx);
730 Цикл — for (; ; )
732   Объявляет — ReaderState readerState = readerStatePtr.Get();
733   Если readerStatePtr.TryUpdate(readerState, new ReaderState(readerState.ChunkIdx, readerState.Offset + offset, readerState.RefCount, readerState.Detached))
735     Вызывает SetReadEvent(readerIdx)
736     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-12837"></a>

## GetReadBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 742 · method

```
GetReadBuffer(int readerIdx)
```

AST · строки 742–757

```
744 Объявляет — ReaderState readerState = _headerPtr.GetReaderStatePtr(readerIdx).Get();
746 Объявляет — ChunkStatePtr chunkStatePtr = _headerPtr.GetChunkStatePtr(readerState.ChunkIdx);
747 Объявляет — ChunkState chunkState = chunkStatePtr.Get();
749 Если chunkState.HasReaderFlag(readerIdx)
751   Возвращает _chunks[readerState.ChunkIdx].Slice(readerState.Offset, chunkState.Length - readerState.Offset)
754 Иначе
755   Возвращает ReadOnlyMemory<byte>.Empty
```

<a id="sym-12838"></a>

## WaitToReadAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 760 · method

```
WaitToReadAsync(int readerIdx, int minLength, CancellationToken cancellationToken = default)
```

AST · строки 760–813

```
762 Цикл — for (; ; )
764   Объявляет — ReaderStatePtr readerStatePtr = _headerPtr.GetReaderStatePtr(readerIdx);
765   Объявляет — ReaderState readerState = readerStatePtr.Get();
766   Если readerState.Detached
768     Возвращает false
771   Объявляет — ChunkStatePtr chunkStatePtr = _headerPtr.GetChunkStatePtr(readerState.ChunkIdx);
772   Объявляет — ChunkState chunkState = chunkStatePtr.Get();
774   Если !chunkState.HasReaderFlag(readerIdx)
777     Операция — await WaitToReadAsync(readerIdx, cancellationToken)
779   Иначе
779     Если readerState.Offset + minLength <= chunkState.Length
782       Возвращает true
784     Иначе
784       Если chunkState.WriteState == WriteState.Writing
787         Операция — await WaitToReadAsync(readerIdx, cancellationToken)
789       Иначе
789         Если readerState.Offset < chunkState.Length || chunkState.WriteState == WriteState.Complete
792           Возвращает false
794         Иначе
794           Если chunkState.WriteState == WriteState.MovedToNext
797             Вызывает chunkStatePtr.FinishReading(readerIdx)
798             Вызывает SetWriteEvent()
800             Объявляет — int nextChunkIdx = readerState.ChunkIdx + 1;
801             Если nextChunkIdx == _headerPtr.NumChunks
803               Записывает в nextChunkIdx значение 0
806             Вызывает readerStatePtr.TryUpdate(readerState, new ReaderState(nextChunkIdx, 0, readerState.RefCount, readerState.Detached))
809           Иначе
810             Выбрасывает исключение — throw new NotImplementedException($"Invalid write state for buffer: {chunkState.WriteState}");
```

<a id="sym-12839"></a>

## MarkComplete

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 816 · method

```
MarkComplete()
```

AST · строки 816–829

```
818 Объявляет — WriterState writerState = _headerPtr.GetWriterStatePtr().Get();
820 Объявляет — ChunkStatePtr chunkStatePtr = _headerPtr.GetChunkStatePtr(writerState.ChunkIdx);
821 Если chunkStatePtr.Get().WriteState != WriteState.Complete
823   Вызывает chunkStatePtr.MarkComplete()
824   Вызывает SetAllReadEvents()
825   Возвращает true
828 Возвращает false
```

<a id="sym-12840"></a>

## AdvanceWritePosition

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 832 · method

```
AdvanceWritePosition(int size)
```

AST · строки 832–846

```
834 Если size > 0
836   Объявляет — WriterState writerState = _headerPtr.GetWriterStatePtr().Get();
838   Объявляет — ChunkStatePtr chunkStatePtr = _headerPtr.GetChunkStatePtr(writerState.ChunkIdx);
839   Объявляет — ChunkState chunkState = chunkStatePtr.Get();
841   Вызывает Debug.Assert(chunkState.WriteState == WriteState.Writing)
842   Вызывает chunkStatePtr.Append(size)
844   Вызывает SetAllReadEvents()
```

<a id="sym-12841"></a>

## GetWriteBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 849 · method

```
GetWriteBuffer()
```

AST · строки 849–862

```
851 Объявляет — WriterState writerState = _headerPtr.GetWriterStatePtr().Get();
853 Объявляет — ChunkState chunkState = _headerPtr.GetChunkStatePtr(writerState.ChunkIdx).Get();
854 Если chunkState.WriteState == WriteState.Writing
856   Возвращает _chunks[writerState.ChunkIdx].Slice(chunkState.Length)
859 Иначе
860   Возвращает Memory<byte>.Empty
```

<a id="sym-12842"></a>

## WaitToWriteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeBuffer.cs, строка 865 · method

```
WaitToWriteAsync(int minSize, CancellationToken cancellationToken = default)
```

AST · строки 865–926

```
867 Если minSize > _headerPtr.ChunkLength
869   Выбрасывает исключение — throw new ArgumentException("Requested read size is larger than chunk size.", nameof(minSize));
873 Объявляет — WriterState writerState = _headerPtr.GetWriterStatePtr().Get();
874 Объявляет — int writeChunkIdx = writerState.ChunkIdx;
876 Объявляет — ChunkStatePtr writeChunkStatePtr = _headerPtr.GetChunkStatePtr(writeChunkIdx);
879 Объявляет — ChunkState chunkState = writeChunkStatePtr.Get();
880 Если chunkState.WriteState == WriteState.Writing
882   Объявляет — int length = chunkState.Length;
883   Если length + minSize <= _headerPtr.ChunkLength
885     Завершает вызов без значения
888   Вызывает writeChunkStatePtr.FinishWriting()
889   Вызывает SetAllReadEvents()
892 Если chunkState.WriteState == WriteState.Complete
894   Завершает вызов без значения
898 Объявляет — int nextWriteChunkIdx = writeChunkIdx + 1;
899 Если nextWriteChunkIdx == _chunks.Length
901   Записывает в nextWriteChunkIdx значение 0
905 Объявляет — ChunkStatePtr nextWriteChunkStatePtr = _headerPtr.GetChunkStatePtr(nextWriteChunkIdx);
906 Цикл — for (; ; )
908   Объявляет — ChunkState nextWriteChunkState = nextWriteChunkStatePtr.Get();
909   Если nextWriteChunkState.ReaderFlags != 0
911     Операция — await WaitToWriteAsync(cancellationToken)
913   Иначе
913     Если nextWriteChunkStatePtr.TryUpdate(nextWriteChunkState, new ChunkState(WriteState.Writing, writerState.ReaderFlags, 0))
915       Объявляет — WriterStatePtr writerStatePtr = _headerPtr.GetWriterStatePtr();
916       Если writerStatePtr.TryUpdate(writerState, new WriterState(nextWriteChunkIdx, writerState.ReaderFlags, writerState.RefCount, nextWriteChunkIdx == 0))
918         Выходит из ближайшего цикла или switch — break;
921       Иначе
922         Записывает в writerState значение writerStatePtr.Get()
```

<a id="sym-12843"></a>

## ComputeChannel

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeChannel.cs, строка 30 · method

```
ComputeChannel(ComputeBufferReader recvBufferReader, ComputeBufferWriter sendBufferWriter)
```

Границы Ctags · строки 30–34

```
32 Записывает в Reader значение recvBufferReader.AddRef()
33 Записывает в Writer значение sendBufferWriter.AddRef()
```

<a id="sym-12844"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeChannel.cs, строка 37 · method

```
Dispose()
```

AST · строки 37–41

```
39 Вызывает Reader.Dispose()
40 Вызывает Writer.Dispose()
```

<a id="sym-12845"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeChannel.cs, строка 48 · method

```
SendAsync(ReadOnlyMemory<byte> memory, CancellationToken cancellationToken = default)
```

AST · строки 48–48

```
48 Результат выражения — Writer.WriteAsync(memory, cancellationToken)
```

<a id="sym-12846"></a>

## RecvAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeChannel.cs, строка 55 · method

```
RecvAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 55–55

```
55 Результат выражения — Reader.ReadAsync(buffer, cancellationToken)
```

<a id="sym-12847"></a>

## RecvMessageAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeChannel.cs, строка 62 · method

```
RecvMessageAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 62–68

```
64 Если !await TryRecvMessageAsync(buffer, cancellationToken)
66   Выбрасывает исключение — throw new EndOfStreamException();
```

<a id="sym-12848"></a>

## TryRecvMessageAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeChannel.cs, строка 75 · method

```
TryRecvMessageAsync(Memory<byte> buffer, CancellationToken cancellationToken = default)
```

AST · строки 75–87

```
77 Цикл — for (int offset = 0; offset < buffer.Length;)
79   Объявляет — int read = await RecvAsync(buffer.Slice(offset), cancellationToken);
80   Если read == 0
82     Возвращает false
84   Обновляет offset операцией += с read
86 Возвращает true
```

<a id="sym-12849"></a>

## MarkComplete

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeChannel.cs, строка 92 · method

```
MarkComplete()
```

AST · строки 92–92

```
92 Результат выражения — Writer.MarkComplete()
```

<a id="sym-12850"></a>

## ComputeException

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeExceptions.cs, строка 13 · method

```
ComputeException(string message)
```

Границы Ctags · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-12851"></a>

## ComputeException

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeExceptions.cs, строка 18 · method

```
ComputeException(string? message, Exception? innerException)
```

Границы Ctags · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-12852"></a>

## ComputeInternalException

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeExceptions.cs, строка 32 · method

```
ComputeInternalException(string message)
```

Границы Ctags · строки 32–35

```
34 Пустое тело функции.
```

<a id="sym-12853"></a>

## ComputeRemoteException

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeExceptions.cs, строка 48 · method

```
ComputeRemoteException(ExceptionMessage message)
```

Границы Ctags · строки 48–51

```
50 Пустое тело функции.
```

<a id="sym-12854"></a>

## ComputeRemoteException

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeExceptions.cs, строка 56 · method

```
ComputeRemoteException(string message, string description)
```

Границы Ctags · строки 56–60

```
59 Записывает в _description значение "From remote machine: " + description
```

<a id="sym-12855"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeExceptions.cs, строка 63 · method

```
ToString()
```

AST · строки 63–63

```
63 Результат выражения — _description
```

<a id="sym-12856"></a>

## ConnectionMetadataPort

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeMessages.cs, строка 39 · method

```
ConnectionMetadataPort(int port, int agentPort)
```

Границы Ctags · строки 39–43

```
41 Записывает в Port значение port
42 Записывает в AgentPort значение agentPort
```

<a id="sym-12857"></a>

## UbaConfig

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeMessages.cs, строка 57 · method

```
UbaConfig(string cacheEndpoint, string cacheSessionKey, bool writeAccess)
```

Комментарий исходника

```
<summary>
Configuration settings for Unreal Build Accelerator (UBA) for a compute task invocation
Contains cache server connectivity and other UBA-related settings.
</summary>
```

<a id="sym-12858"></a>

## GetBundleOptions

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeProtocol.cs, строка 45 · method

```
GetBundleOptions(ComputeProtocol protocol)
```

AST · строки 45–55

```
47 Если protocol <= ComputeProtocol.Latest
49   Возвращает new BundleOptions { MaxVersion = BundleVersion.PacketSequence }
52 Иначе
53   Выбрасывает исключение — throw new NotSupportedException($"Unknown compute protocol version ('{(int)protocol}')");
```

<a id="sym-12859"></a>

## AttachRecvBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 38 · method

```
AttachRecvBuffer(int channelId, ComputeBuffer recvBuffer)
```

Явное объявление · строки 38–38

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12860"></a>

## AttachSendBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 45 · method

```
AttachSendBuffer(int channelId, ComputeBuffer sendBuffer)
```

Явное объявление · строки 45–45

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12861"></a>

## CreateChannel

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 51 · method

```
CreateChannel(int channelId)
```

AST · строки 51–56

```
53 Объявляет — using SharedMemoryBuffer recvBuffer = SharedMemoryBuffer.CreateNew(null, 65536);
54 Объявляет — using SharedMemoryBuffer sendBuffer = SharedMemoryBuffer.CreateNew(null, 65536);
55 Возвращает CreateChannel(channelId, recvBuffer, sendBuffer)
```

<a id="sym-12862"></a>

## CreateChannel

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 64 · method

```
CreateChannel(int channelId, ComputeBuffer recvBuffer, ComputeBuffer sendBuffer)
```

AST · строки 64–73

```
66 Вызывает AttachRecvBuffer(channelId, recvBuffer)
67 Вызывает AttachSendBuffer(channelId, sendBuffer)
69 Объявляет — using ComputeBufferReader recvBufferReader = recvBuffer.CreateReader();
70 Объявляет — using ComputeBufferWriter sendBufferWriter = sendBuffer.CreateWriter();
72 Возвращает new ComputeChannel(recvBufferReader, sendBufferWriter)
```

<a id="sym-12863"></a>

## WorkerComputeSocket

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 105 · method

```
WorkerComputeSocket(ComputeBufferWriter commandBufferWriter, ILogger logger)
```

Границы Ctags · строки 105–109

```
107 Записывает в _commandBufferWriter значение commandBufferWriter
108 Записывает в _logger значение logger
```

<a id="sym-12864"></a>

## Open

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 114 · method

```
Open()
```

AST · строки 114–114

```
114 Результат выражения — Open(NullLogger.Instance)
```

<a id="sym-12865"></a>

## Open

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 120 · method

```
Open(ILogger logger)
```

AST · строки 120–129

```
122 Объявляет — string? baseName = Environment.GetEnvironmentVariable(IpcEnvVar);
123 Если baseName == null
125   Выбрасывает исключение — throw new InvalidOperationException($"Environment variable {IpcEnvVar} is not defined; cannot connect as worker.");
128 Возвращает Open(baseName, logger)
```

<a id="sym-12866"></a>

## Open

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 136 · method

```
Open(string commandBufferName, ILogger logger)
```

AST · строки 136–140

```
138 Объявляет — using SharedMemoryBuffer commandBuffer = SharedMemoryBuffer.OpenExisting(commandBufferName);
139 Возвращает new WorkerComputeSocket(commandBuffer.CreateWriter(), logger)
```

<a id="sym-12867"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 143 · method

```
Dispose()
```

AST · строки 143–146

```
145 Вызывает _commandBufferWriter.Dispose()
```

<a id="sym-12868"></a>

## AttachRecvBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 149 · method

```
AttachRecvBuffer(int channelId, ComputeBuffer buffer)
```

AST · строки 149–154

```
151 Вызывает _buffers.Add(buffer.AddRef())
152 Объявляет — string bufferName = ((SharedMemoryBufferDetail)buffer._detail).Name;
153 Вызывает AttachBuffer(IpcMessage.AttachRecvBuffer, channelId, bufferName)
```

<a id="sym-12869"></a>

## AttachSendBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 157 · method

```
AttachSendBuffer(int channelId, ComputeBuffer buffer)
```

AST · строки 157–162

```
159 Вызывает _buffers.Add(buffer.AddRef())
160 Объявляет — string bufferName = ((SharedMemoryBufferDetail)buffer._detail).Name;
161 Вызывает AttachBuffer(IpcMessage.AttachSendBuffer, channelId, bufferName)
```

<a id="sym-12870"></a>

## AttachBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 164 · method

```
AttachBuffer(IpcMessage message, int channelId, string bufferName)
```

AST · строки 164–172

```
166 Объявляет — MemoryWriter writer = new(_commandBufferWriter.GetWriteBuffer());
167 Вызывает writer.WriteUnsignedVarInt((int)message)
168 Вызывает writer.WriteUnsignedVarInt(channelId)
169 Вызывает writer.WriteString(bufferName)
171 Вызывает _commandBufferWriter.AdvanceWritePosition(writer.Length)
```

<a id="sym-12871"></a>

## WorkerComputeSocketBridge

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 193 · method

```
WorkerComputeSocketBridge(SharedMemoryBuffer ipcBuffer, ComputeBufferReader ipcBufferReader, BackgroundTask backgroundTask, ILogger logger)
```

Границы Ctags · строки 193–199

```
195 Записывает в _ipcBuffer значение ipcBuffer
196 Записывает в _ipcBufferReader значение ipcBufferReader
197 Записывает в _backgroundTask значение backgroundTask
198 Записывает в _logger значение logger
```

<a id="sym-12872"></a>

## CreateAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 207 · method

```
CreateAsync(ComputeSocket socket, ILogger logger)
```

AST · строки 207–229

```
209 Объявляет — SharedMemoryBuffer? ipcBuffer = null;
210 Объявляет — ComputeBufferReader? ipcBufferReader = null;
211 Объявляет — BackgroundTask? backgroundTask = null;
212 Защищённый блок — try
214   Записывает в ipcBuffer значение SharedMemoryBuffer.CreateNew(null, 1, 64 * 1024)
215   Записывает в ipcBufferReader значение ipcBuffer.CreateReader()
216   Записывает в backgroundTask значение BackgroundTask.StartNew(ctx => ProcessIpcMessagesAsync(socket, ipcBufferReader, logger, ctx))
217   Возвращает new WorkerComputeSocketBridge(ipcBuffer, ipcBufferReader, backgroundTask, logger)
219   Обработчик исключения — catch
221     Если backgroundTask != null
223       Операция — await backgroundTask.DisposeAsync()
225     Вызывает ipcBufferReader?.Dispose()
226     Вызывает ipcBuffer?.Dispose()
227     Выбрасывает исключение — throw;
```

<a id="sym-12873"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 232 · method

```
DisposeAsync()
```

AST · строки 232–242

```
234 Операция — await _backgroundTask.DisposeAsync()
235 Вызывает _logger.LogDebug("Ipc message loop is complete")
237 Вызывает _ipcBufferReader.Dispose()
238 Вызывает _logger.LogDebug("Closed IPC reader")
240 Вызывает _ipcBuffer.Dispose()
241 Вызывает _logger.LogDebug("Closed IPC buffer")
```

<a id="sym-12874"></a>

## ProcessIpcMessagesAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 244 · method

```
ProcessIpcMessagesAsync(ComputeSocket socket, ComputeBufferReader ipcReader, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 244–307

```
246 Объявляет — List<SharedMemoryBuffer> buffers = [];
247 Защищённый блок — try
249   Объявляет — List<(int, ComputeBufferWriter)> writers = [];
250   Цикл с условием — while (await ipcReader.WaitToReadAsync(1, cancellationToken))
252     Объявляет — ReadOnlyMemory<byte> memory = ipcReader.GetReadBuffer();
253     Объявляет — MemoryReader reader = new(memory);
255     Объявляет — IpcMessage message = (IpcMessage)reader.ReadUnsignedVarInt();
256     Защищённый блок — try
258       Выбор ветви — switch (message)
259         Операция — { case IpcMessage.AttachSendBuffer: { int channelId = (int)reader.ReadUnsignedVarInt(); string name = reader.ReadString(); logger.LogDebug("Attaching send buffer for channel {ChannelId} to {Name}", channelId, name); SharedMemoryBuffer buffer = SharedMemoryBuffer.OpenExisting(name); buffers.Add(buffer); socket.AttachSendBuffer(channelId, buffer); } break; case IpcMessage.AttachRecvBuffer: { int channelId = (int)reader.ReadUnsignedVarInt(); string name = reader.ReadString(); logger.LogDebug("Attaching recv buffer for channel {ChannelId} to {Name}", channelId, name); SharedMemoryBuffer buffer = SharedMemoryBuffer.OpenExisting(name); buffers.Add(buffer); socket.AttachRecvBuffer(channelId, buffer); } break; default: throw new InvalidOperationException($"Invalid IPC message: {message}"); }
288       Обработчик исключения — catch (Exception ex)
290         Вызывает logger.LogError(ex, "Exception while processing messages from child process: {Message}", ex.Message)
293     Вызывает ipcReader.AdvanceReadPosition(memory.Length - reader.RemainingMemory.Length)
296   Обработчик исключения — catch (OperationCanceledException)
298     Вызывает logger.LogDebug("Ipc message loop cancelled")
300 finally
302   Перебор — foreach (SharedMemoryBuffer buffer in buffers)
304     Вызывает buffer.Dispose()
```

<a id="sym-12875"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 329 · method

```
AddRef()
```

AST · строки 329–329

```
329 Результат выражения — Interlocked.Increment(ref _refCount)
```

<a id="sym-12876"></a>

## Release

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 331 · method

```
Release()
```

AST · строки 331–337

```
333 Если Interlocked.Decrement(ref _refCount) == 0
335   Вызывает Dispose()
```

<a id="sym-12877"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 339 · method

```
Dispose()
```

AST · строки 339–343

```
341 Вызывает _writer?.Dispose()
342 Вызывает Semaphore.Dispose()
```

<a id="sym-12878"></a>

## SendBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 354 · method

```
SendBuffer(ComputeBufferReader reader, Func<SendBuffer, CancellationToken, Task> func)
```

Границы Ctags · строки 354–358

```
356 Записывает в _reader значение reader
357 Записывает в Task значение BackgroundTask.StartNew(ctx => func(this, ctx))
```

<a id="sym-12879"></a>

## AddRef

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 360 · method

```
AddRef()
```

AST · строки 360–360

```
360 Результат выражения — Interlocked.Increment(ref _refCount)
```

<a id="sym-12880"></a>

## Release

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 362 · method

```
Release()
```

AST · строки 362–368

```
364 Если Interlocked.Decrement(ref _refCount) == 0
366   Вызывает Dispose()
```

<a id="sym-12881"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 370 · method

```
Dispose()
```

AST · строки 370–374

```
372 Вызывает _reader?.Dispose()
373 Вызывает Semaphore.Dispose()
```

<a id="sym-12882"></a>

## RemoteComputeSocket

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 404 · method

```
RemoteComputeSocket(ComputeTransport transport, ComputeProtocol protocol, ILogger logger)
```

Границы Ctags · строки 404–411

```
406 Записывает в _transport значение transport
407 Записывает в _protocol значение protocol
408 Записывает в _logger значение logger
410 Записывает в _recvTask значение new BackgroundTask(ctx => RunRecvTaskAsync(_transport, ctx))
```

<a id="sym-12883"></a>

## CloseAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 416 · method

```
CloseAsync(CancellationToken cancellationToken)
```

AST · строки 416–447

```
418 Под блокировкой — lock (_lockObject)
420   Если _isClosing
422     Завершает вызов без значения
425   Записывает в _isClosing значение true
428 Защищённый блок — try
431   Операция — await _transport.MarkCompleteAsync(cancellationToken)
434   Операция — await DetachAllBuffersAsync(true, true, cancellationToken)
437   Если _recvTask != null
439     Операция — await _recvTask.DisposeAsync()
440     Записывает в _recvTask значение null
443   Обработчик исключения — catch (SocketException se) when (se.SocketErrorCode is SocketError.ConnectionReset or SocketError.ConnectionAborted)
445     Вызывает _logger.LogInformation("Socket already closed. Ignoring exception")
```

<a id="sym-12884"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 450 · method

```
DisposeAsync()
```

AST · строки 450–455

```
452 Операция — await CloseAsync(CancellationToken.None)
453 Вызывает _sendSemaphore.Dispose()
454 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-12885"></a>

## SendKeepAliveMessageAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 461 · method

```
SendKeepAliveMessageAsync(CancellationToken cancellationToken)
```

AST · строки 461–465

```
463 Вызывает _logger.LogDebug("Sending ping message")
464 Операция — await SendInternalAsync(0, (int)ControlMessageType.KeepAlive, ReadOnlyMemory<byte>.Empty, cancellationToken)
```

<a id="sym-12886"></a>

## RunRecvTaskAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 467 · method

```
RunRecvTaskAsync(ComputeTransport transport, CancellationToken cancellationToken)
```

AST · строки 467–543

```
469 Защищённый блок — try
471   Вызывает _logger.LogDebug("Started socket reader")
473   Объявляет — List<Task> detachTasks = [];
475   Объявляет — byte[] header = new byte[8];
476   Защищённый блок — try
478     Объявляет — Memory<byte> last = Memory<byte>.Empty;
481     Цикл — for (; ; )
483       Вызывает detachTasks.RemoveCompleteTasks()
486       Если !await transport.RecvOptionalAsync(header, cancellationToken)
488         Вызывает _logger.LogDebug("End of socket")
489         Выходит из ближайшего цикла или switch — break;
493       Объявляет — int id = BinaryPrimitives.ReadInt32LittleEndian(header);
494       Объявляет — int size = BinaryPrimitives.ReadInt32LittleEndian(header.AsSpan(4));
497       Если size >= 0
499         Операция — await ReadPacketAsync(transport, id, size, cancellationToken)
501       Иначе
501         Если size == (int)ControlMessageType.Detach
503           Вызывает detachTasks.Add(DetachRecvBufferAsync(id, cancellationToken))
505         Иначе
505           Если size == (int)ControlMessageType.KeepAlive
507             Вызывает _logger.LogDebug("Received ping message")
510           Иначе
511             Вызывает _logger.LogDebug("Unrecognized control message: {Message}", size)
515     Обработчик исключения — catch (OperationCanceledException)
520   Под блокировкой — lock (_lockObject)
522     Записывает в _complete значение true
523     Перебор — foreach (int channelIdx in _recvBuffers.Keys)
525       Вызывает detachTasks.Add(DetachRecvBufferAsync(channelIdx, cancellationToken))
530   Если detachTasks.Count > 0
532     Вызывает _logger.LogDebug("Waiting for detach tasks to complete...")
533     Операция — await Task.WhenAll(detachTasks).WaitAsync(cancellationToken)
536   Вызывает _logger.LogDebug("Closing reader")
538   Обработчик исключения — catch (Exception e)
540     Вызывает _logger.LogInformation(e, "Exception in background receive")
541     Выбрасывает исключение — throw;
```

<a id="sym-12887"></a>

## ReadPacketAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 545 · method

```
ReadPacketAsync(ComputeTransport transport, int id, int size, CancellationToken cancellationToken)
```

AST · строки 545–562

```
547 Если !await TryReadPacketAsync(transport, id, size, cancellationToken)
549   Вызывает _logger.LogInformation("Discarding {Size} bytes received on compute channel {Id}; no buffer attached?", size, id)
551   Объявляет — int bufferSize = Math.Min(size, 65536);
552   Область использования — using (IMemoryOwner<byte> buffer = MemoryPool<byte>.Shared.Rent(bufferSize))
554     Цикл — for (int remaining = size; remaining > 0;)
556       Объявляет — int chunkSize = Math.Min(bufferSize, remaining);
557       Операция — await transport.RecvAsync(buffer.Memory.Slice(0, chunkSize), cancellationToken)
558       Обновляет remaining операцией -= с chunkSize
```

<a id="sym-12888"></a>

## TryReadPacketAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 564 · method

```
TryReadPacketAsync(ComputeTransport transport, int id, int size, CancellationToken cancellationToken)
```

AST · строки 564–624

```
567 Объявляет — RecvBuffer? recvBuffer;
568 Под блокировкой — lock (_lockObject)
570   Если _recvBuffers.TryGetValue(id, out recvBuffer)
572     Вызывает recvBuffer.AddRef()
575   Иначе
576     Возвращает false
581 Объявляет — bool result = false;
582 Защищённый блок — try
584   Операция — await recvBuffer.Semaphore.WaitAsync(cancellationToken)
585   Защищённый блок — try
587     Объявляет — ComputeBufferWriter? writer = recvBuffer._writer;
588     Если writer != null
590       Объявляет — Memory<byte> memory = writer.GetWriteBuffer();
591       Цикл с условием — while (memory.Length < size)
593         Вызывает _logger.LogDebug("No space in buffer {Id}, flushing", id)
594         Операция — await writer.WaitToWriteAsync(size, cancellationToken)
595         Записывает в memory значение writer.GetWriteBuffer()
598       Цикл — for (int offset = 0; offset < size;)
600         Объявляет — int read = await transport.RecvAsync(memory.Slice(offset, size - offset), cancellationToken);
601         Если read == 0
604           Вызывает _logger.LogDebug("Unexpected end of stream while parsing message for channel {Id}; discarding message.", id)
605           Возвращает true
607         Обновляет offset операцией += с read
610       Вызывает writer.AdvanceWritePosition(size)
611       Записывает в result значение true
614   finally
616     Вызывает recvBuffer.Semaphore.Release()
619 finally
621   Вызывает recvBuffer.Release()
623 Возвращает result
```

<a id="sym-12889"></a>

## Set

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 628 · method

```
Set(ReadOnlyMemory<byte> memory, ReadOnlySequenceSegment<byte>? next, long runningIndex)
```

AST · строки 628–633

```
630 Записывает в Memory значение memory
631 Записывает в Next значение next
632 Записывает в RunningIndex значение runningIndex
```

<a id="sym-12890"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 641 · method

```
SendAsync(int id, ReadOnlyMemory<byte> memory, CancellationToken cancellationToken = default)
```

AST · строки 641–647

```
643 Если memory.Length > 0
645   Операция — await SendInternalAsync(id, memory.Length, memory, cancellationToken)
```

<a id="sym-12891"></a>

## MarkCompleteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 650 · method

```
MarkCompleteAsync(int id, CancellationToken cancellationToken = default)
```

AST · строки 650–650

```
650 Результат выражения — SendInternalAsync(id, (int)ControlMessageType.Detach, ReadOnlyMemory<byte>.Empty, cancellationToken)
```

<a id="sym-12892"></a>

## SendInternalAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 652 · method

```
SendInternalAsync(int id, int size, ReadOnlyMemory<byte> memory, CancellationToken cancellationToken)
```

AST · строки 652–669

```
654 Операция — await _sendSemaphore.WaitAsync(cancellationToken)
655 Защищённый блок — try
657   Вызывает BinaryPrimitives.WriteInt32LittleEndian(_header, id)
658   Вызывает BinaryPrimitives.WriteInt32LittleEndian(_header.AsSpan(4), size)
659   Вызывает _headerSegment.Set(_header, _bodySegment, 0)
660   Вызывает _bodySegment.Set(memory, null, _header.Length)
662   Объявляет — ReadOnlySequence<byte> sequence = new(_headerSegment, 0, _bodySegment, memory.Length);
663   Операция — await _transport.SendAsync(sequence, cancellationToken)
665 finally
667   Вызывает _sendSemaphore.Release()
```

<a id="sym-12893"></a>

## AttachRecvBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 672 · method

```
AttachRecvBuffer(int channelId, ComputeBuffer recvBuffer)
```

AST · строки 672–694

```
674 Вызывает _logger.LogDebug("Attaching recv buffer {Id}", channelId)
675 Под блокировкой — lock (_lockObject)
677   Если _complete
679     Выбрасывает исключение — throw new InvalidOperationException($"Cannot attach new buffer to channel {channelId} after socket is closed");
681   Если _recvBuffers.ContainsKey(channelId)
683     Выбрасывает исключение — throw new InvalidOperationException($"Buffer is already attached to channel {channelId}");
686   Вызывает _recvBuffers.Add(channelId, new RecvBuffer(recvBuffer.CreateWriter()))
689   Если _recvTask is { Task: null }
691     Вызывает _recvTask.Start()
```

<a id="sym-12894"></a>

## DetachRecvBufferAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 697 · method

```
DetachRecvBufferAsync(int id, CancellationToken cancellationToken)
```

AST · строки 697–734

```
699 Вызывает _logger.LogDebug("Detaching recv buffer {Id}", id)
702 Объявляет — RecvBuffer? recvBuffer;
703 Под блокировкой — lock (_lockObject)
705   Если !_recvBuffers.TryGetValue(id, out recvBuffer)
707     Вызывает _logger.LogDebug("Buffer {Id} has already been detached", id)
708     Завершает вызов без значения
710   Вызывает recvBuffer.AddRef()
714 Операция — await recvBuffer.Semaphore.WaitAsync(cancellationToken)
715 Защищённый блок — try
717   Вызывает recvBuffer._writer?.Dispose()
718   Записывает в recvBuffer._writer значение null
720 finally
722   Вызывает recvBuffer.Semaphore.Release()
723   Вызывает recvBuffer.Release()
727 Под блокировкой — lock (_lockObject)
729   Если _recvBuffers.Remove(id, out recvBuffer)
731     Вызывает recvBuffer.Release()
```

<a id="sym-12895"></a>

## DetachAllBuffersAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 736 · method

```
DetachAllBuffersAsync(bool recvBuffers, bool sendBuffers, CancellationToken cancellationToken)
```

AST · строки 736–763

```
738 Объявляет — int[] recvChannelIds;
739 Объявляет — int[] sendChannelIds;
740 Под блокировкой — lock (_lockObject)
742   Записывает в _complete значение true
743   Записывает в recvChannelIds значение [.. _recvBuffers.Keys]
744   Записывает в sendChannelIds значение [.. _sendBuffers.Keys]
747 Объявляет — List<Task> tasks = [];
748 Если recvBuffers
750   Перебор — foreach (int recvChannelId in recvChannelIds)
752     Вызывает tasks.Add(DetachRecvBufferAsync(recvChannelId, cancellationToken))
755 Если sendBuffers
757   Перебор — foreach (int sendChannelId in sendChannelIds)
759     Вызывает tasks.Add(DetachSendBufferAsync(sendChannelId, cancellationToken))
762 Операция — await Task.WhenAll(tasks).WaitAsync(cancellationToken)
```

<a id="sym-12896"></a>

## AttachSendBuffer

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 766 · method

```
AttachSendBuffer(int channelId, ComputeBuffer sendBuffer)
```

AST · строки 766–780

```
768 Вызывает _logger.LogDebug("Attaching send buffer {Id}", channelId)
769 Под блокировкой — lock (_lockObject)
771   Если _sendBuffers.ContainsKey(channelId)
773     Выбрасывает исключение — throw new InvalidOperationException($"Buffer is already attached to channel {channelId}");
776   Объявляет — ComputeBufferReader sendBufferReader = sendBuffer.CreateReader();
777   Объявляет — SendBuffer sendBufferInfo = new(sendBufferReader, (buffer, ctx) => SendFromBufferAsync(channelId, buffer, ctx));
778   Вызывает _sendBuffers.Add(channelId, sendBufferInfo)
```

<a id="sym-12897"></a>

## DetachSendBufferAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 783 · method

```
DetachSendBufferAsync(int channelId, CancellationToken cancellationToken)
```

AST · строки 783–853

```
785 Объявляет — SendBuffer? sendBuffer = null;
786 Защищённый блок — try
789   Под блокировкой — lock (_lockObject)
791     Если !_sendBuffers.TryGetValue(channelId, out sendBuffer)
793       Вызывает _logger.LogWarning("No buffer is attached to channel {ChannelId}", channelId)
794       Завершает вызов без значения
796     Вызывает sendBuffer.AddRef()
800   Объявляет — TimeSpan timeout = TimeSpan.FromSeconds(10);
801   Защищённый блок — try
803     Операция — await sendBuffer.Task.StopAsync(cancellationToken).WaitAsync(timeout, cancellationToken)
805     Обработчик исключения — catch (OperationCanceledException)
807       Выбрасывает исключение — throw;
809     Обработчик исключения — catch (TimeoutException ex)
811       Вызывает _logger.LogInformation(ex, "Send task did not terminate gracefully in {Timeout} ms. Tearing down socket buffers...", timeout.TotalMilliseconds)
813     Обработчик исключения — catch (Exception ex)
815       Вызывает _logger.LogError(ex, "Exception while stopping send buffer task: {Message}", ex.Message)
819   Операция — await sendBuffer.Semaphore.WaitAsync(cancellationToken)
820   Защищённый блок — try
822     Вызывает sendBuffer._reader?.Dispose()
823     Записывает в sendBuffer._reader значение null
825   finally
827     Вызывает sendBuffer.Semaphore.Release()
830 finally
832   Вызывает sendBuffer?.Release()
836 Защищённый блок — try
838   Операция — await sendBuffer.Task.DisposeAsync()
840   Обработчик исключения — catch (Exception ex)
842     Вызывает _logger.LogError(ex, "Exception disposing send buffer task: {Message}", ex.Message)
846 Под блокировкой — lock (_lockObject)
848   Если _sendBuffers.Remove(channelId, out sendBuffer)
850     Вызывает sendBuffer.Release()
```

<a id="sym-12898"></a>

## SendFromBufferAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeSocket.cs, строка 855 · method

```
SendFromBufferAsync(int channelId, SendBuffer sendBuffer, CancellationToken cancellationToken)
```

AST · строки 855–887

```
857 Защищённый блок — try
859   Объявляет — ComputeBufferReader reader = sendBuffer._reader!;
860   Цикл с условием — while (!cancellationToken.IsCancellationRequested)
862     Объявляет — ReadOnlyMemory<byte> memory = reader.GetReadBuffer();
863     Если memory.Length > 0 && !_isClosing
865       Операция — await SendAsync(channelId, memory, cancellationToken)
866       Вызывает reader.AdvanceReadPosition(memory.Length)
868     Если reader.IsComplete
870       Операция — await MarkCompleteAsync(channelId, cancellationToken)
871       Выходит из ближайшего цикла или switch — break;
873     Операция — await reader.WaitToReadAsync(1, cancellationToken)
876   Обработчик исключения — catch (OperationCanceledException ex)
878     Вызывает _logger.LogDebug(ex, "Background send task cancelled for channel {ChannelId}", channelId)
880   Обработчик исключения — catch (Exception ex)
882     Если !_isClosing
884       Вызывает _logger.LogInformation(ex, "Exception in background send: {Message}", ex.Message)
```

<a id="sym-12899"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeTransport.cs, строка 21 · method

```
SendAsync(ReadOnlySequence<byte> buffer, CancellationToken cancellationToken)
```

Явное объявление · строки 21–21

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12900"></a>

## RecvAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeTransport.cs, строка 28 · method

```
RecvAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

Явное объявление · строки 28–28

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12901"></a>

## MarkCompleteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeTransport.cs, строка 34 · method

```
MarkCompleteAsync(CancellationToken cancellationToken)
```

Явное объявление · строки 34–34

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12902"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeTransport.cs, строка 37 · method

```
DisposeAsync()
```

Явное объявление · строки 37–37

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12903"></a>

## RecvFullAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeTransport.cs, строка 44 · method

```
RecvFullAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 44–56

```
46 Объявляет — int read = 0;
47 Цикл с условием — while (read < buffer.Length)
49   Объявляет — int partialRead = await RecvAsync(buffer.Slice(read, buffer.Length - read), cancellationToken);
50   Если partialRead == 0
52     Выбрасывает исключение — throw new EndOfStreamException();
54   Обновляет read операцией += с partialRead
```

<a id="sym-12904"></a>

## RecvOptionalAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeTransport.cs, строка 63 · method

```
RecvOptionalAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 63–82

```
65 Защищённый блок — try
67   Объявляет — int read = await RecvAsync(buffer, cancellationToken);
68   Если read == 0
70     Возвращает false
72   Если read < buffer.Length
74     Операция — await RecvFullAsync(buffer.Slice(read), cancellationToken)
76   Возвращает true
78   Обработчик исключения — catch (EndOfStreamException)
80     Возвращает false
```

<a id="sym-12905"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ComputeTransport.cs, строка 89 · method

```
SendAsync(ReadOnlyMemory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 89–90

```
90 Результат выражения — SendAsync(new ReadOnlySequence<byte>(buffer), cancellationToken)
```

<a id="sym-12906"></a>

## ExternalIpResolverException

Source/Programs/Shared/EpicGames.Horde/Compute/ExternalIpResolver.cs, строка 18 · method

```
ExternalIpResolverException(string? message)
```

Границы Ctags · строки 18–20

```
19 Пустое тело функции.
```

<a id="sym-12907"></a>

## ExternalIpResolverException

Source/Programs/Shared/EpicGames.Horde/Compute/ExternalIpResolver.cs, строка 23 · method

```
ExternalIpResolverException(string? message, Exception? innerException)
```

Границы Ctags · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-12908"></a>

## ExternalIpResolver

Source/Programs/Shared/EpicGames.Horde/Compute/ExternalIpResolver.cs, строка 48 · method

```
ExternalIpResolver(HttpClient httpClient)
```

Границы Ctags · строки 48–51

```
50 Записывает в _httpClient значение httpClient
```

<a id="sym-12909"></a>

## GetExternalIpAddressAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ExternalIpResolver.cs, строка 59 · method

```
GetExternalIpAddressAsync(CancellationToken cancellationToken = default)
```

AST · строки 59–82

```
61 Если _resolvedIp != null
63   Возвращает _resolvedIp
66 Объявляет — ExternalIpResolverException? lastException = null;
67 Перебор — foreach (string lookupUrl in _ipLookupUrls)
69   Объявляет — Uri url = new(lookupUrl);
70   Защищённый блок — try
72     Записывает в _resolvedIp значение await GetExternalIpAddressAsync(url, cancellationToken)
73     Возвращает _resolvedIp
75     Обработчик исключения — catch (ExternalIpResolverException e)
77       Записывает в lastException значение e
81 Выбрасывает исключение — throw new ExternalIpResolverException("Exhausted list of all IP resolvers", lastException);
```

<a id="sym-12910"></a>

## GetExternalIpAddressAsync

Source/Programs/Shared/EpicGames.Horde/Compute/ExternalIpResolver.cs, строка 84 · method

```
GetExternalIpAddressAsync(Uri url, CancellationToken cancellationToken = default)
```

AST · строки 84–99

```
86 Объявляет — HttpResponseMessage res = await _httpClient.GetAsync(url, cancellationToken);
87 Если !res.IsSuccessStatusCode
89   Выбрасывает исключение — throw new ExternalIpResolverException($"Non-successful response code: {res.StatusCode}");
92 Объявляет — string content = await res.Content.ReadAsStringAsync(cancellationToken);
93 Если !IPAddress.TryParse(content, out IPAddress? ipAddress)
95   Выбрасывает исключение — throw new ExternalIpResolverException($"Failed parsing HTTP body as an IP address: {content}");
98 Возвращает ipAddress
```

<a id="sym-12911"></a>

## DeclareResourceNeedsAsync

Source/Programs/Shared/EpicGames.Horde/Compute/IComputeClient.cs, строка 47 · method

```
DeclareResourceNeedsAsync(ClusterId clusterId, string pool, Dictionary<string, int> resourceNeeds, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Declare resource needs for current client
Helps inform the server about current demand.
Can be called as often as necessary to keep needs up-to-date.
</summary>
<param name="clusterId">Cluster to execute the request</param>
<param name="pool">Which pool this applies to</param>
<param name="resourceNeeds">Properties with a target amount of each, such as CPU or RAM</param>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-12912"></a>

## AllocateUbaCacheServerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/IComputeClient.cs, строка 54 · method

```
AllocateUbaCacheServerAsync(ClusterId clusterId, CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Allocate a session for the UBA cache associated with the given cluster
</summary>
<param name="clusterId">Cluster to execute the request</param>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-12913"></a>

## TryAssignWorkerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/IComputeClient.cs, строка 63 · method

```
TryAssignWorkerAsync(this IComputeClient computeClient, ClusterId clusterId, Requirements? requirements, string? requestId, ConnectionMode? connectionPreference, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 63–67

```
65 Объявляет — ConnectionMetadataRequest cmr = new() { ModePreference = connectionPreference };
66 Возвращает computeClient.TryAssignWorkerAsync(clusterId, requirements, requestId, cmr, null, logger, cancellationToken)
```

<a id="sym-12914"></a>

## TryAssignWorkerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/IComputeClient.cs, строка 71 · method

```
TryAssignWorkerAsync(this IComputeClient computeClient, ClusterId clusterId, Requirements? requirements, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 71–74

```
73 Возвращает computeClient.TryAssignWorkerAsync(clusterId, requirements, null, null, logger, cancellationToken)
```

<a id="sym-12915"></a>

## TryAssignWorkerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/IComputeClient.cs, строка 78 · method

```
TryAssignWorkerAsync(this IComputeClient computeClient, ClusterId clusterId, Requirements? requirements, string? requestId, ILogger logger, CancellationToken cancellationToken = default)
```

AST · строки 78–81

```
80 Возвращает computeClient.TryAssignWorkerAsync(clusterId, requirements, requestId, null, logger, cancellationToken)
```

<a id="sym-12916"></a>

## ComputeClientException

Source/Programs/Shared/EpicGames.Horde/Compute/IComputeClient.cs, строка 90 · method

```
ComputeClientException(string? message)
```

Границы Ctags · строки 90–92

```
91 Пустое тело функции.
```

<a id="sym-12917"></a>

## CloseAsync

Source/Programs/Shared/EpicGames.Horde/Compute/IComputeLease.cs, строка 65 · method

```
CloseAsync(CancellationToken cancellationToken = default)
```

Комментарий исходника

```
<summary>
Relinquish the lease gracefully
</summary>
<param name="cancellationToken">Cancellation token for the operation</param>
```

<a id="sym-12918"></a>

## CreateEvent

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 25 · method

```
CreateEvent(SECURITY_ATTRIBUTES lpEventAttributes, bool bManualReset, bool bInitialState, string? lpName)
```

Явное объявление · строки 25–25

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-12919"></a>

## OpenEvent

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 28 · method

```
OpenEvent(uint dwDesiredAccess, bool bInheritHandle, string lpName)
```

Явное объявление · строки 28–28

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-12920"></a>

## ResetEvent

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 31 · method

```
ResetEvent(SafeWaitHandle hEvent)
```

Явное объявление · строки 31–31

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-12921"></a>

## SetEvent

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 34 · method

```
SetEvent(SafeWaitHandle hEvent)
```

Явное объявление · строки 34–34

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-12922"></a>

## GetCurrentProcess

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 42 · method

```
GetCurrentProcess()
```

Явное объявление · строки 42–42

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-12923"></a>

## DuplicateHandle

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 46 · method

```
DuplicateHandle(IntPtr hSourceProcessHandle, IntPtr hSourceHandle, IntPtr hTargetProcessHandle, out IntPtr lpTargetHandle, uint dwDesiredAccess, [MarshalAs(UnmanagedType.Bool)] bool bInheritHandle, uint dwOptions)
```

Явное объявление · строки 46–46

```
Объявлен внешний метод C#. Управляемого тела в этом объявлении нет.
```

<a id="sym-12924"></a>

## EventHandle

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 50 · method

```
EventHandle(SafeWaitHandle handle)
```

Границы Ctags · строки 50–53

```
52 Записывает в SafeWaitHandle значение handle
```

<a id="sym-12925"></a>

## CreateNew

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 55 · method

```
CreateNew(string? name, EventResetMode resetMode, bool initialState, HandleInheritability handleInheritability)
```

AST · строки 55–67

```
57 Объявляет — Native.SECURITY_ATTRIBUTES securityAttributes = new();
58 Записывает в securityAttributes.nLength значение Marshal.SizeOf(securityAttributes)
59 Записывает в securityAttributes.bInheritHandle значение (handleInheritability == HandleInheritability.Inheritable) ? 1 : 0
61 Объявляет — SafeWaitHandle handle = CreateEvent(securityAttributes, resetMode == EventResetMode.ManualReset, initialState, name);
62 Если handle.IsInvalid
64   Выбрасывает исключение — throw new Win32Exception();
66 Возвращает new EventHandle(handle)
```

<a id="sym-12926"></a>

## EventHandle

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 69 · method

```
EventHandle(IntPtr handle, bool ownsHandle)
```

Границы Ctags · строки 69–72

```
71 Записывает в SafeWaitHandle значение new SafeWaitHandle(handle, ownsHandle)
```

<a id="sym-12927"></a>

## OpenExisting

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 74 · method

```
OpenExisting(string name)
```

AST · строки 74–82

```
76 Объявляет — SafeWaitHandle handle = OpenEvent(SYNCHRONIZE | EVENT_MODIFY_STATE, true, name);
77 Если handle.IsInvalid
79   Выбрасывает исключение — throw new Win32Exception();
81 Возвращает new EventHandle(handle)
```

<a id="sym-12928"></a>

## Set

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 84 · method

```
Set()
```

AST · строки 84–84

```
84 Результат выражения — SetEvent(SafeWaitHandle)
```

<a id="sym-12929"></a>

## Reset

Source/Programs/Shared/EpicGames.Horde/Compute/Native.cs, строка 86 · method

```
Reset()
```

AST · строки 86–86

```
86 Результат выражения — ResetEvent(SafeWaitHandle)
```

<a id="sym-12930"></a>

## RequestIdAllocator

Source/Programs/Shared/EpicGames.Horde/Compute/RequestIdAllocator.cs, строка 24 · method

```
RequestIdAllocator()
```

Границы Ctags · строки 24–27

```
26 Записывает в _allocatorId значение GenerateAllocatorId(8)
```

<a id="sym-12931"></a>

## StartBatch

Source/Programs/Shared/EpicGames.Horde/Compute/RequestIdAllocator.cs, строка 33 · method

```
StartBatch()
```

AST · строки 33–40

```
35 Под блокировкой — lock (_lock)
37   Вызывает _pendingIds.AddRange(_batchIds)
38   Вызывает _batchIds.Clear()
```

<a id="sym-12932"></a>

## AllocateId

Source/Programs/Shared/EpicGames.Horde/Compute/RequestIdAllocator.cs, строка 46 · method

```
AllocateId()
```

AST · строки 46–64

```
48 Под блокировкой — lock (_lock)
50   Объявляет — string? reqId;
51   Если _pendingIds.Count > 0
53     Записывает в reqId значение _pendingIds[0]
54     Вызывает _pendingIds.RemoveAt(0)
57   Иначе
58     Записывает в reqId значение $"{_allocatorId}-{_requestCounter++}"
61   Вызывает _batchIds.Add(reqId)
62   Возвращает reqId
```

<a id="sym-12933"></a>

## MarkAccepted

Source/Programs/Shared/EpicGames.Horde/Compute/RequestIdAllocator.cs, строка 70 · method

```
MarkAccepted(string reqId)
```

AST · строки 70–76

```
72 Под блокировкой — lock (_lock)
74   Вызывает _batchIds.Remove(reqId)
```

<a id="sym-12934"></a>

## GenerateAllocatorId

Source/Programs/Shared/EpicGames.Horde/Compute/RequestIdAllocator.cs, строка 78 · method

```
GenerateAllocatorId(int length)
```

AST · строки 78–88

```
80 Объявляет — const string Chars = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789";
81 Возвращает String.Create(length, Chars, (span, c) => { for (int i = 0; i < span.Length; i++) { span[i] = c[RandomNumberGenerator.GetInt32(c.Length)]; } })
```

<a id="sym-12935"></a>

## Requirements

Source/Programs/Shared/EpicGames.Horde/Compute/Requirements.cs, строка 44 · method

```
Requirements()
```

Границы Ctags · строки 44–46

```
45 Пустое тело функции.
```

<a id="sym-12936"></a>

## ToString

Source/Programs/Shared/EpicGames.Horde/Compute/Requirements.cs, строка 58 · method

```
ToString()
```

AST · строки 58–78

```
60 Объявляет — List<string> list = [];
61 Если Pool != null
63   Вызывает list.Add($"Pool:{Pool}")
65 Если Condition != null
67   Вызывает list.Add($"\"{Condition}\"")
69 Перебор — foreach ((string name, ResourceRequirements allocation) in Resources)
71   Вызывает list.Add($"{name}: {allocation.Min}-{allocation.Max}")
73 Если Exclusive
75   Вызывает list.Add("Exclusive")
77 Возвращает String.Join(", ", list)
```

<a id="sym-12937"></a>

## AesTransport

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/AesTransport.cs, строка 46 · method

```
AesTransport(ComputeTransport inner, ReadOnlySpan<byte> key, bool leaveInnerOpen = false, int readBufferSize = 256 * 1024)
```

Границы Ctags · строки 46–58

```
48 Записывает в _inner значение inner
49 Записывает в _leaveInnerOpen значение leaveInnerOpen
50 Записывает в _remainingData значение new MemoryStream(readBufferSize)
52 Если key.Length != KeyLength
54   Выбрасывает исключение — throw new ArgumentException("Key must be 32 bytes", nameof(key));
57 Записывает в _aes значение new AesGcm(key.ToArray(), TagSize)
```

<a id="sym-12938"></a>

## CreateKey

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/AesTransport.cs, строка 64 · method

```
CreateKey()
```

AST · строки 64–64

```
64 Результат выражения — RandomNumberGenerator.GetBytes(KeyLength)
```

<a id="sym-12939"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/AesTransport.cs, строка 67 · method

```
SendAsync(ReadOnlySequence<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 67–95

```
69 Операция — await _sendSemaphore.WaitAsync(cancellationToken)
70 Защищённый блок — try
72   Объявляет — int bufferLength = (int)buffer.Length;
75   Объявляет — int messageSize = HeaderLength + bufferLength + TagSize;
76   Объявляет — byte[] message = new byte[messageSize];
77   Вызывает BitConverter.TryWriteBytes(message.AsSpan(0, BufferLength), bufferLength)
78   Вызывает RandomNumberGenerator.Fill(message.AsSpan(BufferLength, NonceLength))
81   Объявляет — byte[] plaintext = buffer.ToArray();
83   Вызывает _aes.Encrypt( message.AsSpan(BufferLength, NonceLength), plaintext, message.AsSpan(HeaderLength, bufferLength), message.AsSpan(HeaderLength + bufferLength, TagSize))
89   Операция — await _inner.SendAsync(message, cancellationToken)
91 finally
93   Вызывает _sendSemaphore.Release()
```

<a id="sym-12940"></a>

## RecvAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/AesTransport.cs, строка 98 · method

```
RecvAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 98–165

```
100 Операция — await _recvSemaphore.WaitAsync(cancellationToken)
101 Защищённый блок — try
104   Если _remainingData.Length > 0
106     Объявляет — int bytesToCopyFromPrev = Math.Min((int)(_remainingData.Length - _remainingData.Position), buffer.Length);
107     Вызывает _remainingData.Read(buffer.Span[..bytesToCopyFromPrev])
110     Если _remainingData.Position >= _remainingData.Length
112       Вызывает _remainingData.SetLength(0)
115     Возвращает bytesToCopyFromPrev
118   Объявляет — byte[] headerData = new byte[HeaderLength];
119   Операция — await _inner.RecvFullAsync(headerData, cancellationToken)
120   Объявляет — int bufferLength = BitConverter.ToInt32(headerData.AsSpan(0, BufferLength));
122   Объявляет — const int MaxMessageSize = 100 * 1024 * 1024;
123   Если bufferLength is <= 0 or > MaxMessageSize
125     Выбрасывает исключение — throw new InvalidDataException($"Invalid or too large frame length: {bufferLength}");
129   Объявляет — byte[] encryptedBuffer = new byte[bufferLength + TagSize];
130   Операция — await _inner.RecvFullAsync(encryptedBuffer, cancellationToken)
133   Объявляет — byte[] plaintext = new byte[bufferLength];
134   Защищённый блок — try
136     Вызывает _aes.Decrypt( headerData.AsSpan(BufferLength, NonceLength), encryptedBuffer.AsSpan(0, bufferLength), encryptedBuffer.AsSpan(bufferLength, TagSize), plaintext)
142     Обработчик исключения — catch (CryptographicException)
144       Выбрасывает исключение — throw new InvalidDataException("Decryption failed - data may be corrupted or tampered with");
148   Объявляет — int bytesToCopy = Math.Min(plaintext.Length, buffer.Length);
149   Вызывает plaintext.AsSpan(0, bytesToCopy).CopyTo(buffer.Span)
152   Если bytesToCopy < bufferLength
154     Вызывает _remainingData.SetLength(0)
155     Вызывает _remainingData.Write(plaintext.AsSpan(bytesToCopy, bufferLength - bytesToCopy))
156     Записывает в _remainingData.Position значение 0
159   Возвращает bytesToCopy
161 finally
163   Вызывает _recvSemaphore.Release()
```

<a id="sym-12941"></a>

## MarkCompleteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/AesTransport.cs, строка 168 · method

```
MarkCompleteAsync(CancellationToken cancellationToken)
```

AST · строки 168–171

```
170 Возвращает _inner.MarkCompleteAsync(cancellationToken)
```

<a id="sym-12942"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/AesTransport.cs, строка 174 · method

```
DisposeAsync()
```

AST · строки 174–188

```
176 Если !_disposed
178   Записывает в _disposed значение true
179   Вызывает _aes.Dispose()
180   Вызывает _sendSemaphore.Dispose()
181   Вызывает _recvSemaphore.Dispose()
183   Если !_leaveInnerOpen
185     Операция — await _inner.DisposeAsync()
```

<a id="sym-12943"></a>

## IdleTimeoutTransport

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/IdleTimeoutTransport.cs, строка 32 · method

```
IdleTimeoutTransport(ComputeTransport inner, TimeSpan? noDataTimeout = null)
```

Границы Ctags · строки 32–37

```
34 Записывает в _inner значение inner
35 Записывает в NoDataTimeout значение noDataTimeout ?? NoDataTimeout
36 Записывает в _lastPingTicks значение Stopwatch.GetTimestamp()
```

<a id="sym-12944"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/IdleTimeoutTransport.cs, строка 40 · method

```
DisposeAsync()
```

AST · строки 40–44

```
42 Вызывает GC.SuppressFinalize(this)
43 Возвращает ValueTask.CompletedTask
```

<a id="sym-12945"></a>

## RecvAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/IdleTimeoutTransport.cs, строка 52 · method

```
RecvAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 52–60

```
54 Объявляет — int result = await _inner.RecvAsync(buffer, cancellationToken);
55 Если result > 0
57   Вызывает Interlocked.Exchange(ref _lastPingTicks, Stopwatch.GetTimestamp())
59 Возвращает result
```

<a id="sym-12946"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/IdleTimeoutTransport.cs, строка 63 · method

```
SendAsync(ReadOnlySequence<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 63–67

```
65 Операция — await _inner.SendAsync(buffer, cancellationToken)
66 Вызывает Interlocked.Exchange(ref _lastPingTicks, Stopwatch.GetTimestamp())
```

<a id="sym-12947"></a>

## MarkCompleteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/IdleTimeoutTransport.cs, строка 70 · method

```
MarkCompleteAsync(CancellationToken cancellationToken)
```

AST · строки 70–73

```
72 Возвращает _inner.MarkCompleteAsync(cancellationToken)
```

<a id="sym-12948"></a>

## StartWatchdogTimerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/IdleTimeoutTransport.cs, строка 81 · method

```
StartWatchdogTimerAsync(CancellationTokenSource cts, ILogger logger, CancellationToken cancellationToken)
```

AST · строки 81–94

```
83 Цикл с условием — while (!cancellationToken.IsCancellationRequested)
85   Объявляет — TimeSpan remainingTime = NoDataTimeout - TimeSinceActivity;
86   Если remainingTime < TimeSpan.Zero
88     Вызывает logger.LogWarning("Terminating compute transport due to timeout ({Timeout} ms with last tick at {Time})", (int)NoDataTimeout.TotalMilliseconds, DateTime.UtcNow - TimeSinceActivity)
89     Операция — await cts.CancelAsync()
90     Выходит из ближайшего цикла или switch — break;
92   Операция — await Task.Delay(remainingTime + TimeSpan.FromSeconds(0.2), cancellationToken)
```

<a id="sym-12949"></a>

## PipeTransport

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/PipeTransport.cs, строка 31 · method

```
PipeTransport(PipeReader reader, PipeWriter writer)
```

Границы Ctags · строки 31–35

```
33 Записывает в _reader значение reader
34 Записывает в _writer значение writer
```

<a id="sym-12950"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/PipeTransport.cs, строка 38 · method

```
DisposeAsync()
```

AST · строки 38–42

```
40 Вызывает GC.SuppressFinalize(this)
41 Возвращает ValueTask.CompletedTask
```

<a id="sym-12951"></a>

## RecvAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/PipeTransport.cs, строка 45 · method

```
RecvAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 45–85

```
47 Объявляет — int sizeRead = 0;
48 Цикл с условием — while (sizeRead < buffer.Length)
51   Если _readBuffer.Length == 0
53     Если _readEnd != null
55       Вызывает _reader.AdvanceTo(_readEnd.Value)
56       Записывает в _readEnd значение null
59     Объявляет — ReadResult result;
60     Если sizeRead == 0
62       Записывает в result значение await _reader.ReadAsync(cancellationToken)
64     Иначе
64       Если !_reader.TryRead(out result) || result.IsCompleted
66         Возвращает sizeRead
69     Записывает в _readBuffer значение result.Buffer
70     Записывает в _readEnd значение _readBuffer.End
74   Объявляет — int copySize = Math.Min(buffer.Length, _readBuffer.First.Length);
75   Если copySize > 0
77     Вызывает _readBuffer.First.Slice(0, copySize).CopyTo(buffer)
78     Записывает в buffer значение buffer.Slice(copySize)
79     Записывает в _readBuffer значение _readBuffer.Slice(copySize)
80     Обновляет sizeRead операцией += с copySize
83 Обновляет Position операцией += с sizeRead
84 Возвращает sizeRead
```

<a id="sym-12952"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/PipeTransport.cs, строка 88 · method

```
SendAsync(ReadOnlySequence<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 88–95

```
90 Перебор — foreach (ReadOnlyMemory<byte> memory in buffer)
92   Операция — await _writer.WriteAsync(memory, cancellationToken)
93   Обновляет Position операцией += с memory.Length
```

<a id="sym-12953"></a>

## MarkCompleteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/PipeTransport.cs, строка 98 · method

```
MarkCompleteAsync(CancellationToken cancellationToken)
```

AST · строки 98–101

```
100 Операция — await _writer.CompleteAsync()
```

<a id="sym-12954"></a>

## StreamTransport

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/StreamTransport.cs, строка 25 · method

```
StreamTransport(Stream stream, bool leaveOpen = false)
```

Границы Ctags · строки 25–29

```
27 Записывает в _stream значение stream
28 Записывает в _leaveOpen значение leaveOpen
```

<a id="sym-12955"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/StreamTransport.cs, строка 32 · method

```
DisposeAsync()
```

AST · строки 32–39

```
34 Если !_leaveOpen
36   Операция — await _stream.DisposeAsync()
38 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-12956"></a>

## RecvAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/StreamTransport.cs, строка 42 · method

```
RecvAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 42–47

```
44 Объявляет — int length = await _stream.ReadAsync(buffer, cancellationToken);
45 Обновляет Position операцией += с length
46 Возвращает length
```

<a id="sym-12957"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/StreamTransport.cs, строка 50 · method

```
SendAsync(ReadOnlySequence<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 50–57

```
52 Перебор — foreach (ReadOnlyMemory<byte> memory in buffer)
54   Операция — await _stream.WriteAsync(memory, cancellationToken)
55   Обновляет Position операцией += с memory.Length
```

<a id="sym-12958"></a>

## TcpSslTransport

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 31 · method

```
TcpSslTransport(Socket socket, byte[] certData, bool isServer)
```

Границы Ctags · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-12959"></a>

## TcpSslTransport

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 41 · method

```
TcpSslTransport(Socket socket, X509Certificate2 cert, bool isServer)
```

Границы Ctags · строки 41–48

```
43 Записывает в _socket значение socket
44 Записывает в _cert значение cert
45 Записывает в _isServer значение isServer
46 Записывает в _networkStream значение new NetworkStream(socket)
47 Записывает в _sslStream значение new SslStream(_networkStream, false)
```

<a id="sym-12960"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 51 · method

```
DisposeAsync()
```

AST · строки 51–56

```
53 Вызывает _networkStream.Dispose()
54 Вызывает _sslStream.Dispose()
55 Возвращает ValueTask.CompletedTask
```

<a id="sym-12961"></a>

## AuthenticateAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 61 · method

```
AuthenticateAsync(CancellationToken cancellationToken)
```

AST · строки 61–71

```
63 Если _isServer
65   Операция — await AuthenticateAsServerAsync(cancellationToken)
68 Иначе
69   Операция — await AuthenticateAsClientAsync()
```

<a id="sym-12962"></a>

## AuthenticateAsClientAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 73 · method

```
AuthenticateAsClientAsync()
```

AST · строки 73–85

```
75 Объявляет — SslClientAuthenticationOptions options = new() { TargetHost = "horde", // Since cert is self-signed and not CA-based, this is ignored ClientCertificates = [_cert], CertificateRevocationCheckMode = X509RevocationMode.Offline, EncryptionPolicy = EncryptionPolicy.RequireEncryption, RemoteCertificateValidationCallback = ValidateCert };
84 Операция — await _sslStream.AuthenticateAsClientAsync(options)
```

<a id="sym-12963"></a>

## AuthenticateAsServerAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 87 · method

```
AuthenticateAsServerAsync(CancellationToken cancellationToken)
```

AST · строки 87–98

```
89 Объявляет — SslServerAuthenticationOptions opt = new() { EncryptionPolicy = EncryptionPolicy.RequireEncryption, ServerCertificate = _cert, AllowRenegotiation = false, ClientCertificateRequired = true, RemoteCertificateValidationCallback = ValidateCert, };
97 Операция — await _sslStream.AuthenticateAsServerAsync(opt, cancellationToken)
```

<a id="sym-12964"></a>

## ValidateCert

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 108 · method

```
ValidateCert(object sender, X509Certificate? certificate, X509Chain? chain, SslPolicyErrors sslPolicyErrors)
```

AST · строки 108–111

```
110 Возвращает certificate != null && certificate.GetCertHashString() == _cert.GetCertHashString()
```

<a id="sym-12965"></a>

## RecvAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 114 · method

```
RecvAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 114–117

```
116 Возвращает await _sslStream.ReadAsync(buffer, cancellationToken)
```

<a id="sym-12966"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 120 · method

```
SendAsync(ReadOnlySequence<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 120–127

```
122 Перебор — foreach (ReadOnlyMemory<byte> memory in buffer)
124   Операция — await _sslStream.WriteAsync(memory, cancellationToken)
126 Операция — await _sslStream.FlushAsync(cancellationToken)
```

<a id="sym-12967"></a>

## MarkCompleteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 130 · method

```
MarkCompleteAsync(CancellationToken cancelationToken)
```

AST · строки 130–134

```
132 Вызывает _socket.Shutdown(SocketShutdown.Both)
133 Возвращает new ValueTask()
```

<a id="sym-12968"></a>

## GenerateCert

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpSslTransport.cs, строка 140 · method

```
GenerateCert(Encryption encryption)
```

AST · строки 140–165

```
142 Объявляет — X509Certificate2 cert;
143 Объявляет — DateTimeOffset notBefore = DateTimeOffset.UtcNow - TimeSpan.FromSeconds(10);
144 Объявляет — DateTimeOffset notAfter = DateTimeOffset.UtcNow.AddHours(24);
145 Объявляет — string subjectName = "cn=horde";
147 Если encryption == Encryption.Ssl
149   Объявляет — using RSA rsa = RSA.Create(2048);
150   Объявляет — CertificateRequest req = new(subjectName, rsa, HashAlgorithmName.SHA256, RSASignaturePadding.Pkcs1);
151   Записывает в cert значение req.CreateSelfSigned(notBefore, notAfter)
153 Иначе
153   Если encryption == Encryption.SslEcdsaP256
155     Объявляет — using ECDsa ecdsa = ECDsa.Create(ECCurve.NamedCurves.nistP256);
156     Объявляет — CertificateRequest req = new(subjectName, ecdsa, HashAlgorithmName.SHA256);
157     Записывает в cert значение req.CreateSelfSigned(notBefore, notAfter)
160   Иначе
161     Выбрасывает исключение — throw new ArgumentException($"Cannot generate certificate for encryption {encryption}", nameof(encryption));
164 Возвращает cert.Export(X509ContentType.Pkcs12)
```

<a id="sym-12969"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpTransport.cs, строка 29 · method

```
DisposeAsync()
```

AST · строки 29–32

```
31 Возвращает ValueTask.CompletedTask
```

<a id="sym-12970"></a>

## RecvAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpTransport.cs, строка 35 · method

```
RecvAsync(Memory<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 35–48

```
37 Объявляет — int read;
38 Защищённый блок — try
40   Записывает в read значение await _socket.ReceiveAsync(buffer, SocketFlags.None, cancellationToken)
42   Обработчик исключения — catch (SocketException ex) when (ex.SocketErrorCode == SocketError.Shutdown)
44     Записывает в read значение 0
46 Обновляет Position операцией += с read
47 Возвращает read
```

<a id="sym-12971"></a>

## SendAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpTransport.cs, строка 51 · method

```
SendAsync(ReadOnlySequence<byte> buffer, CancellationToken cancellationToken)
```

AST · строки 51–60

```
53 Объявляет — int offset = 0;
54 Перебор — foreach (ReadOnlyMemory<byte> memory in buffer)
56   Записывает в _socket.NoDelay значение (offset + memory.Length == buffer.Length)
57   Операция — await _socket.SendMessageAsync(memory, SocketFlags.None, cancellationToken)
58   Обновляет Position операцией += с memory.Length
```

<a id="sym-12972"></a>

## MarkCompleteAsync

Source/Programs/Shared/EpicGames.Horde/Compute/Transports/TcpTransport.cs, строка 63 · method

```
MarkCompleteAsync(CancellationToken cancelationToken)
```

AST · строки 63–67

```
65 Вызывает _socket.Shutdown(SocketShutdown.Both)
66 Возвращает new ValueTask()
```

<a id="sym-12973"></a>

## UbaCrypto

Source/Programs/Shared/EpicGames.Horde/Compute/UbaCrypto.cs, строка 27 · method

```
UbaCrypto(byte[] key)
```

Границы Ctags · строки 27–42

```
29 Если key is not { Length: 16 }
31   Выбрасывает исключение — throw new ArgumentException("Key must be exactly 16 bytes");
34 Записывает в _aes значение new ThreadLocal<Aes>(() => { Aes aes = Aes.Create(); aes.Key = key; aes.Mode = CipherMode.CBC; aes.Padding = PaddingMode.None; return aes; })
```

<a id="sym-12974"></a>

## Transform

Source/Programs/Shared/EpicGames.Horde/Compute/UbaCrypto.cs, строка 71 · method

```
Transform(byte[] src, bool encrypt)
```

AST · строки 71–122

```
73 Если src.Length == 0
75   Возвращает []
79 Объявляет — byte[] buf = (byte[])src.Clone();
80 Объявляет — int size = buf.Length;
83 Если size < AesBlockSize
85   Объявляет — byte len = (byte)size;
86   Цикл — for (int i = 0; i < size; ++i)
88     Обновляет buf[i] операцией ^= с len
90   Возвращает buf
93 Объявляет — int aligned = size / AesBlockSize * AesBlockSize;
94 Объявляет — int overflow = size - aligned;
97 Если overflow > 0 && encrypt
99   Цикл — for (int i = 0; i < overflow; ++i)
101     Обновляет buf[aligned + i] операцией ^= с buf[i]
106 Объявляет — Aes aes = _aes.Value!;
107 Объявляет — byte[] clonedId = (byte[])s_fixedIvLe.Clone();
108 Объявляет — using ICryptoTransform tr = encrypt ? aes.CreateEncryptor(aes.Key, clonedId) : aes.CreateDecryptor(aes.Key, clonedId);
109 Объявляет — byte[] prefix = tr.TransformFinalBlock(buf, 0, aligned);
110 Вызывает Buffer.BlockCopy(prefix, 0, buf, 0, aligned)
113 Если overflow > 0 && !encrypt
115   Цикл — for (int i = 0; i < overflow; ++i)
117     Обновляет buf[aligned + i] операцией ^= с buf[i]
121 Возвращает buf
```

<a id="sym-12975"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/UbaCrypto.cs, строка 125 · method

```
Dispose()
```

AST · строки 125–129

```
127 Вызывает Dispose(true)
128 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-12976"></a>

## Dispose

Source/Programs/Shared/EpicGames.Horde/Compute/UbaCrypto.cs, строка 134 · method

```
Dispose(bool disposing)
```

AST · строки 134–144

```
136 Если !_disposed
138   Если disposing
140     Вызывает _aes.Dispose()
142   Записывает в _disposed значение true
```

<a id="sym-12977"></a>

## DeviceId

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceId.cs, строка 18 · method

```
DeviceId(StringId Id)
```

AST · строки 18–35

```
23 Инициализирует — : this(new StringId(id))
24 Пустое тело функции.
```

<a id="sym-12978"></a>

## CreateDevicePlatformResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 54 · method

```
CreateDevicePlatformResponse(string id)
```

Границы Ctags · строки 54–57

```
56 Записывает в Id значение id
```

<a id="sym-12979"></a>

## GetDevicePlatformResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 94 · method

```
GetDevicePlatformResponse(string id, string name, string[] modelIds)
```

Границы Ctags · строки 94–99

```
96 Записывает в Id значение id
97 Записывает в Name значение name
98 Записывает в ModelIds значение modelIds
```

<a id="sym-12980"></a>

## CreateDevicePoolResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 154 · method

```
CreateDevicePoolResponse(string id)
```

Границы Ctags · строки 154–157

```
156 Записывает в Id значение id
```

<a id="sym-12981"></a>

## GetDevicePoolResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 188 · method

```
GetDevicePoolResponse(string id, string name, DevicePoolType poolType, bool writeAccess)
```

Границы Ctags · строки 188–194

```
190 Записывает в Id значение id
191 Записывает в Name значение name
192 Записывает в PoolType значение poolType
193 Записывает в WriteAccess значение writeAccess
```

<a id="sym-12982"></a>

## CreateDeviceResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 258 · method

```
CreateDeviceResponse(string id)
```

Границы Ctags · строки 258–261

```
260 Записывает в Id значение id
```

<a id="sym-12983"></a>

## GetDeviceResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 393 · method

```
GetDeviceResponse(string id, string platformId, string poolId, string name, bool enabled, string? address, string? modelId, string? modifiedByUser, string? notes, DateTime? problemTime, DateTime? maintenanceTime, List<GetDeviceUtilizationResponse>? utilization, string? checkedOutByUserId = null, DateTime? checkOutTime = null, DateTime? checkOutExpirationTime = null, bool? cleanRequired = null, DateTime? cleanStartTime = null, DateTime? cleanFinishTime = null, List<string>? tags = null)
```

Границы Ctags · строки 393–414

```
395 Записывает в Id значение id
396 Записывает в Name значение name
397 Записывает в PlatformId значение platformId
398 Записывает в PoolId значение poolId
399 Записывает в Enabled значение enabled
400 Записывает в Address значение address
401 Записывает в ModelId значение modelId
402 Записывает в ModifiedByUser значение modifiedByUser
403 Записывает в Notes значение notes
404 Записывает в ProblemTime значение problemTime
405 Записывает в MaintenanceTime значение maintenanceTime
406 Записывает в Utilization значение utilization
407 Записывает в CheckedOutByUserId значение checkedOutByUserId
408 Записывает в CheckOutTime значение checkOutTime
409 Записывает в CheckOutExpirationTime значение checkOutExpirationTime
410 Записывает в CleanRequired значение cleanRequired
411 Записывает в CleanStartTime значение cleanStartTime
412 Записывает в CleanFinishTime значение cleanFinishTime
413 Записывает в Tags значение tags
```

<a id="sym-12984"></a>

## GetDuplicateEntries

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 534 · method

```
GetDuplicateEntries()
```

AST · строки 534–556

```
536 Объявляет — List<List<string>?> tagSets = [RequiredTags, PreferredTags, UndesiredTags, BlockedTags];
537 Объявляет — HashSet<string> seenTags = [];
538 Объявляет — HashSet<string> duplicateTags = [];
540 Перебор — foreach (List<string>? set in tagSets)
542   Если set == null
544     Переходит к следующей итерации — continue;
546   Перебор — foreach (string tag in set)
548     Если !seenTags.Add(tag)
550       Вызывает duplicateTags.Add(tag)
555 Возвращает duplicateTags
```

<a id="sym-12985"></a>

## GetDeviceTelemetryResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 763 · method

```
GetDeviceTelemetryResponse(string deviceId, List<GetTelemetryInfoResponse> telemetry)
```

Границы Ctags · строки 763–767

```
765 Записывает в DeviceId значение deviceId
766 Записывает в Telemetry значение telemetry
```

<a id="sym-12986"></a>

## GetDevicePoolReservationTelemetryResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 808 · method

```
GetDevicePoolReservationTelemetryResponse(string deviceId, string? jobId, string? stepId, string? jobName, string? stepName)
```

Границы Ctags · строки 808–815

```
810 Записывает в DeviceId значение deviceId
811 Записывает в JobId значение jobId
812 Записывает в StepId значение stepId
813 Записывает в JobName значение jobName
814 Записывает в StepName значение stepName
```

<a id="sym-12987"></a>

## GetDevicePlatformTelemetryResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 856 · method

```
GetDevicePlatformTelemetryResponse(string platformId, List<string>? available, List<string>? maintenance, List<string>? problem, List<string>? disabled, Dictionary<string, List<GetDevicePoolReservationTelemetryResponse>>? reserved)
```

Границы Ctags · строки 856–880

```
858 Записывает в PlatformId значение platformId
859 Если available != null && available.Count > 0
861   Записывает в Available значение available
863 Если maintenance != null && maintenance.Count > 0
865   Записывает в Maintenance значение maintenance
867 Если problem != null && problem.Count > 0
869   Записывает в Problem значение problem
871 Если disabled != null && disabled.Count > 0
873   Записывает в Disabled значение disabled
876 Если reserved != null && reserved.Count > 0
878   Записывает в Reserved значение reserved
```

<a id="sym-12988"></a>

## GetDevicePoolTelemetryResponse

Source/Programs/Shared/EpicGames.Horde/Devices/DeviceMessages.cs, строка 901 · method

```
GetDevicePoolTelemetryResponse(DateTime createTimeUtc, Dictionary<string, List<GetDevicePlatformTelemetryResponse>> telemetry)
```

Границы Ctags · строки 901–905

```
903 Записывает в CreateTimeUtc значение createTimeUtc
904 Записывает в Telemetry значение telemetry
```

<a id="sym-12989"></a>

## DevicePlatformId

Source/Programs/Shared/EpicGames.Horde/Devices/DevicePlatformId.cs, строка 18 · method

```
DevicePlatformId(StringId Id)
```

AST · строки 18–35

```
23 Инициализирует — : this(new StringId(id))
24 Пустое тело функции.
```

<a id="sym-12990"></a>

## DevicePoolId

Source/Programs/Shared/EpicGames.Horde/Devices/DevicePoolId.cs, строка 18 · method

```
DevicePoolId(StringId Id)
```

AST · строки 18–35

```
23 Инициализирует — : this(new StringId(id))
24 Пустое тело функции.
```

<a id="sym-12991"></a>

## Read

Source/Programs/Shared/EpicGames.Horde/HordeApiVersion.cs, строка 62 · method

```
Read(ref Utf8JsonReader reader, Type typeToConvert, JsonSerializerOptions options)
```

AST · строки 62–65

```
64 Возвращает (HordeApiVersion)reader.GetInt32()
```

<a id="sym-12992"></a>

## Write

Source/Programs/Shared/EpicGames.Horde/HordeApiVersion.cs, строка 68 · method

```
Write(Utf8JsonWriter writer, HordeApiVersion value, JsonSerializerOptions options)
```

AST · строки 68–71

```
70 Вызывает writer.WriteNumberValue((int)value)
```

<a id="sym-12993"></a>

## HordeClient

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 77 · method

```
HordeClient(Uri serverUrl, BundleCache bundleCache, IOptionsSnapshot<HordeOptions> hordeOptions, ILoggerFactory loggerFactory)
```

Границы Ctags · строки 77–89

```
79 Записывает в _serverUrl значение serverUrl
80 Записывает в _bundleCache значение bundleCache
81 Записывает в _hordeOptions значение hordeOptions.Value
82 Записывает в _loggerFactory значение loggerFactory
83 Записывает в _logger значение _loggerFactory.CreateLogger<HordeClient>()
85 Записывает в Artifacts значение new HttpArtifactCollection(this)
86 Записывает в Projects значение new HttpProjectCollection(this)
87 Записывает в Secrets значение new HttpSecretCollection(this)
88 Записывает в Tools значение new HttpToolCollection(this)
```

<a id="sym-12994"></a>

## DisposeAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 92 · method

```
DisposeAsync()
```

AST · строки 92–103

```
94 Вызывает _serverComputeClient?.Dispose()
96 Если _grpcChannel != null
98   Операция — await _grpcChannel.DisposeAsync()
99   Записывает в _grpcChannel значение null
102 Вызывает GC.SuppressFinalize(this)
```

<a id="sym-12995"></a>

## NotifyAuthStateChanged

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 108 · method

```
NotifyAuthStateChanged()
```

AST · строки 108–111

```
110 Вызывает OnAccessTokenStateChanged?.Invoke()
```

<a id="sym-12996"></a>

## LoginAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 114 · method

```
LoginAsync(bool interactive, CancellationToken cancellationToken)
```

Явное объявление · строки 114–114

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12997"></a>

## HasValidAccessToken

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 117 · method

```
HasValidAccessToken()
```

Явное объявление · строки 117–117

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12998"></a>

## GetAccessTokenAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 120 · method

```
GetAccessTokenAsync(bool interactive, CancellationToken cancellationToken)
```

Явное объявление · строки 120–120

```
Объявлен абстрактный метод C#. Реализацию определяет конкретный производный тип.
```

<a id="sym-12999"></a>

## CreateGrpcChannelAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 123 · method

```
CreateGrpcChannelAsync(CancellationToken cancellationToken)
```

AST · строки 123–127

```
125 Обновляет _grpcChannel операцией ??= с BackgroundTask.StartNew(ctx => CreateGrpcChannelInternalAsync(ctx))
126 Возвращает await _grpcChannel.WaitAsync(cancellationToken)
```

<a id="sym-13000"></a>

## CreateGrpcChannelInternalAsync

Source/Programs/Shared/EpicGames.Horde/HordeClient.cs, строка 129 · method

```
CreateGrpcChannelInternalAsync(CancellationToken cancellationToken)
```

AST · строки 129–194

```
131 Объявляет — Uri serverUri = ServerUrl;
132 Объявляет — bool useInsecureConnection = serverUri.Scheme.Equals("http", StringComparison.Ordinal);
136 Если useInsecureConnection
138   Вызывает _logger.LogInformation("Querying server {BaseUrl} for rpc port", serverUri)
139   Объявляет — using HttpClient httpClient = CreateUnauthenticatedHttpClient();
140   Вызывает httpClient.DefaultRequestHeaders.Add("Accept", "application/json")
141   Записывает в httpClient.Timeout значение TimeSpan.FromSeconds(210)
142   Объявляет — using HttpResponseMessage response = await httpClient.GetAsync(new Uri(serverUri, "api/v1/server/ports"), cancellationToken);
143   Объявляет — GetPortsResponse? ports = await response.Content.ReadFromJsonAsync<GetPortsResponse>(HordeHttpClient.JsonSerializerOptions, cancellationToken);
144   Если ports is { UnencryptedHttp2: not null } && ports.UnencryptedHttp2.Value != 0
146     Объявляет — UriBuilder builder = new(serverUri);
147     Записывает в builder.Port значение ports.UnencryptedHttp2.Value
148     Записывает в serverUri значение builder.Uri
152 Операция — #pragma warning disable CA2000 // Dispose objects before losing scope
153 Объявляет — SocketsHttpHandler httpHandler = new();
154 Операция — #pragma warning restore CA2000 // Dispose objects before losing scope
157 Объявляет — GrpcChannelOptions channelOptions = new();
158 Записывает в channelOptions.MaxReceiveMessageSize значение 1024 * 1024 * 1024
159 Записывает в channelOptions.MaxSendMessageSize значение 1024 * 1024 * 1024
160 Записывает в channelOptions.LoggerFactory значение _loggerFactory
161 Записывает в channelOptions.HttpHandler значение httpHandler
162 Записывает в channelOptions.DisposeHttpClient значение true
163 Записывает в channelOptions.ServiceConfig значение new ServiceConfig()
164 Вызывает channelOptions.ServiceConfig.MethodConfigs.Add(new MethodConfig { Names = { MethodName.Default }, RetryPolicy = new Grpc.Net.Client.Configuration.RetryPolicy { MaxAttempts = 3, InitialBackoff = TimeSpan.FromSeconds(1), MaxBackoff = TimeSpan.FromSeconds(10), BackoffMultiplier = 2.0, RetryableStatusCodes = { StatusCode.Unavailable }, } })
178 Объявляет — string? bearerToken = await GetAccessTokenAsync(_hordeOptions.AllowAuthPrompt, cancellationToken);
179 Если !String.IsNullOrEmpty(bearerToken)
181   Объявляет — CallCredentials callCredentials = CallCredentials.FromInterceptor((context, metadata) => { metadata.Add("Authorization", $"Bearer {bearerToken}"); return Task.CompletedTask; });
187   Записывает в channelOptions.Credentials значение ChannelCredentials.Create(useInsecureConnection ? ChannelCredentials.Insecure : ChannelCredentials.SecureSsl, callCredentials)
188   Записывает в channelOptions.UnsafeUseInsecureChannelCallCredentials значение useInsecureConnection
192 Вызывает _logger.LogInformation("gRPC channel connecting to {BaseUrl} ...", serverUri)
193 Возвращает GrpcChannel.ForAddress(serverUri, channelOptions)
```

