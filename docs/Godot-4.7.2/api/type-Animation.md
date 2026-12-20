# Animation

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Animation.xml)

Содержит данные, которые можно использовать для анимации чего угодно в движке.

Этот ресурс содержит данные, которые можно использовать для анимации чего угодно в движке. Анимации делятся на треки, и каждый трек должен быть связан с узлом. Состояние этого узла можно изменять с течением времени, добавляя к треку временные ключи (события).



```gdscript
# Это создает анимацию, которая заставляет узел «Enemy» двигаться вправо
# 100 пикселей за 2,0 секунды.
var animation = Animation.new()
var track_index = animation.add_track(Animation.TYPE_VALUE)
animation.track_set_path(track_index, "Enemy:position:x")
animation.track_insert_key(track_index, 0.0, 0)
animation.track_insert_key(track_index, 2.0, 100)
animation.length = 2.0
```




```csharp
// Это создает анимацию, которая заставляет узел «Enemy» двигаться вправо
// 100 пикселей за 2,0 секунды.
var animation = new Animation();
int trackIndex = animation.AddTrack(Animation.TrackType.Value);
animation.TrackSetPath(trackIndex, "Enemy:position:x");
animation.TrackInsertKey(trackIndex, 0.0f, 0);
animation.TrackInsertKey(trackIndex, 2.0f, 100);
animation.Length = 2.0f;
```



Анимации — это всего лишь контейнеры данных, и их необходимо добавлять к узлам, таким как [AnimationPlayer](type-AnimationPlayer.md), чтобы воспроизводить их. Треки анимации имеют разные типы, каждый со своим собственным набором выделенных методов. Проверьте `TrackType`, чтобы увидеть доступные типы.
**Примечание:** Для 3D-положения/вращения/масштаба рекомендуется использовать выделенные типы дорожек `TYPE_POSITION_3D`, `TYPE_ROTATION_3D` и `TYPE_SCALE_3D` вместо `TYPE_VALUE` из соображений производительности.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [Animation documentation index](../manual/tutorials/animation/index.html)

## Методы

<a id="entry-9f9ad50aee463f"></a>

### `add_marker(name: StringName, time: float) → void`

