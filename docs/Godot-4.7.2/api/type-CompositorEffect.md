# CompositorEffect

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/CompositorEffect.xml)

Этот ресурс позволяет создавать индивидуальный эффект рендеринга.

Этот ресурс определяет пользовательский эффект рендеринга, который может быть применен к [Viewport](type-Viewport.md) через [Environment](type-Environment.md) видовых экранов. Вы можете реализовать обратный вызов, который вызывается во время рендеринга на заданном этапе конвейера рендеринга и позволяет вставлять дополнительные проходы. Обратите внимание, что этот обратный вызов происходит в потоке рендеринга. CompositorEffect — это абстрактный базовый класс, который должен быть расширен для реализации определенной логики рендеринга.

**experimental** Реализация может измениться, поскольку со временем внутренние механизмы рендеринга будут раскрыты.

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Руководства

- [The Compositor](../manual/tutorials/rendering/compositor.html)

## Методы

<a id="entry-ae3826c4d66ef4"></a>

### `_render_callback(effect_callback_type: int, render_data: RenderData) → void`

Модификаторы `virtual`

Реализуйте эту функцию с помощью своего пользовательского кода рендеринга. `effect_callback_type` всегда должен соответствовать типу обратного вызова эффекта, указанному вами в `effect_callback_type`. `render_data` предоставляет доступ к состоянию рендеринга, он действителен только во время рендеринга и не должен сохраняться.

## Свойства

<a id="entry-7feb197384f8a4"></a>

### `access_resolved_color`

Тип `bool` · Запись `set_access_resolved_color` · Чтение `get_access_resolved_color`

Если `true` и MSAA включен, это вызовет разрешение буфера цвета перед запуском эффекта.
**Примечание:** В `_render_callback` для доступа к разрешенному буферу используйте:


```
var render_scene_buffers = render_data.get_render_scene_buffers()
var color_buffer = render_scene_buffers.get_texture("render_buffers", "color")
```

<a id="entry-231c08247f707c"></a>

### `access_resolved_depth`

Тип `bool` · Запись `set_access_resolved_depth` · Чтение `get_access_resolved_depth`

Если `true` и MSAA включен, это запустит разрешение буфера глубины перед запуском эффекта.
**Примечание:** В `_render_callback` для доступа к разрешенному буферу используйте:


```
var render_scene_buffers = render_data.get_render_scene_buffers()
var depth_buffer = render_scene_buffers.get_texture("render_buffers", "depth")
```

<a id="entry-1780c7630c11bb"></a>

### `effect_callback_type`

Тип `int` · Запись `set_effect_callback_type` · Чтение `get_effect_callback_type` · Перечисление `CompositorEffect.EffectCallbackType`

Тип реализуемого эффекта определяет, на каком этапе рендеринга будет вызван обратный вызов.

<a id="entry-deabdbe1f96d83"></a>

### `enabled`

Тип `bool` · Запись `set_enabled` · Чтение `get_enabled`

Если `true`, этот эффект рендеринга применяется к любой области просмотра, к которой он добавлен.

<a id="entry-468fdefbca76ca"></a>

### `needs_motion_vectors`

Тип `bool` · Запись `set_needs_motion_vectors` · Чтение `get_needs_motion_vectors`

Если `true`, это запускает вычисление векторов движения во время непрозрачного состояния рендеринга.
**Примечание:** В `_render_callback` для доступа к буферу векторов движения используйте:


```
var render_scene_buffers = render_data.get_render_scene_buffers()
var motion_buffer = render_scene_buffers.get_velocity_texture()
```

<a id="entry-858f8e76e2f5ac"></a>

### `needs_normal_roughness`

Тип `bool` · Запись `set_needs_normal_roughness` · Чтение `get_needs_normal_roughness`

Если `true`, это запускает вывод данных нормали и шероховатости во время нашего предварительного прохода глубины, применимо только для рендерера Forward+.
**Примечание:** В `_render_callback` для доступа к буферу шероховатости используйте:


```
var render_scene_buffers = render_data.get_render_scene_buffers()
var roughness_buffer = render_scene_buffers.get_texture("forward_clustered", "normal_roughness")
```


