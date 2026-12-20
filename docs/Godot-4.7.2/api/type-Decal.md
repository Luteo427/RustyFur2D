# Decal

[Указатель типов](README.md)

Наследование от ближайшего предка к корню — [VisualInstance3D](type-VisualInstance3D.md) → [Node3D](type-Node3D.md) → [Node](type-Node.md) → [Object](type-Object.md)

[Исходная карточка](https://github.com/godotengine/godot/blob/ed1daf0bf001b61586d9930840f2f1394092c079/doc/classes/Decal.xml)

Узел, который проецирует текстуру на [MeshInstance3D](type-MeshInstance3D.md).

[Decals]-ы используются для проецирования текстуры на [Mesh](type-Mesh.md) в сцене. Используйте Decals, чтобы добавить детали к сцене, не затрагивая базовую [Mesh](type-Mesh.md). Они часто используются для добавления выветривания к зданию, добавления грязи или ила на землю или добавления разнообразия к реквизиту. Decals можно перемещать в любое время, что делает их подходящими для таких вещей, как тени-капли или точки лазерного прицела.
Они сделаны из [AABB](type-AABB.md) и группы [Texture2D](type-Texture2D.md), определяющих [Color](type-Color.md), normal, ORM (окклюзия окружения, шероховатость, металлик) и излучение. Декали проецируются в пределах их [AABB](type-AABB.md), поэтому изменение ориентации декали влияет на направление, в котором они проецируются. По умолчанию декали проецируются вниз (т. е. от положительного Y к отрицательному Y).
[Texture2D](type-Texture2D.md)-ы, связанные с Decal, автоматически сохраняются в атласе текстур, который используется для рисования декалей, чтобы все декали можно было нарисовать одновременно. Godot использует кластеризованные декали, то есть они хранятся в кластерных данных и рисуются при рисовании сетки, а не рисуются как эффект постобработки после.
**Примечание:** Декали не могут влиять на прозрачность базового материала, независимо от его режима прозрачности (альфа-смешивание, альфа-ножницы, альфа-хеш, непрозрачный предварительный проход). Это означает, что полупрозрачные или прозрачные области материала останутся полупрозрачными или прозрачными, даже если на них нанесена непрозрачная декаль.
**Примечание:** Декали поддерживаются только в методах рендеринга Forward+ и Mobile, а не Compatibility. При использовании метода рендеринга Mobile на каждом ресурсе сетки может отображаться только 8 декалей. Попытка отобразить более 8 декалей на одном ресурсе сетки приведет к мерцанию декалей при движении камеры.
**Примечание:** При использовании метода рендеринга Mobile декали будут правильно влиять только на сетки, видимость AABB которых пересекается с AABB декали. Если используется шейдер для деформации сетки таким образом, что она выходит за пределы AABB, `GeometryInstance3D.extra_cull_margin` должен быть увеличен на сетке. В противном случае декаль может быть не видна на сетке.

core · Создание экземпляра через ClassDB доступно

## Методы

<a id="entry-c2dc0f52257a23"></a>

### `get_texture(type: int) → Texture2D`

[decal.cpp, строка 69](../source/scene/2c3d74a3df9db4.html#f3)

Модификаторы `const`

Аргумент `type` · Перечисление `Decal.DecalTexture`

Возвращает [Texture2D](type-Texture2D.md), связанный с указанным `DecalTexture`. Это удобный метод, в большинстве случаев вам следует обращаться к текстуре напрямую.
Например, вместо `albedo_tex = $Decal.get_texture(Decal.TEXTURE_ALBEDO)`, используйте `albedo_tex = $Decal.texture_albedo`.
Один случай, когда это лучше, чем прямой доступ к текстуре, — это когда вы хотите скопировать текстуры одной Decal в другую. Например:



```gdscript
for i in Decal.TEXTURE_MAX:
	$NewDecal.set_texture(i, $OldDecal.get_texture(i))
```




```csharp
for (int i = 0; i < (int)Decal.DecalTexture.Max; i++)
{
	GetNode<Decal>("NewDecal").SetTexture(i, GetNode<Decal>("OldDecal").GetTexture(i));
}
```

<a id="entry-ddfdac6abd4ac2"></a>

### `set_texture(type: int, texture: Texture2D) → void`

[decal.cpp, строка 47](../source/scene/2c3d74a3df9db4.html#f2)

Аргумент `type` · Перечисление `Decal.DecalTexture`

Устанавливает [Texture2D](type-Texture2D.md), связанный с указанным `DecalTexture`. Это удобный метод, в большинстве случаев вам следует обращаться к текстуре напрямую.
Например, вместо `$Decal.set_texture(Decal.TEXTURE_ALBEDO, albedo_tex)`, используйте `$Decal.texture_albedo = albedo_tex`.
Один случай, когда это лучше, чем прямой доступ к текстуре, — это когда вы хотите скопировать текстуры одной Decal в другую. Например:



```gdscript
for i in Decal.TEXTURE_MAX:
	$NewDecal.set_texture(i, $OldDecal.get_texture(i))
```




```csharp
for (int i = 0; i < (int)Decal.DecalTexture.Max; i++)
{
	GetNode<Decal>("NewDecal").SetTexture(i, GetNode<Decal>("OldDecal").GetTexture(i));
}
```

## Свойства

<a id="entry-caa5422a7feab0"></a>

### `albedo_mix`

Тип `float` · Запись `set_albedo_mix` · Чтение `get_albedo_mix` · По умолчанию `1.0`

Смешивает альбедо [Color](type-Color.md) декали с альбедо [Color](type-Color.md) базовой сетки. Это можно установить на `0.0`, чтобы создать декаль, которая влияет только на нормаль или ORM. В этом случае текстура альбедо все еще требуется, так как ее альфа-канал определит, где будут переопределены нормаль и ORM. См. также `modulate`.

<a id="entry-aab728b40d7920"></a>

### `cull_mask`

Тип `int` · Запись `set_cull_mask` · Чтение `get_cull_mask` · По умолчанию `1048575`

Указывает, на какой `VisualInstance3D.layers` будет проецироваться эта декаль. По умолчанию Decals влияет на все слои. Это используется, чтобы вы могли указать, какие типы объектов получают Decal, а какие нет. Это особенно полезно, чтобы вы могли гарантировать, что динамические объекты случайно не получат Decal, предназначенный для ландшафта под ними.

<a id="entry-511212fda3b335"></a>

### `distance_fade_begin`

Тип `float` · Запись `set_distance_fade_begin` · Чтение `get_distance_fade_begin` · По умолчанию `40.0` · keywords `lod_begin`

Расстояние от камеры, на котором декаль начинает исчезать (в 3D-единицах).

<a id="entry-31007e47c33780"></a>

### `distance_fade_enabled`

Тип `bool` · Запись `set_enable_distance_fade` · Чтение `is_distance_fade_enabled` · По умолчанию `false` · keywords `lod_enabled`

Если `true`, декали будут плавно исчезать при удалении от активной [Camera3D](type-Camera3D.md), начиная с `distance_fade_begin`. Декаль будет исчезать через `distance_fade_begin` + `distance_fade_length`, после чего она будет отбракована и вообще не отправлена в шейдер. Используйте это, чтобы уменьшить количество активных декалей в сцене и тем самым повысить производительность.

<a id="entry-7767d28848545d"></a>

### `distance_fade_length`

Тип `float` · Запись `set_distance_fade_length` · Чтение `get_distance_fade_length` · По умолчанию `10.0` · keywords `lod_length`

Расстояние, на котором декаль исчезает (в 3D-единицах). Декаль постепенно становится более прозрачной на этом расстоянии и полностью невидимой в конце. Более высокие значения приводят к более плавному переходу затухания, что больше подходит для случаев, когда камера движется быстро.

<a id="entry-a80e1e552dfd0e"></a>

### `emission_energy`

Тип `float` · Запись `set_emission_energy` · Чтение `get_emission_energy` · По умолчанию `1.0`

Множитель энергии для текстуры излучения. Это заставит декаль излучать свет с большей или меньшей интенсивностью, независимо от цвета альбедо. См. также `modulate`.

<a id="entry-11b87774280d6d"></a>

### `lower_fade`

Тип `float` · Запись `set_lower_fade` · Чтение `get_lower_fade` · По умолчанию `0.3`

Устанавливает кривую, по которой декаль будет исчезать по мере удаления поверхности от центра [AABB](type-AABB.md). Допустимы только положительные значения (отрицательные значения будут ограничены `0.0`). См. также `upper_fade`.

<a id="entry-0504083c2bc9ba"></a>

### `modulate`

Тип `Color` · Запись `set_modulate` · Чтение `get_modulate` · По умолчанию `Color(1, 1, 1, 1)` · keywords `color, colour`

Изменяет [Color](type-Color.md) декали, умножая цвета альбедо и излучения на это значение. Альфа-компонент учитывается только при умножении цвета альбедо, а не цвета излучения. См. также `emission_energy` и `albedo_mix`, чтобы изменить интенсивность излучения и альбедо независимо друг от друга.

<a id="entry-906750d32b090b"></a>

### `normal_fade`

Тип `float` · Запись `set_normal_fade` · Чтение `get_normal_fade` · По умолчанию `0.0`

Затемняет декаль, если угол между [AABB](type-AABB.md) декали и целевой поверхностью становится слишком большим. Значение `0` проецирует декаль независимо от угла, значение `1` ограничивает декаль поверхностями, которые почти перпендикулярны.
**Примечание:** Установка `normal_fade` на значение больше `0.0` имеет небольшие затраты производительности из-за дополнительных вычислений угла нормали.

<a id="entry-63160582f63405"></a>

### `size`

Тип `Vector3` · Запись `set_size` · Чтение `get_size` · По умолчанию `Vector3(2, 2, 2)`

Устанавливает размер [AABB](type-AABB.md), используемый наклейкой. Все размеры должны быть установлены на значение больше нуля (они будут ограничены `0.001`, если это не так). AABB изменяется от `-size/2` до `size/2`.
**Примечание:** Чтобы повысить эффективность отбраковки наклеек «твердой поверхности», установите их `upper_fade` и `lower_fade` на `0.0` и установите компонент Y `size` как можно ниже. Это уменьшит размер AABB наклеек, не влияя на их внешний вид.

<a id="entry-0138fbcda56b8b"></a>

### `texture_albedo`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

[Texture2D](type-Texture2D.md) с базовым [Color](type-Color.md) Decal. Либо это, либо `texture_emission` должно быть установлено, чтобы Decal был видимым. Используйте альфа-канал как маску, чтобы плавно смешать края decal с базовым объектом.
**Примечание:** В отличие от [BaseMaterial3D](type-BaseMaterial3D.md), режим фильтра которого можно настраивать для каждого материала, режим фильтра для текстур [Decal](type-Decal.md) устанавливается глобально с помощью `ProjectSettings.rendering/textures/decals/filter`.

<a id="entry-58dc000b07e5cd"></a>

### `texture_emission`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

[Texture2D](type-Texture2D.md) с излучением [Color](type-Color.md) Decal. Либо это, либо `texture_albedo` должно быть установлено, чтобы Decal был видимым. Используйте альфа-канал как маску, чтобы плавно смешать края decal с нижележащим объектом.
**Примечание:** В отличие от [BaseMaterial3D](type-BaseMaterial3D.md), режим фильтра которого можно настраивать для каждого материала, режим фильтра для текстур [Decal](type-Decal.md) устанавливается глобально с помощью `ProjectSettings.rendering/textures/decals/filter`.

<a id="entry-8e3cad729d2609"></a>

### `texture_normal`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

[Texture2D](type-Texture2D.md) с попиксельной картой нормалей для декали. Используйте это, чтобы добавить дополнительную детализацию к декалям.
**Примечание:** В отличие от [BaseMaterial3D](type-BaseMaterial3D.md), режим фильтра которого можно настраивать для каждого материала, режим фильтра для текстур [Decal](type-Decal.md) устанавливается глобально с помощью `ProjectSettings.rendering/textures/decals/filter`.
**Примечание:** Установка только этой текстуры не приведет к появлению видимой декали, так как `texture_albedo` также должен быть установлен. Чтобы создать декаль только для нормалей, загрузите текстуру альбедо в `texture_albedo` и установите `albedo_mix` на `0.0`. Альфа-канал текстуры альбедо будет использоваться для определения того, где должна быть переопределена карта нормалей базовой поверхности (и ее интенсивность).

<a id="entry-c8ae2ba9cc8e60"></a>

### `texture_orm`

Тип `Texture2D` · Запись `set_texture` · Чтение `get_texture`

[Texture2D](type-Texture2D.md) хранит параметры затенения окружающей среды, шероховатости и металличности для декали. Используйте это для добавления дополнительных деталей к декалям.
**Примечание:** В отличие от [BaseMaterial3D](type-BaseMaterial3D.md), режим фильтрации которого можно настраивать для каждого материала отдельно, режим фильтрации для текстур [Decal](type-Decal.md) устанавливается глобально с помощью `ProjectSettings.rendering/textures/decals/filter`.
**Примечание:** Установка только этой текстуры не приведет к появлению видимой декали, так как необходимо также установить `texture_albedo`. Чтобы создать декаль только с использованием ORM, загрузите текстуру альбедо в `texture_albedo` и установите `albedo_mix` в `0.0`. Альфа-канал текстуры альбедо будет использоваться для определения того, где следует переопределить карту ORM базовой поверхности (и ее интенсивность).
**Примечание:** Из-за технических ограничений изменение шероховатости поверхности с помощью `texture_orm` *не* влияет на отражения в экранном пространстве (`Environment.ssr_enabled`), отражения от [VoxelGI](type-VoxelGI.md) и отражения от SDFGI (`Environment.sdfgi_enabled`). Влияют только отражения от [ReflectionProbe](type-ReflectionProbe.md).

<a id="entry-94fe9a8384a6dc"></a>

### `upper_fade`

Тип `float` · Запись `set_upper_fade` · Чтение `get_upper_fade` · По умолчанию `0.3`

Устанавливает кривую, по которой декаль будет исчезать по мере удаления поверхности от центра [AABB](type-AABB.md). Допустимы только положительные значения (отрицательные значения будут ограничены `0.0`). См. также `lower_fade`.

## Константы и перечисления

<a id="entry-95f8e59e0a3db3"></a>

### `TEXTURE_ALBEDO`

Значение `0` · Перечисление `DecalTexture`

[Texture2D](type-Texture2D.md) соответствует `texture_albedo`.

<a id="entry-94544dc660919c"></a>

### `TEXTURE_NORMAL`

Значение `1` · Перечисление `DecalTexture`

[Texture2D](type-Texture2D.md) соответствует `texture_normal`.

<a id="entry-2670bf3db0f870"></a>

### `TEXTURE_ORM`

Значение `2` · Перечисление `DecalTexture`

[Texture2D](type-Texture2D.md) соответствует `texture_orm`.

<a id="entry-21f1f29d268b59"></a>

### `TEXTURE_EMISSION`

Значение `3` · Перечисление `DecalTexture`

[Texture2D](type-Texture2D.md) соответствует `texture_emission`.

<a id="entry-e6a47ae4a717d0"></a>

### `TEXTURE_MAX`

Значение `4` · Перечисление `DecalTexture`

Максимальный размер перечисления `DecalTexture`.

## Дополнительные методы в дампе Windows

<a id="entry-eca9fb94fea0f3"></a>

### `set_size(size: Vector3) → void`

[decal.cpp, строка 37](../source/scene/2c3d74a3df9db4.html#f0)

Записывает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2ec199b3361a6a"></a>

### `get_size() → Vector3`

[decal.cpp, строка 43](../source/scene/2c3d74a3df9db4.html#f1)

Возвращает значение свойства `size`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-998c8d08a931d5"></a>

### `set_emission_energy(energy: float) → void`

[decal.cpp, строка 74](../source/scene/2c3d74a3df9db4.html#f4)

Записывает значение свойства `emission_energy`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-1872ce9962ebfa"></a>

### `get_emission_energy() → float`

[decal.cpp, строка 79](../source/scene/2c3d74a3df9db4.html#f5)

Возвращает значение свойства `emission_energy`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e9132af443cac6"></a>

### `set_albedo_mix(energy: float) → void`

[decal.cpp, строка 83](../source/scene/2c3d74a3df9db4.html#f6)

Записывает значение свойства `albedo_mix`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cef6454cc43243"></a>

### `get_albedo_mix() → float`

[decal.cpp, строка 88](../source/scene/2c3d74a3df9db4.html#f7)

Возвращает значение свойства `albedo_mix`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-66361d85857c16"></a>

### `set_modulate(color: Color) → void`

[decal.cpp, строка 119](../source/scene/2c3d74a3df9db4.html#f14)

Записывает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-cdc3011fb29cbd"></a>

### `get_modulate() → Color`

[decal.cpp, строка 124](../source/scene/2c3d74a3df9db4.html#f15)

Возвращает значение свойства `modulate`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-68835c3772307c"></a>

### `set_upper_fade(fade: float) → void`

[decal.cpp, строка 92](../source/scene/2c3d74a3df9db4.html#f8)

Записывает значение свойства `upper_fade`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-816ddf42f38611"></a>

### `get_upper_fade() → float`

[decal.cpp, строка 97](../source/scene/2c3d74a3df9db4.html#f9)

Возвращает значение свойства `upper_fade`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-92854aede4492d"></a>

### `set_lower_fade(fade: float) → void`

[decal.cpp, строка 101](../source/scene/2c3d74a3df9db4.html#f10)

Записывает значение свойства `lower_fade`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-d7caebfcef8f2e"></a>

### `get_lower_fade() → float`

[decal.cpp, строка 106](../source/scene/2c3d74a3df9db4.html#f11)

Возвращает значение свойства `lower_fade`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-2b4ee20763ec32"></a>

### `set_normal_fade(fade: float) → void`

[decal.cpp, строка 110](../source/scene/2c3d74a3df9db4.html#f12)

Записывает значение свойства `normal_fade`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-2de9f75a4c783a"></a>

### `get_normal_fade() → float`

[decal.cpp, строка 115](../source/scene/2c3d74a3df9db4.html#f13)

Возвращает значение свойства `normal_fade`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-e0fa74f31d0dc1"></a>

### `set_enable_distance_fade(enable: bool) → void`

[decal.cpp, строка 128](../source/scene/2c3d74a3df9db4.html#f16)

Записывает значение свойства `distance_fade_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7e781f6b5a8683"></a>

### `is_distance_fade_enabled() → bool`

[decal.cpp, строка 134](../source/scene/2c3d74a3df9db4.html#f17)

Возвращает значение свойства `distance_fade_enabled`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-11ecc7f1a0ebff"></a>

### `set_distance_fade_begin(distance: float) → void`

[decal.cpp, строка 138](../source/scene/2c3d74a3df9db4.html#f18)

Записывает значение свойства `distance_fade_begin`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-39ebc067ae52ef"></a>

### `get_distance_fade_begin() → float`

[decal.cpp, строка 143](../source/scene/2c3d74a3df9db4.html#f19)

Возвращает значение свойства `distance_fade_begin`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-83712e2e36b5dc"></a>

### `set_distance_fade_length(distance: float) → void`

[decal.cpp, строка 147](../source/scene/2c3d74a3df9db4.html#f20)

Записывает значение свойства `distance_fade_length`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-7e1475f84a3c02"></a>

### `get_distance_fade_length() → float`

[decal.cpp, строка 152](../source/scene/2c3d74a3df9db4.html#f21)

Возвращает значение свойства `distance_fade_length`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

<a id="entry-35b0e2c075fce6"></a>

### `set_cull_mask(mask: int) → void`

[decal.cpp, строка 156](../source/scene/2c3d74a3df9db4.html#f22)

Записывает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

<a id="entry-6953e01013d012"></a>

### `get_cull_mask() → int`

[decal.cpp, строка 162](../source/scene/2c3d74a3df9db4.html#f23)

Возвращает значение свойства `cull_mask`. Ограничения и смысл значения приведены в описании свойства выше.

Модификаторы · const

## Реализация в исходниках

- [scene/3d/decal.cpp](../source/scene/2c3d74a3df9db4.html)
