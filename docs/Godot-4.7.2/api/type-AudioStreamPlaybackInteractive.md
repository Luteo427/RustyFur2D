# AudioStreamPlaybackInteractive

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [AudioStreamPlayback](type-AudioStreamPlayback.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/modules/interactive_music/doc_classes/AudioStreamPlaybackInteractive.xml)

Компонент воспроизведения [AudioStreamInteractive](type-AudioStreamInteractive.md).

Компонент воспроизведения [AudioStreamInteractive](type-AudioStreamInteractive.md). Содержит функции для изменения текущего воспроизводимого клипа.

core · Создание экземпляра через ClassDB отключено · Объект со счётчиком ссылок

## Методы

<a id="entry-26854c6e4779f4"></a>

### `get_current_clip_index() → int`

[audio_stream_interactive.cpp, строка 1023](../source/modules/6747400e3058b6.html#f49)

Модификаторы `const`

Верните индекс текущего воспроизводимого клипа. Вы можете использовать это, чтобы получить имя текущего воспроизводимого клипа с помощью `AudioStreamInteractive.get_clip_name`.
**Пример:** Получите имя текущего воспроизводимого клипа из узла [AudioStreamPlayer](type-AudioStreamPlayer.md).



```gdscript
var playing_clip_name = stream.get_clip_name(get_stream_playback().get_current_clip_index())
```

<a id="entry-1b5368b413a25a"></a>

### `switch_to_clip(clip_index: int) → void`

[audio_stream_interactive.cpp, строка 1019](../source/modules/6747400e3058b6.html#f48)

Переключиться на клип (по индексу).

<a id="entry-8feb5a19dc488a"></a>

### `switch_to_clip_by_name(clip_name: StringName) → void`

[audio_stream_interactive.cpp, строка 979](../source/modules/6747400e3058b6.html#f45)

Переключиться на клип (по названию).

## Реализация в исходниках

- [modules/interactive_music/audio_stream_interactive.cpp](../source/modules/6747400e3058b6.html)
