# StreamPeer

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/StreamPeer.xml)

Абстрактный базовый класс для взаимодействия с потоками.

StreamPeer — абстрактный базовый класс, в основном используемый для потоковых протоколов (таких как TCP). Он предоставляет API для отправки и получения данных через потоки в виде необработанных данных или строк.
**Примечание:** При экспорте в Android обязательно включите разрешение `INTERNET` в предустановке экспорта Android перед экспортом проекта или использованием развертывания в один клик. В противном случае сетевое взаимодействие любого рода будет заблокировано Android.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-26d4ca2067f32a"></a>

### `get_8() → int`

[stream_peer.cpp, строка 246](../source/core/d3345991b1f1dd.html#f21)

Получает знаковый байт из потока.

<a id="entry-760f88baf280d7"></a>

### `get_16() → int`

[stream_peer.cpp, строка 264](../source/core/d3345991b1f1dd.html#f23)

Получает из потока знаковое 16-битное значение.

<a id="entry-98c850cafaa7ab"></a>

### `get_32() → int`

[stream_peer.cpp, строка 288](../source/core/d3345991b1f1dd.html#f25)

Получает из потока знаковое 32-битное значение.

<a id="entry-be2af62ff3149f"></a>

### `get_64() → int`

[stream_peer.cpp, строка 312](../source/core/d3345991b1f1dd.html#f27)

Получает из потока знаковое 64-битное значение.

<a id="entry-e4ce58dd032ddd"></a>

### `get_available_bytes() → int`

Модификаторы `const`

Возвращает количество байтов, доступных этому [StreamPeer](type-StreamPeer.md).

<a id="entry-8e633b764e6db8"></a>

### `get_data(bytes: int) → Array`

Возвращает фрагмент данных с полученными байтами в виде массива [Array](type-Array.md), содержащего два элемента: константу `Error` и массив [PackedByteArray](type-PackedByteArray.md). `bytes` — количество байтов, которые необходимо получить. Если байтов недостаточно, функция будет блокироваться до тех пор, пока не будет получено необходимое количество.

<a id="entry-d5b660d909d2b4"></a>

### `get_double() → float`

[stream_peer.cpp, строка 348](../source/core/d3345991b1f1dd.html#f30)

Получает из потока число с плавающей точкой двойной точности.

<a id="entry-9ef0fe004fac9a"></a>

### `get_float() → float`

[stream_peer.cpp, строка 336](../source/core/d3345991b1f1dd.html#f29)

Получает из потока число с плавающей точкой одинарной точности.

<a id="entry-7d2c43c8fc7f75"></a>

### `get_half() → float`

[stream_peer.cpp, строка 324](../source/core/d3345991b1f1dd.html#f28)

Получает из потока число с плавающей точкой половинной точности.

<a id="entry-bf18a9ec48c986"></a>

### `get_partial_data(bytes: int) → Array`

Возвращает фрагмент данных с полученными байтами в виде массива [Array](type-Array.md), содержащего два элемента: константу `Error` и массив [PackedByteArray](type-PackedByteArray.md). `bytes` — количество байтов, которые необходимо получить. Если байтов недостаточно, функция вернет фактическое количество полученных байтов.

<a id="entry-6d057268eff047"></a>

### `get_string(bytes: int = -1) → String`

[stream_peer.cpp, строка 360](../source/core/d3345991b1f1dd.html#f31)

Получает строку ASCII с длиной байта `bytes` из потока. Если `bytes` отрицательный (по умолчанию), длина будет считана из потока с использованием обратного процесса `put_string`.

<a id="entry-36bcdb12061729"></a>

### `get_u8() → int`

[stream_peer.cpp, строка 240](../source/core/d3345991b1f1dd.html#f20)

Получает беззнаковый байт из потока.

<a id="entry-297989bc0ecc14"></a>

### `get_u16() → int`

[stream_peer.cpp, строка 252](../source/core/d3345991b1f1dd.html#f22)

Получает из потока беззнаковое 16-битное значение.

<a id="entry-4fa9eb0f6cebc6"></a>

### `get_u32() → int`

[stream_peer.cpp, строка 276](../source/core/d3345991b1f1dd.html#f24)

Получает из потока беззнаковое 32-битное значение.

<a id="entry-f54e859b293cba"></a>

### `get_u64() → int`

[stream_peer.cpp, строка 300](../source/core/d3345991b1f1dd.html#f26)

Получает беззнаковое 64-битное значение из потока.

<a id="entry-ed2081b0ac3390"></a>

### `get_utf8_string(bytes: int = -1) → String`

[stream_peer.cpp, строка 375](../source/core/d3345991b1f1dd.html#f32)

Получает строку UTF-8 с длиной байта `bytes` из потока (это декодирует строку, отправленную как UTF-8). Если `bytes` отрицательный (по умолчанию), длина будет считана из потока с использованием обратного процесса `put_utf8_string`.

<a id="entry-f2959bd84845fd"></a>

### `get_var(allow_objects: bool = false) → Variant`

[stream_peer.cpp, строка 390](../source/core/d3345991b1f1dd.html#f33)

Получает Variant из потока. Если `allow_objects` равен `true`, декодирование объектов разрешено.
Внутренне это использует тот же механизм декодирования, что и метод `@GlobalScope.bytes_to_var`.
**Предупреждение:** Десериализованные объекты могут содержать код, который выполняется. Не используйте эту опцию, если сериализованный объект поступает из ненадежных источников, чтобы избежать потенциальных угроз безопасности, таких как удаленное выполнение кода.

<a id="entry-9ca63a829c02be"></a>

### `put_8(value: int) → void`

[stream_peer.cpp, строка 124](../source/core/d3345991b1f1dd.html#f7)

Помещает в поток знаковый байт.

<a id="entry-8dab2fb4ab0671"></a>

### `put_16(value: int) → void`

[stream_peer.cpp, строка 137](../source/core/d3345991b1f1dd.html#f9)

Помещает в поток знаковое 16-битное значение.

<a id="entry-dae0665ba22f3c"></a>

### `put_32(value: int) → void`

[stream_peer.cpp, строка 155](../source/core/d3345991b1f1dd.html#f11)

Помещает в поток 32-битное значение со знаком.

<a id="entry-26c4c84d2af142"></a>

### `put_64(value: int) → void`

[stream_peer.cpp, строка 173](../source/core/d3345991b1f1dd.html#f13)

Помещает в поток знаковое 64-битное значение.

<a id="entry-c7f65d296d8387"></a>

### `put_data(data: PackedByteArray) → int`

Перечисление результата `Error`

Отправляет часть данных через соединение, блокируя при необходимости, пока данные не будут отправлены. Эта функция возвращает код `Error`.

<a id="entry-47c4f1f6668007"></a>

### `put_double(value: float) → void`

[stream_peer.cpp, строка 206](../source/core/d3345991b1f1dd.html#f16)

Помещает в поток число с плавающей точкой двойной точности.

<a id="entry-a154378565ed1a"></a>

### `put_float(value: float) → void`

[stream_peer.cpp, строка 194](../source/core/d3345991b1f1dd.html#f15)

Помещает в поток число с плавающей точкой одинарной точности.

<a id="entry-00fefa4811bcec"></a>

### `put_half(value: float) → void`

[stream_peer.cpp, строка 182](../source/core/d3345991b1f1dd.html#f14)

Помещает в поток число с плавающей точкой половинной точности.

<a id="entry-1d7407c4edc610"></a>

### `put_partial_data(data: PackedByteArray) → Array`

Отправляет часть данных через соединение. Если все данные не могут быть отправлены сразу, будет отправлена только часть. Эта функция возвращает два значения: код `Error` и целое число, описывающее, сколько данных было фактически отправлено.

<a id="entry-20ed1c19f4f6ed"></a>

### `put_string(value: String) → void`

[stream_peer.cpp, строка 218](../source/core/d3345991b1f1dd.html#f17)

Помещает в поток строку ASCII с нулевым завершением, к которой добавляется 32-битное беззнаковое целое число, представляющее ее размер.
**Примечание:** Чтобы поместить строку ASCII без добавления ее размера, можно использовать `put_data`:



```gdscript
put_data("Hello world".to_ascii_buffer())
```




```csharp
PutData("Hello World".ToAsciiBuffer());
```

<a id="entry-d18279b435cc8b"></a>

### `put_u8(value: int) → void`

[stream_peer.cpp, строка 120](../source/core/d3345991b1f1dd.html#f6)

Помещает в поток беззнаковый байт.

<a id="entry-6d23a8ace697af"></a>

### `put_u16(value: int) → void`

[stream_peer.cpp, строка 128](../source/core/d3345991b1f1dd.html#f8)

Помещает в поток беззнаковое 16-битное значение.

<a id="entry-840110f52c4d23"></a>

### `put_u32(value: int) → void`

[stream_peer.cpp, строка 146](../source/core/d3345991b1f1dd.html#f10)

Помещает в поток беззнаковое 32-битное значение.

<a id="entry-36430e24996e3c"></a>

### `put_u64(value: int) → void`

[stream_peer.cpp, строка 164](../source/core/d3345991b1f1dd.html#f12)

Помещает в поток беззнаковое 64-битное значение.

<a id="entry-41430f07aef202"></a>

### `put_utf8_string(value: String) → void`

[stream_peer.cpp, строка 224](../source/core/d3345991b1f1dd.html#f18)

Помещает в поток строку UTF-8 с нулевым завершением, к которой добавляется 32-битное беззнаковое целое число, представляющее ее размер.
**Примечание:** Чтобы поместить строку UTF-8 без добавления ее размера, можно использовать `put_data`:



```gdscript
put_data("Hello world".to_utf8_buffer())
```




```csharp
PutData("Hello World".ToUtf8Buffer());
```

<a id="entry-3454f250157308"></a>

### `put_var(value: Variant, full_objects: bool = false) → void`

[stream_peer.cpp, строка 230](../source/core/d3345991b1f1dd.html#f19)

Помещает Variant в поток. Если `full_objects` равен `true`, кодирование объектов разрешено (и потенциально может включать код).
Внутри это использует тот же механизм кодирования, что и метод `@GlobalScope.var_to_bytes`.

## Свойства

<a id="entry-2693d4c61a3758"></a>

### `big_endian`

Тип `bool` · Запись `set_big_endian` · Чтение `is_big_endian_enabled` · По умолчанию `false`

Если `true`, этот [StreamPeer](type-StreamPeer.md) будет использовать формат big-endian для кодирования и декодирования.

## Дополнительные методы в дампе Windows

<a id="entry-74f14193b3a248"></a>

### `set_big_endian(enable: bool) → void`

[stream_peer.cpp, строка 112](../source/core/d3345991b1f1dd.html#f4)

Записывает значение свойства `big_endian`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f53422295b26e2"></a>

### `is_big_endian_enabled() → bool`

[stream_peer.cpp, строка 116](../source/core/d3345991b1f1dd.html#f5)

Возвращает значение свойства `big_endian`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [core/io/stream_peer.cpp](../source/core/d3345991b1f1dd.html)