[animation.cpp, строка 3216](../source/scene/a14f5713a139cb.html#f66)

Добавляет маркер к этой анимации.

<a id="entry-fda44fc37ec878"></a>

### `add_track(type: int, at_position: int = -1) → int`

[animation.cpp, строка 896](../source/scene/a14f5713a139cb.html#f4)

Аргумент `type` · Перечисление `Animation.TrackType`

Добавляет дорожку в анимацию.

<a id="entry-5efef7df2e1bd6"></a>

### `animation_track_get_key_animation(track_idx: int, key_idx: int) → StringName`

[animation.cpp, строка 3839](../source/scene/a14f5713a139cb.html#f102)

Модификаторы `const`

Возвращает имя анимации по ключу, идентифицированному `key_idx`. `track_idx` должен быть индексом дорожки анимации.

<a id="entry-f214b81cdcf299"></a>

### `animation_track_insert_key(track_idx: int, time: float, animation: StringName) → int`

[animation.cpp, строка 3807](../source/scene/a14f5713a139cb.html#f100)

Вставляет ключ со значением `animation` в указанное `time` (в секундах). `track_idx` должен быть индексом анимационной дорожки.

<a id="entry-e7d478c7f23adb"></a>

### `animation_track_set_key_animation(track_idx: int, key_idx: int, animation: StringName) → void`

[animation.cpp, строка 3825](../source/scene/a14f5713a139cb.html#f101)

Устанавливает ключ, идентифицированный `key_idx`, в значение `animation`. `track_idx` должен быть индексом анимационной дорожки.

<a id="entry-b0f6cca9e0145d"></a>

### `audio_track_get_key_end_offset(track_idx: int, key_idx: int) → float`

[animation.cpp, строка 3772](../source/scene/a14f5713a139cb.html#f97)

Модификаторы `const`

Возвращает конечное смещение ключа, идентифицированного `key_idx`. `track_idx` должен быть индексом аудиодорожки.
Конечное смещение — это количество секунд, обрезанных в конце аудиопотока.

<a id="entry-278a814de2863f"></a>

### `audio_track_get_key_start_offset(track_idx: int, key_idx: int) → float`

[animation.cpp, строка 3760](../source/scene/a14f5713a139cb.html#f96)

Модификаторы `const`

Возвращает начальное смещение ключа, идентифицированного `key_idx`. `track_idx` должен быть индексом аудиодорожки.
Начальное смещение — это количество секунд, отрезанных в начале аудиопотока.

<a id="entry-960c563d13ddb6"></a>

### `audio_track_get_key_stream(track_idx: int, key_idx: int) → Resource`

[animation.cpp, строка 3748](../source/scene/a14f5713a139cb.html#f95)

Модификаторы `const`

Возвращает аудиопоток ключа, идентифицированного `key_idx`. `track_idx` должен быть индексом аудиодорожки.

<a id="entry-7516a983e8824f"></a>

### `audio_track_insert_key(track_idx: int, time: float, stream: Resource, start_offset: float = 0, end_offset: float = 0) → int`

[animation.cpp, строка 3672](../source/scene/a14f5713a139cb.html#f91)

Вставляет ключ аудиодорожки в указанное `time` в секундах. `track_idx` должен быть индексом аудиодорожки.
`stream` — ресурс [AudioStream](type-AudioStream.md) для воспроизведения. `start_offset` — количество секунд, обрезанных в начале аудиопотока, а `end_offset` — в конце.

<a id="entry-10e466ed1b3e4e"></a>

### `audio_track_is_use_blend(track_idx: int) → bool`

[animation.cpp, строка 3795](../source/scene/a14f5713a139cb.html#f99)

Модификаторы `const`

Возвращает `true`, если трек в `track_idx` будет смешан с другими анимациями.

<a id="entry-6e8f273ff0468f"></a>

### `audio_track_set_key_end_offset(track_idx: int, key_idx: int, offset: float) → void`

[animation.cpp, строка 3730](../source/scene/a14f5713a139cb.html#f94)

Устанавливает конечное смещение ключа, идентифицированного `key_idx`, на значение `offset`. `track_idx` должен быть индексом аудиодорожки.

<a id="entry-86ca418956931b"></a>

### `audio_track_set_key_start_offset(track_idx: int, key_idx: int, offset: float) → void`

[animation.cpp, строка 3712](../source/scene/a14f5713a139cb.html#f93)

Устанавливает начальное смещение ключа, идентифицированного `key_idx`, на значение `offset`. `track_idx` должен быть индексом аудиодорожки.

<a id="entry-41e6261c957c1a"></a>

### `audio_track_set_key_stream(track_idx: int, key_idx: int, stream: Resource) → void`

[animation.cpp, строка 3698](../source/scene/a14f5713a139cb.html#f92)

Устанавливает поток ключа, идентифицированного `key_idx`, на значение `stream`. `track_idx` должен быть индексом аудиодорожки.

<a id="entry-8aa7118394757a"></a>

### `audio_track_set_use_blend(track_idx: int, enable: bool) → void`

[animation.cpp, строка 3784](../source/scene/a14f5713a139cb.html#f98)

Устанавливает, будет ли трек смешиваться с другими анимациями. Если `true`, громкость воспроизведения звука меняется в зависимости от значения смешивания.

<a id="entry-2b13bb4d2cc2d5"></a>

### `bezier_track_get_key_in_handle(track_idx: int, key_idx: int) → Vector2`

[animation.cpp, строка 3463](../source/scene/a14f5713a139cb.html#f84)

Модификаторы `const`

Возвращает дескриптор ключа, идентифицированного `key_idx`. `track_idx` должен быть индексом дорожки Безье.

<a id="entry-eca588f49576e8"></a>

### `bezier_track_get_key_out_handle(track_idx: int, key_idx: int) → Vector2`

[animation.cpp, строка 3475](../source/scene/a14f5713a139cb.html#f85)

Модификаторы `const`

Возвращает выходной дескриптор ключа, идентифицированного `key_idx`. `track_idx` должен быть индексом дорожки Безье.

<a id="entry-6d127550a4424a"></a>

### `bezier_track_get_key_value(track_idx: int, key_idx: int) → float`

[animation.cpp, строка 3451](../source/scene/a14f5713a139cb.html#f83)

Модификаторы `const`

Возвращает значение ключа, идентифицированного `key_idx`. `track_idx` должен быть индексом дорожки Безье.

<a id="entry-60c3aa93d811bb"></a>

### `bezier_track_insert_key(track_idx: int, time: float, value: float, in_handle: Vector2 = Vector2(0, 0), out_handle: Vector2 = Vector2(0, 0)) → int`

[animation.cpp, строка 3341](../source/scene/a14f5713a139cb.html#f79)

Вставляет ключ дорожки Безье в указанное `time` в секундах. `track_idx` должен быть индексом дорожки Безье.
`in_handle` — вес левой стороны добавленной точки кривой Безье, `out_handle` — вес правой стороны, а `value` — фактическое значение в этой точке.

<a id="entry-3e2e8f4170116c"></a>

### `bezier_track_interpolate(track_idx: int, time: float) → float`

[animation.cpp, строка 3607](../source/scene/a14f5713a139cb.html#f90)

Модификаторы `const`

Возвращает интерполированное значение в указанном `time` (в секундах). `track_idx` должен быть индексом дорожки Безье.

<a id="entry-bfeb82b2c16b76"></a>

### `bezier_track_set_key_in_handle(track_idx: int, key_idx: int, in_handle: Vector2, balanced_value_time_ratio: float = 1.0) → void`

[animation.cpp, строка 3381](../source/scene/a14f5713a139cb.html#f81)

Устанавливает входной дескриптор ключа, идентифицированного `key_idx`, на значение `in_handle`. `track_idx` должен быть индексом дорожки Безье.

<a id="entry-c7308ee702cbe5"></a>

### `bezier_track_set_key_out_handle(track_idx: int, key_idx: int, out_handle: Vector2, balanced_value_time_ratio: float = 1.0) → void`

[animation.cpp, строка 3416](../source/scene/a14f5713a139cb.html#f82)

Устанавливает выходной дескриптор ключа, идентифицированного `key_idx`, на значение `out_handle`. `track_idx` должен быть индексом дорожки Безье.

<a id="entry-f46d9eac70f6af"></a>

### `bezier_track_set_key_value(track_idx: int, key_idx: int, value: float) → void`

[animation.cpp, строка 3367](../source/scene/a14f5713a139cb.html#f80)

Устанавливает значение ключа, идентифицированного `key_idx`, на заданное значение. `track_idx` должен быть индексом дорожки Безье.

<a id="entry-d4d37a9ce500b1"></a>

### `blend_shape_track_insert_key(track_idx: int, time: float, amount: float) → int`

[animation.cpp, строка 1379](../source/scene/a14f5713a139cb.html#f33)

Вставляет ключ в заданную дорожку blend shape. Возвращает индекс ключа.

<a id="entry-025e68184b3f29"></a>

### `blend_shape_track_interpolate(track_idx: int, time_sec: float, backward: bool = false) → float`

[animation.cpp, строка 1449](../source/scene/a14f5713a139cb.html#f36)

Модификаторы `const`

Возвращает интерполированное значение формы смешивания в указанное время (в секундах). `track_idx` должен быть индексом трека формы смешивания.

<a id="entry-4a6242806daaea"></a>

### `clear() → void`

[animation.cpp, строка 4110](../source/scene/a14f5713a139cb.html#f117)

Очистить анимацию (удалить все дорожки и сбросить всё).

<a id="entry-b3b324a8c1a82c"></a>

### `compress(page_size: int = 8192, fps: int = 120, split_tolerance: float = 4.0) → void`

[animation.cpp, строка 4875](../source/scene/a14f5713a139cb.html#f138)

Сжать анимацию и все ее дорожки на месте. Это заставит `track_is_compressed` возвращать `true` после вызова этой [Animation](type-Animation.md). Сжатые дорожки требуют меньше памяти для воспроизведения и предназначены для использования в сложных 3D-анимациях (например, катсценах), импортированных из внешнего 3D-программного обеспечения. Сжатие происходит с потерями, но разница обычно не заметна в реальных условиях.
**Примечание:** Сжатые дорожки имеют различные ограничения (например, невозможность редактирования в редакторе), поэтому используйте сжатые анимации только в том случае, если они вам действительно нужны.

<a id="entry-b5705f55a5cd60"></a>

### `copy_track(track_idx: int, to_animation: Animation) → void`

[animation.cpp, строка 3936](../source/scene/a14f5713a139cb.html#f115)

Добавляет новый трек в `to_animation`, который является копией указанного трека из этой анимации.

<a id="entry-863ec4b5436142"></a>

### `find_track(path: NodePath, type: int) → int`

[animation.cpp, строка 1046](../source/scene/a14f5713a139cb.html#f12)

Модификаторы `const`

Аргумент `type` · Перечисление `Animation.TrackType`

Возвращает индекс указанной дорожки. Если дорожка не найдена, возвращает -1.

<a id="entry-b6e087e2b481a0"></a>

### `get_marker_at_time(time: float) → StringName`

[animation.cpp, строка 3247](../source/scene/a14f5713a139cb.html#f69)

Модификаторы `const`

Возвращает имя маркера, расположенного в указанное время.

<a id="entry-eb67857c62e5db"></a>

### `get_marker_color(name: StringName) → Color`

[animation.cpp, строка 3292](../source/scene/a14f5713a139cb.html#f74)

Модификаторы `const`

Возвращает цвет указанного маркера.

<a id="entry-8633d38b13cbc4"></a>

### `get_marker_names() → PackedStringArray`

[animation.cpp, строка 3283](../source/scene/a14f5713a139cb.html#f73)

Модификаторы `const`

Возвращает все маркеры в этой анимации, отсортированные по возрастанию времени.

<a id="entry-86302d5270d5b4"></a>

### `get_marker_time(name: StringName) → float`

[animation.cpp, строка 3277](../source/scene/a14f5713a139cb.html#f72)

Модификаторы `const`

Возвращает время указанного маркера.

<a id="entry-b1dc9c5da05d0b"></a>

### `get_next_marker(time: float) → StringName`

[animation.cpp, строка 3257](../source/scene/a14f5713a139cb.html#f70)

Модификаторы `const`

Возвращает ближайший маркер, который следует после указанного времени. Если такого маркера не существует, возвращается пустая строка.

<a id="entry-6cfc017e29db50"></a>

### `get_prev_marker(time: float) → StringName`

[animation.cpp, строка 3268](../source/scene/a14f5713a139cb.html#f71)

Модификаторы `const`

Возвращает ближайший маркер, который предшествует указанному времени. Если такого маркера не существует, возвращается пустая строка.

<a id="entry-852bea299c724a"></a>

### `get_track_count() → int`

[animation.cpp, строка 1025](../source/scene/a14f5713a139cb.html#f8)

Модификаторы `const`

Возвращает количество дорожек в анимации.

<a id="entry-390352ce1beb24"></a>

### `has_marker(name: StringName) → bool`

[animation.cpp, строка 3243](../source/scene/a14f5713a139cb.html#f68)

Модификаторы `const`

Возвращает `true`, если эта анимация содержит маркер с указанным именем.

<a id="entry-f74a26ed902d10"></a>

### `method_track_get_name(track_idx: int, key_idx: int) → StringName`

[animation.cpp, строка 3315](../source/scene/a14f5713a139cb.html#f77)

Модификаторы `const`

Возвращает имя метода для дорожки методов.

<a id="entry-94f139ea25a950"></a>

### `method_track_get_params(track_idx: int, key_idx: int) → Array`

[animation.cpp, строка 3301](../source/scene/a14f5713a139cb.html#f76)

Модификаторы `const`

Возвращает значения аргументов, которые необходимо вызвать в дорожке метода для заданного ключа в заданной дорожке.

<a id="entry-7967c597f16f18"></a>

### `optimize(allowed_velocity_err: float = 0.01, allowed_angular_err: float = 0.01, precision: int = 3) → void`

[animation.cpp, строка 4507](../source/scene/a14f5713a139cb.html#f127)

Оптимизируйте анимацию и все ее дорожки на месте. Это сохранит только столько ключей, сколько необходимо для удержания анимации в указанных границах.

<a id="entry-12d840cab56f33"></a>

### `position_track_insert_key(track_idx: int, time: float, position: Vector3) → int`

[animation.cpp, строка 1139](../source/scene/a14f5713a139cb.html#f21)

Вставляет ключ в заданную 3D-трек позиции. Возвращает индекс ключа.

<a id="entry-0693523991ed5d"></a>

### `position_track_interpolate(track_idx: int, time_sec: float, backward: bool = false) → Vector3`

[animation.cpp, строка 1209](../source/scene/a14f5713a139cb.html#f24)

Модификаторы `const`

Возвращает интерполированное значение позиции в указанное время (в секундах). `track_idx` должен быть индексом 3D-трека позиции.

<a id="entry-a60c6f73018de6"></a>

### `remove_marker(name: StringName) → void`

[animation.cpp, строка 3232](../source/scene/a14f5713a139cb.html#f67)

Удаляет маркер с указанным именем из этой анимации.

<a id="entry-0fb63eee5ee57c"></a>

### `remove_track(track_idx: int) → void`

[animation.cpp, строка 946](../source/scene/a14f5713a139cb.html#f5)

Удаляет дорожку, указав индекс дорожки.

<a id="entry-42a94650b19917"></a>

### `rotation_track_insert_key(track_idx: int, time: float, rotation: Quaternion) → int`

[animation.cpp, строка 1219](../source/scene/a14f5713a139cb.html#f25)

Вставляет ключ в заданную 3D-дорожку вращения. Возвращает индекс ключа.

<a id="entry-6974dfd682fe4e"></a>

### `rotation_track_interpolate(track_idx: int, time_sec: float, backward: bool = false) → Quaternion`

[animation.cpp, строка 1289](../source/scene/a14f5713a139cb.html#f28)

Модификаторы `const`

Возвращает интерполированное значение вращения в указанное время (в секундах). `track_idx` должен быть индексом 3D-трека вращения.

<a id="entry-a2cd322ed4a80c"></a>

### `scale_track_insert_key(track_idx: int, time: float, scale: Vector3) → int`

[animation.cpp, строка 1299](../source/scene/a14f5713a139cb.html#f29)

Вставляет ключ в заданную 3D-шкалу трека. Возвращает индекс ключа.

<a id="entry-f342029d0c758a"></a>

### `scale_track_interpolate(track_idx: int, time_sec: float, backward: bool = false) → Vector3`

[animation.cpp, строка 1369](../source/scene/a14f5713a139cb.html#f32)

Модификаторы `const`

Возвращает интерполированное значение масштаба в указанное время (в секундах). `track_idx` должен быть индексом 3D-масштабной дорожки.

<a id="entry-0441f05d057d78"></a>

### `set_marker_color(name: StringName, color: Color) → void`

[animation.cpp, строка 3297](../source/scene/a14f5713a139cb.html#f75)

Устанавливает цвет указанного маркера.

<a id="entry-e02afbf9012c3f"></a>

### `track_find_key(track_idx: int, time: float, find_mode: int = 0, limit: bool = false, backward: bool = false) → int`

[animation.cpp, строка 1541](../source/scene/a14f5713a139cb.html#f39)

Модификаторы `const`

Аргумент `find_mode` · Перечисление `Animation.FindMode`

Находит индекс ключа по времени в заданном треке. При желании находит его только в том случае, если указано приблизительное/точное время.
Если `limit` равно `true`, он не возвращает ключи за пределами диапазона анимации.
Если `backward` равно `true`, направление меняется на противоположное в методах, которые полагаются на однонаправленную обработку.
Например, в случае, если `find_mode` равно `FIND_MODE_NEAREST`, если в текущей позиции сразу после искомого нет ключа, первый найденный ключ извлекается путем поиска перед позицией, но если `backward` равно `true`, первый найденный ключ извлекается после позиции.

<a id="entry-c874e9b67c07fa"></a>

### `track_get_interpolation_loop_wrap(track_idx: int) → bool`

[animation.cpp, строка 1087](../source/scene/a14f5713a139cb.html#f18)

Модификаторы `const`

Возвращает `true`, если дорожка в `track_idx` оборачивает цикл интерполяции. Новые дорожки оборачивают цикл интерполяции по умолчанию.

<a id="entry-ea2c1aaa1d5633"></a>

### `track_get_interpolation_type(track_idx: int) → int`

[animation.cpp, строка 1076](../source/scene/a14f5713a139cb.html#f16)

Модификаторы `const`

Перечисление результата `Animation.InterpolationType`

Возвращает тип интерполяции данной дорожки.

<a id="entry-efc1c185934615"></a>

### `track_get_key_count(track_idx: int) → int`

[animation.cpp, строка 1836](../source/scene/a14f5713a139cb.html#f41)

Модификаторы `const`

Возвращает количество ключей в заданной дорожке.

<a id="entry-dd43b826bf6e07"></a>

### `track_get_key_time(track_idx: int, key_idx: int) → float`

[animation.cpp, строка 1972](../source/scene/a14f5713a139cb.html#f43)

Модификаторы `const`

Возвращает время, в котором расположен ключ.

<a id="entry-9dd1943bb072e6"></a>

### `track_get_key_transition(track_idx: int, key_idx: int) → float`

[animation.cpp, строка 2155](../source/scene/a14f5713a139cb.html#f45)

Модификаторы `const`

Возвращает кривую перехода (плавность) для определенной клавиши (см. встроенную математическую функцию `@GlobalScope.ease`).

<a id="entry-38b0254e20e3ef"></a>

### `track_get_key_value(track_idx: int, key_idx: int) → Variant`

[animation.cpp, строка 1895](../source/scene/a14f5713a139cb.html#f42)

Модификаторы `const`

Возвращает значение заданной клавиши в заданной дорожке.

<a id="entry-1128977f5af282"></a>

### `track_get_path(track_idx: int) → NodePath`

[animation.cpp, строка 1041](../source/scene/a14f5713a139cb.html#f11)

Модификаторы `const`

Получает путь к дорожке. Для получения дополнительной информации о формате пути см. [ метод track_set_path].

<a id="entry-d4a8938a1eeffe"></a>

### `track_get_type(track_idx: int) → int`

[animation.cpp, строка 1029](../source/scene/a14f5713a139cb.html#f9)

Модификаторы `const`

Перечисление результата `Animation.TrackType`

Получает тип дорожки.

<a id="entry-7c29c4f943d780"></a>

### `track_insert_key(track_idx: int, time: float, key: Variant, transition: float = 1) → int`

[animation.cpp, строка 1719](../source/scene/a14f5713a139cb.html#f40)

Вставляет общий ключ в указанный трек. Возвращает индекс ключа.

<a id="entry-9bbfdba6993c67"></a>

### `track_is_compressed(track_idx: int) → bool`

[animation.cpp, строка 2218](../source/scene/a14f5713a139cb.html#f46)

Модификаторы `const`

Возвращает `true`, если трек сжат, `false` в противном случае. См. также `compress`.

<a id="entry-08f693f8ec1081"></a>

### `track_is_enabled(track_idx: int) → bool`

[animation.cpp, строка 3880](../source/scene/a14f5713a139cb.html#f108)

Модификаторы `const`

Возвращает `true`, если трек с индексом `track_idx` включен.

<a id="entry-c463c5d7d6cee6"></a>

### `track_is_imported(track_idx: int) → bool`

[animation.cpp, строка 3869](../source/scene/a14f5713a139cb.html#f106)

Модификаторы `const`

Возвращает `true`, если указанная дорожка импортирована. В противном случае возвращает `false`.

<a id="entry-5a2d422d4cb790"></a>

### `track_move_down(track_idx: int) → void`

[animation.cpp, строка 3893](../source/scene/a14f5713a139cb.html#f110)

Перемещает дорожку вниз.

<a id="entry-11d7d4bad2d51b"></a>

### `track_move_to(track_idx: int, to_idx: int) → void`

[animation.cpp, строка 3901](../source/scene/a14f5713a139cb.html#f111)

Изменяет индексную позицию дорожки `track_idx` на ту, которая определена в `to_idx`.

<a id="entry-9e70ac65e5820c"></a>

### `track_move_up(track_idx: int) → void`

[animation.cpp, строка 3885](../source/scene/a14f5713a139cb.html#f109)

Перемещает дорожку вверх.

<a id="entry-6fc6c52c303358"></a>

### `track_remove_key(track_idx: int, key_idx: int) → void`

[animation.cpp, строка 1465](../source/scene/a14f5713a139cb.html#f38)

Удаляет ключ по индексу из данной дорожки.

<a id="entry-74b902dc07ee66"></a>

### `track_remove_key_at_time(track_idx: int, time: float) → void`

[animation.cpp, строка 1459](../source/scene/a14f5713a139cb.html#f37)

Удаляет ключ в `time` в указанном треке.

<a id="entry-4bd7e8440414e1"></a>

### `track_set_enabled(track_idx: int, enabled: bool) → void`

[animation.cpp, строка 3874](../source/scene/a14f5713a139cb.html#f107)

Включает/отключает данную дорожку. По умолчанию дорожки включены.

<a id="entry-feb25e5579939d"></a>

### `track_set_imported(track_idx: int, imported: bool) → void`

[animation.cpp, строка 3864](../source/scene/a14f5713a139cb.html#f105)

Устанавливает, импортирован ли данная дорожка.

<a id="entry-bab2d32f171fff"></a>

### `track_set_interpolation_loop_wrap(track_idx: int, interpolation: bool) → void`

[animation.cpp, строка 1081](../source/scene/a14f5713a139cb.html#f17)

Если `true`, дорожка с `track_idx` завершает цикл интерполяции.

<a id="entry-b5bc9d809040b7"></a>

### `track_set_interpolation_type(track_idx: int, interpolation: int) → void`

[animation.cpp, строка 1070](../source/scene/a14f5713a139cb.html#f15)

Аргумент `interpolation` · Перечисление `Animation.InterpolationType`

Устанавливает тип интерполяции заданного трека.

<a id="entry-213912307dab2f"></a>

### `track_set_key_time(track_idx: int, key_idx: int, time: float) → void`

[animation.cpp, строка 2060](../source/scene/a14f5713a139cb.html#f44)

Устанавливает время существующего ключа.

<a id="entry-687eee4290f8fe"></a>

### `track_set_key_transition(track_idx: int, key_idx: int, transition: float) → void`

[animation.cpp, строка 2347](../source/scene/a14f5713a139cb.html#f48)

Устанавливает кривую перехода (плавность) для определенной клавиши (см. встроенную математическую функцию `@GlobalScope.ease`).

<a id="entry-3a7aa7b0e9dafb"></a>

### `track_set_key_value(track_idx: int, key: int, value: Variant) → void`

[animation.cpp, строка 2245](../source/scene/a14f5713a139cb.html#f47)

Устанавливает значение существующего ключа.

<a id="entry-2d2418790126c2"></a>

### `track_set_path(track_idx: int, path: NodePath) → void`

[animation.cpp, строка 1034](../source/scene/a14f5713a139cb.html#f10)

Устанавливает путь дорожки. Пути должны быть допустимыми путями дерева сцены к узлу и должны быть указаны, начиная с `AnimationMixer.root_node`, который будет воспроизводить анимацию. Дорожки, которые управляют свойствами или костями, должны добавлять свое имя после пути, разделенного `":"`. 
Например, `"character/skeleton:ankle"` или `"character/mesh:transform/local"`.

<a id="entry-211d6d8975d55e"></a>

### `track_swap(track_idx: int, with_idx: int) → void`

[animation.cpp, строка 3916](../source/scene/a14f5713a139cb.html#f112)

Меняет индексную позицию дорожки `track_idx` на дорожку `with_idx`.

<a id="entry-0b7bc3df2978dd"></a>

### `value_track_get_update_mode(track_idx: int) → int`

[animation.cpp, строка 2753](../source/scene/a14f5713a139cb.html#f63)

Модификаторы `const`

Перечисление результата `Animation.UpdateMode`

Возвращает режим обновления дорожки значений.

<a id="entry-c0e64cdeb73ea0"></a>

### `value_track_interpolate(track_idx: int, time_sec: float, backward: bool = false) → Variant`

[animation.cpp, строка 2723](../source/scene/a14f5713a139cb.html#f61)

Модификаторы `const`

Возвращает интерполированное значение в указанное время (в секундах). `track_idx` должен быть индексом значения track.
`backward` в основном влияет на направление извлечения ключа track с `UPDATE_DISCRETE`, преобразованным `AnimationMixer.ANIMATION_CALLBACK_MODE_DISCRETE_FORCE_CONTINUOUS` для соответствия результату с `track_find_key`.

<a id="entry-2bfe11e7232ce0"></a>

### `value_track_set_update_mode(track_idx: int, mode: int) → void`

[animation.cpp, строка 2740](../source/scene/a14f5713a139cb.html#f62)

Аргумент `mode` · Перечисление `Animation.UpdateMode`

Устанавливает режим обновления дорожки значений.

## Свойства

<a id="entry-71ee96fe73732d"></a>

### `capture_included`

Тип `bool` · Чтение `is_capture_included` · По умолчанию `false`

Возвращает `true`, если трек захвата включен. Это кэшированное значение только для чтения для производительности.

<a id="entry-6de1d0feaf835e"></a>

### `length`

Тип `float` · Запись `set_length` · Чтение `get_length` · По умолчанию `1.0`

Общая длина анимации (в секундах).
**Замечание:** Длина не ограничена последним ключом, так как он может находиться до или после конца для обеспечения корректной интерполяции и зацикливания.

<a id="entry-814f2c14f2afa2"></a>

### `loop_mode`

Тип `int` · Запись `set_loop_mode` · Чтение `get_loop_mode` · Перечисление `Animation.LoopMode` · По умолчанию `0`

Определяет поведение обоих концов временной шкалы анимации во время её воспроизведения. Это указывает, следует ли перезапускать анимацию и как это сделать, а также используется для корректной интерполяции циклов анимации.

<a id="entry-589dd38e5c32b1"></a>

### `step`

Тип `float` · Запись `set_step` · Чтение `get_step` · По умолчанию `0.033333335`

Значение шага анимации.

## Константы и перечисления

<a id="entry-78038d768bb407"></a>

### `TYPE_VALUE`

Значение `0` · Перечисление `TrackType`

Значение отслеживает заданные значения в свойствах узла, но только те, которые можно интерполировать. Для 3D-позиции/вращения/масштаба рекомендуется использовать выделенных дорожек треков `TYPE_POSITION_3D`, `TYPE_ROTATION_3D` и `TYPE_SCALE_3D` вместо `TYPE_VALUE` по соображениям производительности.

<a id="entry-26f8f0babf0f28"></a>

### `TYPE_POSITION_3D`

Значение `1` · Перечисление `TrackType`

Трехмерная дорожка положения (значения хранятся в [Vector3](type-Vector3.md)).

<a id="entry-add96dc408dfc7"></a>

### `TYPE_ROTATION_3D`

Значение `2` · Перечисление `TrackType`

Трехмерная дорожка вращения (значения хранятся в [Quaternion](type-Quaternion.md)s).

<a id="entry-5a956512298e15"></a>

### `TYPE_SCALE_3D`

Значение `3` · Перечисление `TrackType`

Дорожка 3D-масштаба (значения хранятся в [Vector3](type-Vector3.md)).

<a id="entry-ee2ae173a966cf"></a>

### `TYPE_BLEND_SHAPE`

Значение `4` · Перечисление `TrackType`

Орбита смешанной формы.

<a id="entry-87ae59366a27fd"></a>

### `TYPE_METHOD`

Значение `5` · Перечисление `TrackType`

Метод отслеживает вызовы функций с заданными аргументами для каждого ключа.

<a id="entry-d87deddbdaa9e3"></a>

### `TYPE_BEZIER`

Значение `6` · Перечисление `TrackType`

Дорожки Безье используются для интерполяции значения с использованием пользовательских кривых. Их также можно использовать для анимации подсвойств векторов и цветов (например, альфа-значение [Color](type-Color.md)).

<a id="entry-8aa7a0fa464bfe"></a>

### `TYPE_AUDIO`

Значение `7` · Перечисление `TrackType`

Аудиодорожки используются для воспроизведения аудиопотока с любым типом [AudioStreamPlayer](type-AudioStreamPlayer.md). Поток можно обрезать и предварительно просмотреть в анимации.

<a id="entry-4a2c7157be18e0"></a>

### `TYPE_ANIMATION`

Значение `8` · Перечисление `TrackType`

Анимационные дорожки воспроизводят анимацию в других узлах [AnimationPlayer](type-AnimationPlayer.md).

<a id="entry-663d916dffcbd9"></a>

### `INTERPOLATION_NEAREST`

Значение `0` · Перечисление `InterpolationType`

Без интерполяции (ближайшее значение).

<a id="entry-0da054743c3d0c"></a>

### `INTERPOLATION_LINEAR`

Значение `1` · Перечисление `InterpolationType`

Линейная интерполяция.

<a id="entry-2439b7db2f3318"></a>

### `INTERPOLATION_CUBIC`

Значение `2` · Перечисление `InterpolationType`

Кубическая интерполяция. Выглядит более гладко, чем линейная интерполяция, но интерполяция более затратна. Придерживайтесь `INTERPOLATION_LINEAR` для сложных 3D-анимаций, импортированных из внешнего программного обеспечения, даже если это требует использования более высокой частоты кадров анимации взамен.

<a id="entry-4837ae0dd9fe5e"></a>

### `INTERPOLATION_LINEAR_ANGLE`

Значение `3` · Перечисление `InterpolationType`

Линейная интерполяция с вращением по кратчайшему пути.
**Примечание:** Значение результата всегда нормализовано и может не совпадать со значением ключа.

<a id="entry-09f8b5260e0c85"></a>

### `INTERPOLATION_CUBIC_ANGLE`

Значение `4` · Перечисление `InterpolationType`

Кубическая интерполяция с вращением по кратчайшему пути.
**Примечание:** Значение результата всегда нормализовано и может не совпадать со значением ключа.

<a id="entry-7968c7d7135a16"></a>

### `UPDATE_CONTINUOUS`

Значение `0` · Перечисление `UpdateMode`

Обновляйте между ключевыми кадрами и сохраняйте значение.

<a id="entry-0c41b96329c3f6"></a>

### `UPDATE_DISCRETE`

Значение `1` · Перечисление `UpdateMode`

Обновление на ключевых кадрах.

<a id="entry-cb4f362976dec4"></a>

### `UPDATE_CAPTURE`

Значение `2` · Перечисление `UpdateMode`

То же, что и `UPDATE_CONTINUOUS`, но работает как флаг для захвата значения текущего объекта и выполнения интерполяции в некоторых методах. См. также `AnimationMixer.capture`, `AnimationPlayer.playback_auto_capture` и `AnimationPlayer.play_with_capture`.

<a id="entry-eedd0ea1c464cb"></a>

### `LOOP_NONE`

Значение `0` · Перечисление `LoopMode`

В обоих случаях воспроизведение анимации остановится.

<a id="entry-47ec00e0ca62eb"></a>

### `LOOP_LINEAR`

Значение `1` · Перечисление `LoopMode`

В обоих концах анимации она будет повторяться без изменения направления воспроизведения.

<a id="entry-0a37659d9d4d1d"></a>

### `LOOP_PINGPONG`

Значение `2` · Перечисление `LoopMode`

Повторяет воспроизведение и обратное воспроизведение в обоих концах анимации.

<a id="entry-66f03e69bb976e"></a>

### `LOOPED_FLAG_NONE`

Значение `0` · Перечисление `LoopedFlag`

Этот флаг указывает, что анимация выполняется без зацикливания.

<a id="entry-0397cd8850dc2f"></a>

### `LOOPED_FLAG_END`

Значение `1` · Перечисление `LoopedFlag`

Этот флаг указывает на то, что анимация достигла конца и сразу после обработки цикла.

<a id="entry-0aaaa902de56a7"></a>

### `LOOPED_FLAG_START`

Значение `2` · Перечисление `LoopedFlag`

Этот флаг указывает на то, что анимация достигла начала анимации и сразу после обработки цикла.

<a id="entry-7fdab1715647ce"></a>

### `FIND_MODE_NEAREST`

Значение `0` · Перечисление `FindMode`

Находит ближайший временной ключ.

<a id="entry-9a9b8151ddda44"></a>

### `FIND_MODE_APPROX`

Значение `1` · Перечисление `FindMode`

Находит только ключ с приблизительным временем.

<a id="entry-9cf25ea655fa6a"></a>

### `FIND_MODE_EXACT`

Значение `2` · Перечисление `FindMode`

Находит только ключ с соответствующим временем.

## Дополнительные методы в дампе Windows

<a id="entry-63e47b436a544d"></a>

### `set_length(time_sec: float) → void`

[animation.cpp, строка 3851](../source/scene/a14f5713a139cb.html#f103)

Записывает значение свойства `length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d2d4512ae953b4"></a>

### `get_length() → float`

[animation.h, строка 538](../source/scene/ee0e1b785aef2a.html#f15)

Возвращает значение свойства `length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f38b01242ef6f4"></a>

### `set_loop_mode(loop_mode: enum::Animation.LoopMode) → void`

[animation.cpp, строка 3859](../source/scene/a14f5713a139cb.html#f104)

Записывает значение свойства `loop_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-30ba45c45c7579"></a>

### `get_loop_mode() → enum::Animation.LoopMode`

[animation.h, строка 541](../source/scene/ee0e1b785aef2a.html#f16)

Возвращает значение свойства `loop_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d5d62f0a879768"></a>

### `set_step(size_sec: float) → void`

[animation.cpp, строка 3927](../source/scene/a14f5713a139cb.html#f113)

Записывает значение свойства `step`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d10f1ce50fee30"></a>

### `get_step() → float`

[animation.cpp, строка 3932](../source/scene/a14f5713a139cb.html#f114)

Возвращает значение свойства `step`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-b202f0126d8b34"></a>

### `is_capture_included() → bool`

[animation.cpp, строка 1008](../source/scene/a14f5713a139cb.html#f6)

Возвращает значение свойства `capture_included`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/animation.compat.inc](../source/scene/e8974313e4b613.html)
- [scene/resources/animation.cpp](../source/scene/a14f5713a139cb.html)
- [scene/resources/animation.h](../source/scene/ee0e1b785aef2a.html)
