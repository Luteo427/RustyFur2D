# AnimatedTexture

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Texture2D](type-Texture2D.md) → [Texture](type-Texture.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/AnimatedTexture.xml)

Прокси-текстура для простых покадровых анимаций.

[AnimatedTexture](type-AnimatedTexture.md) — это формат ресурса для покадровых анимаций, где несколько текстур могут быть автоматически сцеплены с предопределенной задержкой для каждого кадра. В отличие от [AnimationPlayer](type-AnimationPlayer.md) или [AnimatedSprite2D](type-AnimatedSprite2D.md), не является [Node](type-Node.md), и имеет преимущество в том, что может быть использован везде, где может быть использован ресурс [Texture2D](type-Texture2D.md), например в [TileSet](type-TileSet.md).
Воспроизведение анимации контролируется свойством `speed_scale`, а также опциональной задержкой каждого кадра (см. `set_frame_duration`). Анимация зациклена, т.е. после проигрывания последнего кадра она автоматически перезапускается на 0 кадр.
В настоящее время [AnimatedTexture](type-AnimatedTexture.md) требует, чтобы все текстуры кадров имели одинаковый размер, в противном случае более крупные будут обрезаны в соответствии с наименьшим кадром.
**Примечание:** [AnimatedTexture](type-AnimatedTexture.md) не поддерживает [AtlasTexture](type-AtlasTexture.md). Каждый кадр должен быть отдельным [Texture2D](type-Texture2D.md).
**Предупреждение:** Текущая реализация для современных методов отрисовки неэффективна.

**deprecated** Этот класс не работает должным образом в текущих версиях и может быть удален в будущем. В настоящее время нет эквивалентного обходного пути.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-9c996e4d39453c"></a>

### `get_frame_duration(frame: int) → float`

