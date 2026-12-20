# AudioStreamPolyphonic

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStream](type-AudioStream.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AudioStreamPolyphonic.xml)

AudioStream, который позволяет пользователю воспроизводить пользовательские потоки в любое время из кода, одновременно используя один проигрыватель.

AudioStream, который позволяет пользователю воспроизводить пользовательские потоки в любое время из кода, одновременно используя один проигрыватель.
Управление воспроизведением осуществляется через экземпляр [AudioStreamPlaybackPolyphonic](type-AudioStreamPlaybackPolyphonic.md), установленный внутри проигрывателя, который можно получить с помощью методов `AudioStreamPlayer.get_stream_playback`, `AudioStreamPlayer2D.get_stream_playback` или `AudioStreamPlayer3D.get_stream_playback`. Получение экземпляра воспроизведения допустимо только после того, как свойство `stream` установлено как [AudioStreamPolyphonic](type-AudioStreamPolyphonic.md) в этих проигрывателях.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Audio streams](../manual/tutorials/audio/audio_streams.html)

## Свойства

<a id="entry-fa1c59638539d9"></a>

### `polyphony`

Тип `int` · Запись `set_polyphony` · Чтение `get_polyphony` · По умолчанию `32`

Максимальное количество одновременных потоков, которые можно воспроизводить.

## Дополнительные методы в дампе Windows

<a id="entry-f34e212a82cb2a"></a>

### `set_polyphony(voices: int) → void`

[audio_stream_polyphonic.cpp, строка 55](../source/scene/100cb6d6386089.html#f3)

Записывает значение свойства `polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-bc27345d9179e8"></a>

### `get_polyphony() → int`

[audio_stream_polyphonic.cpp, строка 59](../source/scene/100cb6d6386089.html#f4)

Возвращает значение свойства `polyphony`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/audio_stream_polyphonic.cpp](../source/scene/100cb6d6386089.html)
- [scene/resources/audio_stream_polyphonic.h](../source/scene/1ecaf8e0dece38.html)