Необработанный буфер нормалей и шероховатости хранится в оптимизированном формате, отличном от того, который доступен в пространственных шейдерах. При сэмплировании буфера необходимо применить функцию преобразования. Используйте эту функцию, скопированную от [сюда](https://github.com/godotengine/godot/blob/da5f39889f155658cef7f7ec3cc1abb94e17d815/servers/rendering/renderer_rd/shaders/forward_clustered/scene_forward_clustered_inc.glsl#L334-L341):


```
vec4 normal_roughness_compatibility(vec4 p_normal_roughness) {
	float roughness = p_normal_roughness.w;
	if (roughness > 0.5) {
		roughness = 1.0 - roughness;
	}
	roughness /= (127.0 / 255.0);
	return vec4(normalize(p_normal_roughness.xyz * 2.0 - 1.0) * 0.5 + 0.5, roughness);
}
```

<a id="entry-a3bf7256065e26"></a>

### `needs_separate_specular`

Тип `bool` · Запись `set_needs_separate_specular` · Чтение `get_needs_separate_specular`

Если `true`, это запускает рендеринг зеркальных данных в отдельный буфер и их объединение после применения эффектов, применимо только для рендерера Forward+.

## Константы и перечисления

<a id="entry-d9f0947f63157e"></a>

### `EFFECT_CALLBACK_TYPE_PRE_OPAQUE`

Значение `0` · Перечисление `EffectCallbackType`

Обратный вызов выполняется перед нашим проходом рендеринга непрозрачности, но после предварительного прохода глубины (если применимо).

<a id="entry-83402b7a56a325"></a>

### `EFFECT_CALLBACK_TYPE_POST_OPAQUE`

Значение `1` · Перечисление `EffectCallbackType`

Обратный вызов выполняется после прохода рендеринга непрозрачности, но до рендеринга неба.

<a id="entry-5f4fe1256951fa"></a>

### `EFFECT_CALLBACK_TYPE_POST_SKY`

Значение `2` · Перечисление `EffectCallbackType`

Обратный вызов вызывается после того, как наше небо отрисовано, но до создания наших обратных буферов (и, если они включены, до подповерхностного рассеивания и/или отражений в пространстве экрана).

<a id="entry-3bcfdcd4b5927d"></a>

### `EFFECT_CALLBACK_TYPE_PRE_TRANSPARENT`

Значение `3` · Перечисление `EffectCallbackType`

Обратный вызов выполняется до прохода прозрачного рендеринга, но после того, как небо отрисовано и мы создали обратные буферы.

<a id="entry-112a512fdb8697"></a>

### `EFFECT_CALLBACK_TYPE_POST_TRANSPARENT`

Значение `4` · Перечисление `EffectCallbackType`

Обратный вызов выполняется после прохода прозрачного рендеринга, но до любых встроенных эффектов постобработки и вывода на нашу цель рендеринга.

<a id="entry-25e2502ed7dedf"></a>

### `EFFECT_CALLBACK_TYPE_MAX`

Значение `5` · Перечисление `EffectCallbackType`

Представляет размер перечисления `EffectCallbackType`.

## Дополнительные методы в дампе Windows

<a id="entry-79adac1f00b6c8"></a>

### `set_enabled(enabled: bool) → void`

[compositor.cpp, строка 98](../source/scene/9eabae9cda0175.html#f3)

Записывает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-4c0b0d1ea170c2"></a>

### `get_enabled() → bool`

[compositor.cpp, строка 107](../source/scene/9eabae9cda0175.html#f4)

Возвращает значение свойства `enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-57f663838460ce"></a>

### `set_effect_callback_type(effect_callback_type: enum::CompositorEffect.EffectCallbackType) → void`

[compositor.cpp, строка 111](../source/scene/9eabae9cda0175.html#f5)

Записывает значение свойства `effect_callback_type`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8c78b03dcbdedd"></a>

### `get_effect_callback_type() → enum::CompositorEffect.EffectCallbackType`

[compositor.cpp, строка 122](../source/scene/9eabae9cda0175.html#f6)

Возвращает значение свойства `effect_callback_type`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-62f35a8b8fbe1a"></a>

### `set_access_resolved_color(enable: bool) → void`

[compositor.cpp, строка 126](../source/scene/9eabae9cda0175.html#f7)

Записывает значение свойства `access_resolved_color`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2c265dba21a2a4"></a>

### `get_access_resolved_color() → bool`

[compositor.cpp, строка 135](../source/scene/9eabae9cda0175.html#f8)

Возвращает значение свойства `access_resolved_color`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-d6e45ce9832365"></a>

### `set_access_resolved_depth(enable: bool) → void`

[compositor.cpp, строка 139](../source/scene/9eabae9cda0175.html#f9)

Записывает значение свойства `access_resolved_depth`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-80ca0d7961ec55"></a>

### `get_access_resolved_depth() → bool`

[compositor.cpp, строка 148](../source/scene/9eabae9cda0175.html#f10)

Возвращает значение свойства `access_resolved_depth`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-52f6da56d7087a"></a>

### `set_needs_motion_vectors(enable: bool) → void`

[compositor.cpp, строка 152](../source/scene/9eabae9cda0175.html#f11)

Записывает значение свойства `needs_motion_vectors`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-f7c1ac847d61df"></a>

### `get_needs_motion_vectors() → bool`

[compositor.cpp, строка 161](../source/scene/9eabae9cda0175.html#f12)

Возвращает значение свойства `needs_motion_vectors`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-5069b8e51e9569"></a>

### `set_needs_normal_roughness(enable: bool) → void`

[compositor.cpp, строка 165](../source/scene/9eabae9cda0175.html#f13)

Записывает значение свойства `needs_normal_roughness`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-38470dd221e1ec"></a>

### `get_needs_normal_roughness() → bool`

[compositor.cpp, строка 174](../source/scene/9eabae9cda0175.html#f14)

Возвращает значение свойства `needs_normal_roughness`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-a59bdb468c242e"></a>

### `set_needs_separate_specular(enable: bool) → void`

[compositor.cpp, строка 178](../source/scene/9eabae9cda0175.html#f15)

Записывает значение свойства `needs_separate_specular`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-8b30e47f74e90f"></a>

### `get_needs_separate_specular() → bool`

[compositor.cpp, строка 187](../source/scene/9eabae9cda0175.html#f16)

Возвращает значение свойства `needs_separate_specular`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/resources/compositor.cpp](../source/scene/9eabae9cda0175.html)
- [scene/resources/compositor.h](../source/scene/cb25e90a22e0ca.html)