[animated_texture.cpp, строка 160](../source/scene/74fae7a8dfa883.html#f12)

Модификаторы `const`

Возвращает длительность указанного `frame` в секундах.

<a id="entry-5627f2bd71e993"></a>

### `get_frame_texture(frame: int) → Texture2D`

[animated_texture.cpp, строка 144](../source/scene/74fae7a8dfa883.html#f10)

Модификаторы `const`

Возвращает [Texture2D](type-Texture2D.md) указанного кадра.

<a id="entry-98eabd39b5c5bb"></a>

### `set_frame_duration(frame: int, duration: float) → void`

[animated_texture.cpp, строка 152](../source/scene/74fae7a8dfa883.html#f11)

Устанавливает длительность любого заданного `frame`. Окончательная длительность зависит от `speed_scale`. Если установлено значение `0`, кадр пропускается во время воспроизведения.

<a id="entry-7fcd9b74e0919b"></a>

### `set_frame_texture(frame: int, texture: Texture2D) → void`

[animated_texture.cpp, строка 135](../source/scene/74fae7a8dfa883.html#f9)

Назначает [Texture2D](type-Texture2D.md) данному кадру. Идентификаторы кадров начинаются с 0, поэтому первый кадр имеет идентификатор 0, а последний кадр анимации имеет идентификатор `frames` - 1.
Вы можете определить любое количество текстур вплоть до `MAX_FRAMES`, но имейте в виду, что только кадры от 0 до `frames` - 1 будут частью анимации.

## Свойства

<a id="entry-3fe303716337b1"></a>

### `current_frame`

Тип `int` · Запись `set_current_frame` · Чтение `get_current_frame`

Устанавливает текущий видимый кадр текстуры. Установка этого кадра во время воспроизведения сбрасывает текущее время кадра, поэтому вновь выбранный кадр воспроизводится в течение всей настроенной длительности кадра.

<a id="entry-2e22305c0b86f9"></a>

### `frames`

Тип `int` · Запись `set_frames` · Чтение `get_frames` · По умолчанию `1`

Количество кадров, используемых в анимации. Хотя кадры можно создавать самостоятельно с помощью `set_frame_texture`, необходимо установить это значение, чтобы анимация учитывала новые кадры. Максимальное количество кадров - `MAX_FRAMES`.

<a id="entry-8ebfd2c6c5c7db"></a>

### `one_shot`

Тип `bool` · Запись `set_one_shot` · Чтение `get_one_shot` · По умолчанию `false`

Если `true`, анимация будет воспроизводиться только один раз и не будет возвращаться к первому кадру после достижения конца. Обратите внимание, что достижение конца не установит `pause` в `true`.

<a id="entry-50159564169b1c"></a>

### `pause`

Тип `bool` · Запись `set_pause` · Чтение `get_pause` · По умолчанию `false`

Если `true`, анимация приостанавливается там, где она находится в данный момент (т.е. на `current_frame`). При изменении этого свойства на `false` анимация продолжится с того места, где она была приостановлена.

<a id="entry-ecdfbb0de29ed2"></a>

### `resource_local_to_scene`

Тип `bool` · Запись `set_local_to_scene` · Чтение `is_local_to_scene` · Переопределяет `Resource` · По умолчанию `false`

Свойство унаследовано от [Resource](type-Resource.md). Здесь приведено значение для AnimatedTexture.

Если `true`, ресурс дублируется для каждого экземпляра всех сцен, использующих его. Во время выполнения ресурс может быть изменен в одной сцене, не влияя на другие экземпляры (см. `PackedScene.instantiate`).
**Примечание:** Изменение этого свойства во время выполнения не влияет на уже созданные дублирующие ресурсы.

<a id="entry-bd1cdcec1afb3f"></a>

### `speed_scale`

Тип `float` · Запись `set_speed_scale` · Чтение `get_speed_scale` · По умолчанию `1.0`

Скорость анимации умножается на это значение. Если задано отрицательное значение, анимация воспроизводится в обратном порядке.

## Константы и перечисления

<a id="entry-3ab6c0c9e92333"></a>

### `MAX_FRAMES`

Значение `256`

Максимальное количество кадров, поддерживаемое [AnimatedTexture](type-AnimatedTexture.md). Если вам нужно больше кадров в анимации, используйте [AnimationPlayer](type-AnimationPlayer.md) или [AnimatedSprite2D](type-AnimatedSprite2D.md).

## Дополнительные методы в дампе Windows

<a id="entry-dee9cb853a6de5"></a>

### `set_frames(frames: int) → void`

[animated_texture.cpp, строка 92](../source/scene/74fae7a8dfa883.html#f1)

Записывает значение свойства `frames`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-938e98162ae3c9"></a>

### `get_frames() → int`

[animated_texture.cpp, строка 100](../source/scene/74fae7a8dfa883.html#f2)

Возвращает значение свойства `frames`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-18583dacfc70e1"></a>

### `set_current_frame(frame: int) → void`

[animated_texture.cpp, строка 104](../source/scene/74fae7a8dfa883.html#f3)

Записывает значение свойства `current_frame`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f43f4108027fc1"></a>

### `get_current_frame() → int`

[animated_texture.cpp, строка 113](../source/scene/74fae7a8dfa883.html#f4)

Возвращает значение свойства `current_frame`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-6afb51aacf3f5f"></a>

### `set_pause(pause: bool) → void`

[animated_texture.cpp, строка 117](../source/scene/74fae7a8dfa883.html#f5)

Записывает значение свойства `pause`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-ca71e2500d690e"></a>

### `get_pause() → bool`

[animated_texture.cpp, строка 122](../source/scene/74fae7a8dfa883.html#f6)

Возвращает значение свойства `pause`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-0ae127e7e48d4f"></a>

### `set_one_shot(one_shot: bool) → void`

[animated_texture.cpp, строка 126](../source/scene/74fae7a8dfa883.html#f7)

Записывает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-94323b37171e7b"></a>

### `get_one_shot() → bool`

[animated_texture.cpp, строка 131](../source/scene/74fae7a8dfa883.html#f8)

Возвращает значение свойства `one_shot`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-abc00b26cef40e"></a>

### `set_speed_scale(scale: float) → void`

[animated_texture.cpp, строка 168](../source/scene/74fae7a8dfa883.html#f13)

Записывает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-85cecab657a7ef"></a>

### `get_speed_scale() → float`

[animated_texture.cpp, строка 176](../source/scene/74fae7a8dfa883.html#f14)

Возвращает значение свойства `speed_scale`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/animated_texture.cpp](../source/scene/74fae7a8dfa883.html)
