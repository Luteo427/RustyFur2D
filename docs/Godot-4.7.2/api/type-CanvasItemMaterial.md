# CanvasItemMaterial

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Material](type-Material.md) → [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CanvasItemMaterial.xml)

Материал для [CanvasItem](type-CanvasItem.md)-ов.

[CanvasItemMaterial](type-CanvasItemMaterial.md)-ы предоставляют средства изменения текстур, связанных с CanvasItem. Они специализируются на описании поведения смешивания и освещения для текстур. Используйте [ShaderMaterial](type-ShaderMaterial.md) для более полной настройки взаимодействия материала с [CanvasItem](type-CanvasItem.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Свойства

<a id="entry-7790a1e76886df"></a>

### `blend_mode`

Тип `int` · Запись `set_blend_mode` · Чтение `get_blend_mode` · Перечисление `CanvasItemMaterial.BlendMode` · По умолчанию `0`

Способ, которым рендеринг материала применяется к базовым текстурам.

<a id="entry-50afd2e2a7d366"></a>

### `light_mode`

Тип `int` · Запись `set_light_mode` · Чтение `get_light_mode` · Перечисление `CanvasItemMaterial.LightMode` · По умолчанию `0`

Способ, которым материал реагирует на освещение.

<a id="entry-9194f16e62cfc1"></a>

### `particles_anim_h_frames`

Тип `int` · Запись `set_particles_anim_h_frames` · Чтение `get_particles_anim_h_frames`

Количество столбцов в таблице спрайтов, назначенных как [Texture2D](type-Texture2D.md) для [GPUParticles2D](type-GPUParticles2D.md) или [CPUParticles2D](type-CPUParticles2D.md).
**Примечание:** Это свойство используется и отображается в редакторе только в том случае, если `particles_animation` имеет значение `true`.

<a id="entry-9df3953cecbae9"></a>

### `particles_anim_loop`

Тип `bool` · Запись `set_particles_anim_loop` · Чтение `get_particles_anim_loop`

Если `true`, анимация частиц будет зациклена.
**Примечание:** Это свойство используется и отображается в редакторе только в том случае, если `particles_animation` имеет значение `true`.

<a id="entry-d7424322cbe5ad"></a>

### `particles_anim_v_frames`

Тип `int` · Запись `set_particles_anim_v_frames` · Чтение `get_particles_anim_v_frames`

Количество строк в таблице спрайтов, назначенных как [Texture2D](type-Texture2D.md) для [GPUParticles2D](type-GPUParticles2D.md) или [CPUParticles2D](type-CPUParticles2D.md).
**Примечание:** Это свойство используется и отображается в редакторе только в том случае, если `particles_animation` имеет значение `true`.

<a id="entry-cc9ed7f4fb6328"></a>

### `particles_animation`

Тип `bool` · Запись `set_particles_animation` · Чтение `get_particles_animation` · По умолчанию `false`

Если `true`, включите функции анимации на основе спрайт-листа при назначении узлам [GPUParticles2D](type-GPUParticles2D.md) и [CPUParticles2D](type-CPUParticles2D.md). `ParticleProcessMaterial.anim_speed_max` или `CPUParticles2D.anim_speed_max` также должны быть установлены на положительное значение для воспроизведения анимации. 
Это свойство (и другие свойства `particles_anim_*`, которые зависят от него) не влияет на другие типы узлов.

## Константы и перечисления

<a id="entry-a214b6ec60154c"></a>

### `BLEND_MODE_MIX`

Значение `0` · Перечисление `BlendMode`

Режим смешивания. Предполагается, что цвета не зависят от значения альфа (непрозрачности).

<a id="entry-1ad924c24769e8"></a>

### `BLEND_MODE_ADD`

Значение `1` · Перечисление `BlendMode`

Аддитивный режим смешивания.

<a id="entry-3fba90c7bf608a"></a>

### `BLEND_MODE_SUB`

Значение `2` · Перечисление `BlendMode`

Режим вычитающего смешивания.

<a id="entry-44a889bc7509f5"></a>

### `BLEND_MODE_MUL`

Значение `3` · Перечисление `BlendMode`

Многократное смешивание.

<a id="entry-b0fe50b2598187"></a>

### `BLEND_MODE_PREMULT_ALPHA`

Значение `4` · Перечисление `BlendMode`

Режим смешивания. Предполагается, что цвета предварительно умножаются на значение альфа (непрозрачности).

<a id="entry-ff8e60e5a8d7f3"></a>

### `LIGHT_MODE_NORMAL`

Значение `0` · Перечисление `LightMode`

Визуализируйте материал, используя как светочувствительные, так и несветочувствительные свойства материала.

<a id="entry-dc77207e910e0b"></a>

### `LIGHT_MODE_UNSHADED`

Значение `1` · Перечисление `LightMode`

Визуализируйте материал так, как будто бы света нет.

<a id="entry-ed5f4aa7c7f1a1"></a>

### `LIGHT_MODE_LIGHT_ONLY`

Значение `2` · Перечисление `LightMode`

Визуализируйте материал так, как будто есть только свет.

## Дополнительные методы в дампе Windows

<a id="entry-8897b268617c6b"></a>

### `set_blend_mode(blend_mode: enum::CanvasItemMaterial.BlendMode) → void`

[canvas_item_material.cpp, строка 174](../source/scene/65211771e11ab6.html#f5)

Записывает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6a5b78da6799c0"></a>

### `get_blend_mode() → enum::CanvasItemMaterial.BlendMode`

[canvas_item_material.cpp, строка 179](../source/scene/65211771e11ab6.html#f6)

Возвращает значение свойства `blend_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-522d31bb1029c9"></a>

### `set_light_mode(light_mode: enum::CanvasItemMaterial.LightMode) → void`

[canvas_item_material.cpp, строка 183](../source/scene/65211771e11ab6.html#f7)

Записывает значение свойства `light_mode`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6074d07962844b"></a>

### `get_light_mode() → enum::CanvasItemMaterial.LightMode`

[canvas_item_material.cpp, строка 188](../source/scene/65211771e11ab6.html#f8)

Возвращает значение свойства `light_mode`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-4050f8a35daefc"></a>

### `set_particles_animation(particles_anim: bool) → void`

[canvas_item_material.cpp, строка 192](../source/scene/65211771e11ab6.html#f9)

Записывает значение свойства `particles_animation`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-b18fd4506bb5c0"></a>

### `get_particles_animation() → bool`

[canvas_item_material.cpp, строка 198](../source/scene/65211771e11ab6.html#f10)

Возвращает значение свойства `particles_animation`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-395a65181fd8a5"></a>

### `set_particles_anim_h_frames(frames: int) → void`

[canvas_item_material.cpp, строка 202](../source/scene/65211771e11ab6.html#f11)

Записывает значение свойства `particles_anim_h_frames`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-24583f9eac7436"></a>

### `get_particles_anim_h_frames() → int`

[canvas_item_material.cpp, строка 207](../source/scene/65211771e11ab6.html#f12)

Возвращает значение свойства `particles_anim_h_frames`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e70f939a3aeeb1"></a>

### `set_particles_anim_v_frames(frames: int) → void`

[canvas_item_material.cpp, строка 211](../source/scene/65211771e11ab6.html#f13)

Записывает значение свойства `particles_anim_v_frames`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c9f8184cd47e89"></a>

### `get_particles_anim_v_frames() → int`

[canvas_item_material.cpp, строка 216](../source/scene/65211771e11ab6.html#f14)

Возвращает значение свойства `particles_anim_v_frames`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-f5896c4c4bdbd7"></a>

### `set_particles_anim_loop(loop: bool) → void`

[canvas_item_material.cpp, строка 220](../source/scene/65211771e11ab6.html#f15)

Записывает значение свойства `particles_anim_loop`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2f4f4ae181bb22"></a>

### `get_particles_anim_loop() → bool`

[canvas_item_material.cpp, строка 225](../source/scene/65211771e11ab6.html#f16)

Возвращает значение свойства `particles_anim_loop`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/canvas_item_material.cpp](../source/scene/65211771e11ab6.html)
- [scene/resources/canvas_item_material.h](../source/scene/6ed5ce3ebc65da.html)
