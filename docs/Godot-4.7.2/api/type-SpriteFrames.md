# SpriteFrames

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/SpriteFrames.xml)

Библиотека кадров спрайтов для AnimatedSprite2D и AnimatedSprite3D.

Библиотека кадров спрайтов для узла [AnimatedSprite2D](type-AnimatedSprite2D.md) или [AnimatedSprite3D](type-AnimatedSprite3D.md). Содержит кадры и данные анимации для воспроизведения.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-8d2ee9f8799985"></a>

### `add_animation(anim: StringName) → void`

[sprite_frames.cpp, строка 100](../source/scene/b03f1b69cc1bbe.html#f6)

Добавляет новую анимацию `anim` в библиотеку.

<a id="entry-f04699696979f6"></a>

### `add_frame(anim: StringName, texture: Texture2D, duration: float = 1.0, at_position: int = -1) → void`

[sprite_frames.cpp, строка 36](../source/scene/b03f1b69cc1bbe.html#f0)

Добавляет кадр к анимации `anim`. Если `at_position` равен `-1`, кадр будет добавлен в конец анимации. `duration` указывает относительную длительность, подробности см. в `get_frame_duration`.

<a id="entry-03fc51e9d99c30"></a>

### `clear(anim: StringName) → void`

[sprite_frames.cpp, строка 86](../source/scene/b03f1b69cc1bbe.html#f4)

Удаляет все кадры из анимации `anim`.

<a id="entry-0dd0c7b353368c"></a>

### `clear_all() → void`

[sprite_frames.cpp, строка 95](../source/scene/b03f1b69cc1bbe.html#f5)

Удаляет все анимации. Будет создана пустая анимация `default`.

<a id="entry-0a709edb0f05af"></a>

### `duplicate_animation(anim_from: StringName, anim_to: StringName) → void`

[sprite_frames.cpp, строка 110](../source/scene/b03f1b69cc1bbe.html#f8)

Дублирует анимацию `anim_from` в новую анимацию с именем `anim_to`. Не выполняется, если `anim_to` уже существует или если `anim_from` не существует.

<a id="entry-1d48e58bbcd8a7"></a>

### `get_animation_loop(anim: StringName) → bool`

[sprite_frames.cpp, строка 162](../source/scene/b03f1b69cc1bbe.html#f16)

Модификаторы `const`

Возвращает `true`, если `get_animation_loop_mode(anim) == LOOP_LINEAR`. В противном случае возвращает `false`.

**deprecated** Вместо этого используйте `get_animation_loop_mode`.

<a id="entry-16fa7b45c27d6f"></a>

### `get_animation_loop_mode(anim: StringName) → int`

[sprite_frames.cpp, строка 173](../source/scene/b03f1b69cc1bbe.html#f18)

Модификаторы `const`

Перечисление результата `SpriteFrames.LoopMode`

Возвращает режим цикла для анимации `anim`.

<a id="entry-1cf3ed9f092ad8"></a>

### `get_animation_names() → PackedStringArray`

[sprite_frames.cpp, строка 135](../source/scene/b03f1b69cc1bbe.html#f12)

Модификаторы `const`

Возвращает массив, содержащий имена, связанные с каждой анимацией. Значения располагаются в алфавитном порядке.

<a id="entry-7d05106238d924"></a>

### `get_animation_speed(anim: StringName) → float`

[sprite_frames.cpp, строка 151](../source/scene/b03f1b69cc1bbe.html#f14)

Модификаторы `const`

Возвращает скорость в кадрах в секунду для анимации `anim`.

<a id="entry-6af5d46249d331"></a>

### `get_frame_count(anim: StringName) → int`

[sprite_frames.cpp, строка 70](../source/scene/b03f1b69cc1bbe.html#f2)

Модификаторы `const`

Возвращает количество кадров для анимации `anim`.

<a id="entry-8eeec9362bcdb3"></a>

### `get_frame_duration(anim: StringName, idx: int) → float`

[sprite_frames.h, строка 105](../source/scene/48548210afb0c5.html#f1)

Модификаторы `const`

Возвращает относительную длительность кадра `idx` в анимации `anim` (по умолчанию `1.0`). Например, кадр с длительностью `2.0` отображается в два раза дольше кадра с длительностью `1.0`. Вы можете рассчитать абсолютную длительность (в секундах) кадра, используя следующую формулу:


```
absolute_duration = relative_duration / (animation_fps * abs(playing_speed))
```


В этом примере `playing_speed` относится либо к `AnimatedSprite2D.get_playing_speed`, либо к `AnimatedSprite3D.get_playing_speed`.

<a id="entry-f8111d22b273db"></a>

### `get_frame_texture(anim: StringName, idx: int) → Texture2D`

[sprite_frames.h, строка 94](../source/scene/48548210afb0c5.html#f0)

Модификаторы `const`

Возвращает текстуру кадра `idx` в анимации `anim`.

<a id="entry-868b608577e917"></a>

### `has_animation(anim: StringName) → bool`

[sprite_frames.cpp, строка 106](../source/scene/b03f1b69cc1bbe.html#f7)

Модификаторы `const`

Возвращает `true`, если анимация `anim` существует.

<a id="entry-1c236e77a6f346"></a>

### `remove_animation(anim: StringName) → void`

[sprite_frames.cpp, строка 116](../source/scene/b03f1b69cc1bbe.html#f9)

Удаляет анимацию `anim`.

<a id="entry-69a153f77bc17a"></a>

### `remove_frame(anim: StringName, idx: int) → void`

[sprite_frames.cpp, строка 77](../source/scene/b03f1b69cc1bbe.html#f3)

Удаляет кадр анимации `anim` `idx`.

<a id="entry-95d2a5b98db4f1"></a>

### `rename_animation(anim: StringName, newname: StringName) → void`

[sprite_frames.cpp, строка 120](../source/scene/b03f1b69cc1bbe.html#f10)

Изменяет имя анимации `anim` на `newname`.

<a id="entry-3113999811e00b"></a>

### `set_animation_loop(anim: StringName, loop: bool) → void`

[sprite_frames.cpp, строка 158](../source/scene/b03f1b69cc1bbe.html#f15)

Если `loop` равен `false`, эквивалентно `set_animation_loop_mode(LOOP_NONE)`.
Если `loop` равен `true`, эквивалентно `set_animation_loop_mode(LOOP_LINEAR)`.

**deprecated** Вместо этого используйте `set_animation_loop_mode`.

<a id="entry-0ce3d86f904ef9"></a>

### `set_animation_loop_mode(anim: StringName, loop_mode: int) → void`

[sprite_frames.cpp, строка 167](../source/scene/b03f1b69cc1bbe.html#f17)

Аргумент `loop_mode` · Перечисление `SpriteFrames.LoopMode`

Устанавливает `loop_mode` для анимации `anim`.

<a id="entry-9e9a7864407b8e"></a>

### `set_animation_speed(anim: StringName, fps: float) → void`

[sprite_frames.cpp, строка 144](../source/scene/b03f1b69cc1bbe.html#f13)

Устанавливает скорость анимации `anim` в кадрах в секунду.

<a id="entry-b495f364594582"></a>

### `set_frame(anim: StringName, idx: int, texture: Texture2D, duration: float = 1.0) → void`

[sprite_frames.cpp, строка 53](../source/scene/b03f1b69cc1bbe.html#f1)

Устанавливает `texture` и `duration` кадра `idx` в анимации `anim`. `duration` указывает относительную длительность, подробности см. в `get_frame_duration`.

## Константы и перечисления

<a id="entry-eedd0ea1c464cb"></a>

### `LOOP_NONE`

Значение `0` · Перечисление `LoopMode`

Анимация воспроизводится один раз и останавливается, когда достигает конца, или начала, если воспроизводится в обратном направлении.

<a id="entry-47ec00e0ca62eb"></a>

### `LOOP_LINEAR`

Значение `1` · Перечисление `LoopMode`

Анимация перезапускается сначала, когда она доходит до конца, или от конца, если анимация проигрывается в обратном порядке, непрерывно повторяясь.

<a id="entry-0a37659d9d4d1d"></a>

### `LOOP_PINGPONG`

Значение `2` · Перечисление `LoopMode`

Анимация меняет направление каждый раз, когда достигает конца или начала, воспроизводясь вперед, а затем обратно повторно.
**Примечание:** Как [AnimatedSprite2D](type-AnimatedSprite2D.md), так и [AnimatedSprite3D](type-AnimatedSprite3D.md) воспроизводят первый/последний кадр в течение своей продолжительности только один раз на каждом конце цикла анимации (вместо двух раз, по одному на каждое направление анимации).

## Реализация в исходниках

- [scene/resources/sprite_frames.cpp](../source/scene/b03f1b69cc1bbe.html)
- [scene/resources/sprite_frames.h](../source/scene/48548210afb0c5.html)
