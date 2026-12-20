# AudioEffectCapture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioEffect](type-AudioEffect.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioEffectCapture.xml)

Предоставляет доступ к аудиосэмплам с аудиошины в режиме реального времени, позволяя использовать их как данные.

Копирует все аудиокадры, также известные как «сэмплы» или «аудиосэмплы», из подключенной аудиошины во внутренний кольцевой буфер. Этот эффект не изменяет звук. Может использоваться для хранения аудиоданных в реальном времени для воспроизведения и для создания визуализаций звука в реальном времени, например, осциллографа.
Код приложения должен получать эти аудиокадры из этого кольцевого буфера с помощью `get_buffer` и обрабатывать их по мере необходимости, например, для захвата данных из [AudioStreamMicrophone](type-AudioStreamMicrophone.md), реализации эффектов, определяемых приложением, или для передачи звука по сети. При захвате аудиоданных с микрофона формат сэмплов будет стереофоническим 32-битным PCM с плавающей запятой.
В отличие от [AudioEffectRecord](type-AudioEffectRecord.md), этот эффект возвращает только необработанные аудиосэмплы, а не кодирует их в [AudioStream](type-AudioStream.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio buses](../manual/tutorials/audio/audio_buses.html)

## Методы

<a id="entry-12517c0e7cc7b6"></a>

### `can_get_buffer(frames: int) → bool`

[audio_effect_capture.cpp, строка 36](../source/servers/0eb32284a74f8e.html#f0)

Модификаторы `const`

Возвращает `true`, если во внутреннем кольцевом буфере доступно для чтения не менее `frames` сэмплов.

<a id="entry-47498ea48eaa17"></a>

### `clear_buffer() → void`

[audio_effect_capture.cpp, строка 60](../source/servers/0eb32284a74f8e.html#f2)

Очищает внутренний кольцевой буфер.
**Примечание:** Вызов этого во время захвата может привести к потере сэмплов, что приведет к хлопкам при воспроизведении.

<a id="entry-d4f129cc57d24b"></a>

### `get_buffer(frames: int) → PackedVector2Array`

[audio_effect_capture.cpp, строка 40](../source/servers/0eb32284a74f8e.html#f1)

Получает следующие `frames` сэмплов из внутреннего кольцевого буфера.
Возвращает [PackedVector2Array](type-PackedVector2Array.md), содержащий ровно `frames` сэмплов, если они доступны, или пустой [PackedVector2Array](type-PackedVector2Array.md), если данных недостаточно.
Отсчеты представляют собой знаковые PCM с плавающей запятой в диапазоне от `-1` до `1`. Вам потребуется масштабировать их, если вы хотите использовать их как 8- или 16-битные целочисленные отсчеты. (`v = 0x7fff * samples[0].x`)

<a id="entry-756f236a84360c"></a>

### `get_buffer_length_frames() → int`

[audio_effect_capture.cpp, строка 113](../source/servers/0eb32284a74f8e.html#f9)

Модификаторы `const`

Возвращает общий размер внутреннего кольцевого буфера в сэмплах.

<a id="entry-689e827591121f"></a>

### `get_discarded_frames() → int`

[audio_effect_capture.cpp, строка 109](../source/servers/0eb32284a74f8e.html#f8)

Модификаторы `const`

Возвращает количество сэмплов, отброшенных с аудиошины из-за переполнения буфера.

<a id="entry-c6be87634e7e86"></a>

### `get_frames_available() → int`

[audio_effect_capture.cpp, строка 104](../source/servers/0eb32284a74f8e.html#f7)

Модификаторы `const`

Возвращает количество сэмплов, доступных для чтения с помощью метода `get_buffer`.

<a id="entry-a07a5175dcddd8"></a>

### `get_pushed_frames() → int`

[audio_effect_capture.cpp, строка 118](../source/servers/0eb32284a74f8e.html#f10)

Модификаторы `const`

Возвращает количество сэмплов, записанных с аудиошины.

## Свойства

<a id="entry-fef673ce7ce7d8"></a>

### `buffer_length`

Тип `float` · Запись `set_buffer_length` · Чтение `get_buffer_length` · По умолчанию `0.1`

Длина внутреннего кольцевого буфера в секундах. Большие значения позволяют хранить данные дольше, но требуют больше памяти. Значение может варьироваться от 0,01 до 10.
**Примечание:** Установка длины буфера не окажет никакого эффекта, если он уже инициализирован.

## Дополнительные методы в дампе Windows

<a id="entry-f6cd020411db47"></a>

### `set_buffer_length(buffer_length_seconds: float) → void`

[audio_effect_capture.cpp, строка 96](../source/servers/0eb32284a74f8e.html#f5)

Записывает значение свойства `buffer_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-98458dd3ae0ea9"></a>

### `get_buffer_length() → float`

[audio_effect_capture.cpp, строка 100](../source/servers/0eb32284a74f8e.html#f6)

Возвращает значение свойства `buffer_length`. Ограничения и смысл значения приведены в описании свойства выше.

## Реализация в исходниках

- [servers/audio/effects/audio_effect_capture.cpp](../source/servers/0eb32284a74f8e.html)
