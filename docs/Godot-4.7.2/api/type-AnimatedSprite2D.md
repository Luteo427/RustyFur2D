# AnimatedSprite2D

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Node2D](type-Node2D.md) → [CanvasItem](type-CanvasItem.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimatedSprite2D.xml)

Узел спрайта, содержащий несколько текстур в качестве кадров для анимации.

[AnimatedSprite2D](type-AnimatedSprite2D.md) похож на узел [Sprite2D](type-Sprite2D.md), за исключением того, что он содержит несколько текстур в качестве кадров анимации. Анимации создаются с использованием ресурса [SpriteFrames](type-SpriteFrames.md), который позволяет импортировать файлы изображений (или папку, содержащую указанные файлы) для предоставления кадров анимации для спрайта. Ресурс [SpriteFrames](type-SpriteFrames.md) можно настроить в редакторе через нижнюю панель SpriteFrames.

core · Создание экземпляра через ClassDB доступно

## Руководства

- [2D Sprite animation](../manual/tutorials/2d/2d_sprite_animation.html)
- [2D Dodge The Creeps Demo](https://godotengine.org/asset-library/asset/2712)

## Методы

<a id="entry-e027de20c3ab88"></a>

### `get_playing_speed() → float`

[animated_sprite_2d.cpp, строка 414](../source/scene/4008f44e1f92fc.html#f20)

Модификаторы `const`

Возвращает фактическую скорость воспроизведения текущей анимации или `0`, если не воспроизводится. Эта скорость — свойство `speed_scale`, умноженное на аргумент `custom_speed`, указанный при вызове метода `play`.
Возвращает отрицательное значение, если текущая анимация воспроизводится в обратном направлении.

<a id="entry-53ec4b3c5fe9c1"></a>

### `is_playing() → bool`

[animated_sprite_2d.cpp, строка 481](../source/scene/4008f44e1f92fc.html#f30)

Модификаторы `const`

Возвращает `true`, если в данный момент воспроизводится анимация (даже если `speed_scale` и/или `custom_speed` равны `0`).

<a id="entry-2888aca4bc8319"></a>

### `pause() → void`

[animated_sprite_2d.cpp, строка 554](../source/scene/4008f44e1f92fc.html#f36)

Приостанавливает текущую воспроизводимую анимацию. [Member frame] и `frame_progress` будут сохранены, а вызов `play` или `play_backwards` без аргументов возобновит анимацию с текущей позиции воспроизведения.
См. также `stop`.

<a id="entry-0f67ec9fed1203"></a>

### `play(name: StringName = &"", custom_speed: float = 1.0, from_end: bool = false) → void`

[animated_sprite_2d.cpp, строка 497](../source/scene/4008f44e1f92fc.html#f33)

Воспроизводит анимацию с ключом `name`. Если `custom_speed` отрицательный, а `from_end` равен `true`, анимация будет воспроизводиться в обратном направлении (что эквивалентно вызову `play_backwards`). 
Если этот метод вызывается с той же анимацией `name` или без параметра `name`, назначенная анимация возобновит воспроизведение, если она была приостановлена.

<a id="entry-a00bccf02ba36b"></a>

### `play_backwards(name: StringName = &"") → void`

[animated_sprite_2d.cpp, строка 540](../source/scene/4008f44e1f92fc.html#f34)

Воспроизводит анимацию с ключом `name` в обратном порядке.
Этот метод является сокращением для `play` с `custom_speed = -1.0` и `from_end = true`, поэтому см. его описание для получения дополнительной информации.

<a id="entry-00f85f078e74d2"></a>

### `set_frame_and_progress(frame: int, progress: float) → void`

[animated_sprite_2d.cpp, строка 379](../source/scene/4008f44e1f92fc.html#f17)

Устанавливает `frame` и `frame_progress` на заданные значения. В отличие от установки `frame`, этот метод не сбрасывает `frame_progress` на `0.0` неявно.
**Пример:** Измените анимацию, сохранив те же `frame` и `frame_progress`:



```gdscript
var current_frame = animated_sprite.get_frame()
var current_progress = animated_sprite.get_frame_progress()
animated_sprite.play("walk_another_skin")
animated_sprite.set_frame_and_progress(current_frame, current_progress)
```

<a id="entry-9e81009e2a0a63"></a>

### `stop() → void`

[animated_sprite_2d.cpp, строка 558](../source/scene/4008f44e1f92fc.html#f37)

Останавливает текущую воспроизводимую анимацию. Позиция анимации сбрасывается на `0`, а `custom_speed` сбрасывается на `1.0`. См. также `pause`.

## Свойства

<a id="entry-7c167590df2785"></a>

### `animation`

Тип `StringName` · Запись `set_animation` · Чтение `get_animation` · По умолчанию `&"default"`

Текущая анимация из ресурса `sprite_frames`. Если это значение изменяется, то сбрасываются счетчик `frame` и `frame_progress`.

<a id="entry-252d85d2e17d38"></a>

### `autoplay`

Тип `String` · Запись `set_autoplay` · Чтение `get_autoplay` · По умолчанию `""`

Ключ анимации, воспроизводимой при загрузке сцены.

<a id="entry-0d32043175b767"></a>

### `centered`

Тип `bool` · Запись `set_centered` · Чтение `is_centered` · По умолчанию `true`

Если `true`, текстура будет центрирована.
**Примечание:** В играх с пиксельной эстетикой текстуры могут выглядеть деформированными при центрировании. Это вызвано их положением между пикселями. Чтобы предотвратить это, установите это свойство на `false` или рассмотрите возможность включения `ProjectSettings.rendering/2d/snap/snap_2d_vertices_to_pixel` и `ProjectSettings.rendering/2d/snap/snap_2d_transforms_to_pixel`.

<a id="entry-4fde308805f181"></a>

### `flip_h`

Тип `bool` · Запись `set_flip_h` · Чтение `is_flipped_h` · По умолчанию `false`

Если `true`, текстура отражена по горизонтали.

<a id="entry-a855dc2fbbee54"></a>

### `flip_v`

Тип `bool` · Запись `set_flip_v` · Чтение `is_flipped_v` · По умолчанию `false`

Если `true`, текстура отражена по вертикали.

<a id="entry-87b47fa731476a"></a>

### `frame`

Тип `int` · Запись `set_frame` · Чтение `get_frame` · По умолчанию `0`

Индекс отображаемого кадра анимации. Установка этого свойства также сбрасывает `frame_progress`. Если это нежелательно, используйте `set_frame_and_progress`.

<a id="entry-ad160a7d532f40"></a>

### `frame_progress`

Тип `float` · Запись `set_frame_progress` · Чтение `get_frame_progress` · По умолчанию `0.0`

Значение прогресса между `0.0` и `1.0` до тех пор, пока текущий кадр не перейдет к следующему кадру. Если анимация воспроизводится в обратном направлении, значение переходит от `1.0` к `0.0`.

<a id="entry-6aeaa3aa977719"></a>

### `offset`

Тип `Vector2` · Запись `set_offset` · Чтение `get_offset` · По умолчанию `Vector2(0, 0)`

Смещение текстуры.

<a id="entry-bd1cdcec1afb3f"></a>

### `speed_scale`

Тип `float` · Запись `set_speed_scale` · Чтение `get_speed_scale` · По умолчанию `1.0`

Коэффициент масштабирования скорости. Например, если это значение равно `1`, то анимация воспроизводится с нормальной скоростью. Если это `0.5`, то она воспроизводится с половинной скоростью. Если это `2`, то она воспроизводится с двойной скоростью.
Если установлено отрицательное значение, анимация воспроизводится в обратном направлении. Если установлено значение `0`, анимация не будет продвигаться.

<a id="entry-45639471b4e21e"></a>

### `sprite_frames`

Тип `SpriteFrames` · Запись `set_sprite_frames` · Чтение `get_sprite_frames`

Ресурс [SpriteFrames](type-SpriteFrames.md), содержащий анимацию(и). Позволяет загружать, редактировать, очищать, делать уникальными и сохранять состояния ресурса [SpriteFrames](type-SpriteFrames.md).

## Сигналы

<a id="entry-e2a611d0c07ff1"></a>

### `animation_changed()`

Вызывается при изменении `animation`.

<a id="entry-5b3e0ab256dbac"></a>

### `animation_finished()`

Выдается, когда анимация достигает конца или начала, если она воспроизводится в обратном порядке. Когда анимация заканчивается, воспроизведение приостанавливается.
**Примечание:** Этот сигнал не выдается, если анимация зациклена.

<a id="entry-65ee208d38a8e4"></a>

### `animation_looped()`

Вызывается при зацикливании анимации.

<a id="entry-1a5c815cb053e5"></a>

### `frame_changed()`

Выдается при изменении `frame`.

<a id="entry-76a5924a181145"></a>

### `sprite_frames_changed()`

Вызывается при изменении `sprite_frames`.

## Дополнительные методы в дампе Windows

<a id="entry-3fe9a9a84c2566"></a>

### `set_sprite_frames(sprite_frames: SpriteFrames) → void`

[animated_sprite_2d.cpp, строка 325](../source/scene/4008f44e1f92fc.html#f11)

Записывает значение свойства `sprite_frames`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b801cbc15696f0"></a>

### `get_sprite_frames() → SpriteFrames`

[animated_sprite_2d.cpp, строка 359](../source/scene/4008f44e1f92fc.html#f12)

Возвращает значение свойства `sprite_frames`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-59a11438a1a16e"></a>

### `set_animation(name: StringName) → void`

[animated_sprite_2d.cpp, строка 573](../source/scene/4008f44e1f92fc.html#f40)

Записывает значение свойства `animation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d292e70fcd6cbf"></a>

### `get_animation() → StringName`

[animated_sprite_2d.cpp, строка 607](../source/scene/4008f44e1f92fc.html#f41)

Возвращает значение свойства `animation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f401801046f234"></a>

### `set_autoplay(name: String) → void`

[animated_sprite_2d.cpp, строка 485](../source/scene/4008f44e1f92fc.html#f31)

Записывает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1e7221d69f8cf7"></a>

### `get_autoplay() → String`

[animated_sprite_2d.cpp, строка 493](../source/scene/4008f44e1f92fc.html#f32)

Возвращает значение свойства `autoplay`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0c26d99f98ee8c"></a>

### `set_centered(centered: bool) → void`

[animated_sprite_2d.cpp, строка 421](../source/scene/4008f44e1f92fc.html#f21)

Записывает значение свойства `centered`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-dfd96be491139a"></a>

### `is_centered() → bool`

[animated_sprite_2d.cpp, строка 431](../source/scene/4008f44e1f92fc.html#f22)

Возвращает значение свойства `centered`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-24c70a9f965827"></a>

### `set_offset(offset: Vector2) → void`

[animated_sprite_2d.cpp, строка 435](../source/scene/4008f44e1f92fc.html#f23)

Записывает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6e5df15c6ede7f"></a>

### `get_offset() → Vector2`

[animated_sprite_2d.cpp, строка 445](../source/scene/4008f44e1f92fc.html#f24)

Возвращает значение свойства `offset`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8ff5f8a5430998"></a>

### `set_flip_h(flip_h: bool) → void`

[animated_sprite_2d.cpp, строка 449](../source/scene/4008f44e1f92fc.html#f25)

Записывает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-e68b67aa4383b3"></a>

### `is_flipped_h() → bool`

[animated_sprite_2d.cpp, строка 458](../source/scene/4008f44e1f92fc.html#f26)

Возвращает значение свойства `flip_h`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f955e46d533fed"></a>

### `set_flip_v(flip_v: bool) → void`

[animated_sprite_2d.cpp, строка 462](../source/scene/4008f44e1f92fc.html#f27)

Записывает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7b9f960b91cb68"></a>

### `is_flipped_v() → bool`

[animated_sprite_2d.cpp, строка 471](../source/scene/4008f44e1f92fc.html#f28)

Возвращает значение свойства `flip_v`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-8c2590f2dae0a7"></a>

### `set_frame(frame: int) → void`

[animated_sprite_2d.cpp, строка 363](../source/scene/4008f44e1f92fc.html#f13)

Записывает значение свойства `frame`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-26705a94a5140c"></a>

### `get_frame() → int`

[animated_sprite_2d.cpp, строка 367](../source/scene/4008f44e1f92fc.html#f14)

Возвращает значение свойства `frame`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-dfcca48db85616"></a>

### `set_frame_progress(progress: float) → void`

[animated_sprite_2d.cpp, строка 371](../source/scene/4008f44e1f92fc.html#f15)

Записывает значение свойства `frame_progress`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8feb7778cae2dc"></a>

### `get_frame_progress() → float`

[animated_sprite_2d.cpp, строка 375](../source/scene/4008f44e1f92fc.html#f16)

Возвращает значение свойства `frame_progress`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-51042c3e99cde6"></a>

### `set_speed_scale(speed_scale: float) → void`

[animated_sprite_2d.cpp, строка 406](../source/scene/4008f44e1f92fc.html#f18)

Записывает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-85cecab657a7ef"></a>

### `get_speed_scale() → float`

[animated_sprite_2d.cpp, строка 410](../source/scene/4008f44e1f92fc.html#f19)

Возвращает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/2d/animated_sprite_2d.cpp](../source/scene/4008f44e1f92fc.html)
