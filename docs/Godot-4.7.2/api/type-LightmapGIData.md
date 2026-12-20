# LightmapGIData

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [Resource](type-Resource.md) → [RefCounted](type-RefCounted.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/LightmapGIData.xml)

Содержит запеченную карту освещения и данные динамического зондирования объектов для [LightmapGI](type-LightmapGI.md).

[LightmapGIData](type-LightmapGIData.md) содержит запеченную карту освещения и данные динамического зондирования объектов для [LightmapGI](type-LightmapGI.md). Он заменяется каждый раз, когда карты освещения запекаются в [LightmapGI](type-LightmapGI.md).

core · Создание экземпляра через ClassDB доступно · Объект со счётчиком ссылок

## Методы

<a id="entry-1f65335b98c21f"></a>

### `add_user(path: NodePath, uv_scale: Rect2, slice_index: int, sub_instance: int) → void`

[lightmap_gi.cpp, строка 61](../source/scene/86960d0b338b8b.html#f0)

Добавляет объект, который считается запеченным в этом [LightmapGIData](type-LightmapGIData.md).

<a id="entry-c7eb4cedc7dfe9"></a>

### `clear_users() → void`

[lightmap_gi.cpp, строка 94](../source/scene/86960d0b338b8b.html#f6)

Добавляет объект, который считается запеченным в этом [LightmapGIData](type-LightmapGIData.md).

<a id="entry-13499c7d31f5de"></a>

### `get_user_count() → int`

[lightmap_gi.cpp, строка 70](../source/scene/86960d0b338b8b.html#f1)

Модификаторы `const`

Возвращает количество объектов, которые считаются запеченными в этом [LightmapGIData](type-LightmapGIData.md).

<a id="entry-72684f901cb84e"></a>

### `get_user_path(user_idx: int) → NodePath`

[lightmap_gi.cpp, строка 74](../source/scene/86960d0b338b8b.html#f2)

Модификаторы `const`

Возвращает [NodePath](type-NodePath.md) запеченного объекта по индексу `user_idx`.

<a id="entry-977aee358c3d3b"></a>

### `is_using_spherical_harmonics() → bool`

[lightmap_gi.cpp, строка 217](../source/scene/86960d0b338b8b.html#f20)

Модификаторы `const`

Если `true`, карты освещения запекались с информацией о направлении. См. также `LightmapGI.directional`.

<a id="entry-e35b2aa8f096b3"></a>

### `set_uses_spherical_harmonics(uses_spherical_harmonics: bool) → void`

[lightmap_gi.cpp, строка 212](../source/scene/86960d0b338b8b.html#f19)

Если `uses_spherical_harmonics` равен `true`, то движок обрабатывает данные карты освещения так, как будто они были запечены с информацией о направлении.
**Примечание:** Изменение этого значения на уже запеченных картах освещения не приведет к их повторному запеканию. Это означает, что внешний вид материала будет выглядеть некорректно, пока карты освещения не будут запечены снова, в этом случае заданное здесь значение отбрасывается, поскольку весь ресурс [LightmapGIData](type-LightmapGIData.md) заменяется картографом освещения.

## Свойства

<a id="entry-476bee6e598f0a"></a>

### `light_texture`

Тип `TextureLayered` · Запись `set_light_texture` · Чтение `get_light_texture`

Текстура атласа световой карты, созданная с помощью lightmapper.

**deprecated** Атлас карты освещения теперь может содержать несколько текстур. См. `lightmap_textures`.

<a id="entry-d8b6cfca9b97dc"></a>

### `lightmap_textures`

Тип `TextureLayered[]` · Запись `set_lightmap_textures` · Чтение `get_lightmap_textures` · По умолчанию `[]`

Текстуры атласа световых карт, созданные с помощью lightmapper.

<a id="entry-347b1cf28c0b83"></a>

### `shadowmask_textures`

Тип `TextureLayered[]` · Запись `set_shadowmask_textures` · Чтение `get_shadowmask_textures` · По умолчанию `[]`

Текстуры атласа теневой маски, созданные с помощью светового картографа.

## Константы и перечисления

<a id="entry-c3f02c040e3178"></a>

### `SHADOWMASK_MODE_NONE`

Значение `0` · Перечисление `ShadowmaskMode`

Shadowmasking отключен. При запекании световых карт не будет создана текстура shadowmask. Существующие текстуры shadowmask будут удалены при запекании.

<a id="entry-5103079fc49030"></a>

### `SHADOWMASK_MODE_REPLACE`

Значение `1` · Перечисление `ShadowmaskMode`

Shadowmasking включен. Направленные тени, которые находятся за пределами `DirectionalLight3D.directional_shadow_max_distance`, будут визуализированы с использованием текстуры shadowmask. Тени, которые находятся внутри диапазона, будут визуализированы исключительно с использованием теней в реальном времени. Этот режим позволяет получать более точные тени в реальном времени вблизи, без потенциального эффекта «размазывания», который может возникнуть при использовании карт освещения с большим размером текселя )texel (. Недостатком является то, что при быстром движении камеры переход между освещением в реальном времени и теневой маской может быть очевиден. Кроме того, объекты, у которых есть только тени, запеченные в теневой маске (и нет теней в реальном времени), не будут отображать никаких теней вблизи.

<a id="entry-7d139504c77bae"></a>

### `SHADOWMASK_MODE_OVERLAY`

Значение `2` · Перечисление `ShadowmaskMode`

Shadowmasking включен. Направленные тени будут визуализироваться с тенями в реальном времени, наложенными поверх текстуры теневой маски. Этот режим обеспечивает более плавные переходы теней при быстром движении камеры за счет потенциального эффекта размазывания направленных теней, которые находятся близко (из-за того, что тень в реальном времени смешивается с теневой маской низкого разрешения). Объекты, у которых есть только тени, запеченные в теневой маске (и нет теней в реальном времени), будут сохранять свои тени близко.

## Дополнительные методы в дампе Windows

<a id="entry-747c596d1bc5fa"></a>

### `set_lightmap_textures(light_textures: typedarray::TextureLayered) → void`

[lightmap_gi.cpp, строка 117](../source/scene/86960d0b338b8b.html#f9)

Записывает значение свойства `lightmap_textures`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-c8eaaace131f34"></a>

### `get_lightmap_textures() → typedarray::TextureLayered`

[lightmap_gi.cpp, строка 146](../source/scene/86960d0b338b8b.html#f10)

Возвращает значение свойства `lightmap_textures`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-074b978780cdda"></a>

### `set_shadowmask_textures(shadowmask_textures: typedarray::TextureLayered) → void`

[lightmap_gi.cpp, строка 150](../source/scene/86960d0b338b8b.html#f11)

Записывает значение свойства `shadowmask_textures`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-3e29e93e4f2678"></a>

### `get_shadowmask_textures() → typedarray::TextureLayered`

[lightmap_gi.cpp, строка 182](../source/scene/86960d0b338b8b.html#f12)

Возвращает значение свойства `shadowmask_textures`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-3761caf8e7754c"></a>

### `set_light_texture(light_texture: TextureLayered) → void`

[lightmap_gi.cpp, строка 320](../source/scene/86960d0b338b8b.html#f36)

Записывает значение свойства `light_texture`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-101b0c16b3c3b0"></a>

### `get_light_texture() → TextureLayered`

[lightmap_gi.cpp, строка 325](../source/scene/86960d0b338b8b.html#f37)

Возвращает значение свойства `light_texture`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/lightmap_gi.cpp](../source/scene/86960d0b338b8b.html)
