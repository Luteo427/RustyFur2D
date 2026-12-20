# Asset Management / Assets And Tags

[Алфавитный указатель](../Функции.md)

## asset_add_tags

`asset_add_tags(name_or_index, tags, [asset_type])` → `Bool`

**Статус** — Pure=`false`.

Эта функция добавляет одну или несколько строк метки к любому активу из Asset Browser. Вы поставляете либо имя актива (в виде строки), либо его индекс актива, а также либо одну строки метки, либо массив, где каждый элемент является одной строки метки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name_or_index` | `String,Asset` | Обязательный | Название актива (строки) или его индексная стоимость (количество). |
| `tags` | `String,Array[String]` | Обязательный | Единая строка метки актива или массив с различными метками актива. |
| `asset_type` | `Constant.AssetType` | Необязательный | Тип актива для установки метки используется только при представлении индекса для первого аргумента. |

Подсказка имён компилятора — `asset_add_tags(asset_name_or_id,tags,[asset_type])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function adds one or more tag strings to any asset from the Asset Browser. You supply either the asset name (as a string) or its asset index, as well as either a single tag string or an array where each item is a single tag string.

`name_or_index` — The name of the asset (a string) or its index value (an integer).

`tags` — A single asset tag string or an array with various asset tags.

`asset_type` — OPTIONAL! The type of asset to set the tags on, only used when supplying an index for the first argument.

</details>

**Особенности применения**

- Вы поставляете либо имя актива (в виде строки), либо его идентификатор, а также либо одну строчку метки или массив, где каждый элемент является одной строки метки.
- Если вы предлагаете номер индекса активов (налог), то вам необходимо будет представить аргумент о факультативном типе актива (константа), поскольку активы различных типов могут иметь один и тот же индекс, даже если они не могут иметь одно и то же имя.
- Если функция преуспеет в добавлении тега(ей), она вернется true, а в противном случае возвратит false.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-67d161c13318) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_add_tags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_add_tags.htm)

## asset_clear_tags

`asset_clear_tags(name_or_index, [asset_type])` → `Bool`

**Статус** — Pure=`false`.

Эта функция очищает все метки, присутствующие на данном активе, от Asset Browser и возвращает, были ли какие-либо метки удалены. Вы подаете либо имя актива (в виде строки), либо его индекс активов, и если вы предлагаете стоимость индекса активов, то вам необходимо будет представить аргумент о факультативном типе актива (константа), поскольку активы различных типов могут иметь один и тот же индекс, даже если они не могут иметь одно и то же имя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name_or_index` | `String,Asset` | Обязательный | Название актива (строки) или его индексная стоимость (количество). |
| `asset_type` | `Constant.AssetType` | Необязательный | Тип актива, который должен очистить от метки, используется только при представлении индекса для первого аргумента. |

Подсказка имён компилятора — `asset_clear_tags(asset_name_or_id,[asset_type])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function clears all tags present on the given asset from the Asset Browser and returns whether any tags were removed. You supply either the asset name (as a string) or its asset index, and if you supply an asset index value, then you will need to supply the optional asset type argument (a constant), as assets of different types can have the same index, even though they cannot have the same name.

`name_or_index` — The name of the asset (a string) or its index value (an integer).

`asset_type` — OPTIONAL! The type of asset to clear the tags from, only used when supplying an index for the first argument.

</details>

**Особенности применения**

- Если функция успешно очистит метки, она вернет true, а в противном случае вернёт false.
- Вы поставляете либо имя актива (в виде строки), либо его идентификатор.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-e4c52dbd3d1e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_clear_tags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_clear_tags.htm)

## asset_get_ids

`asset_get_ids(asset_type)` → `Array[Asset]`

**Статус** — Pure=`true`.

Эта функция возвращает массив, содержащий идентификаторы всех существующих активов данного типа.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `asset_type` | `Constant.AssetType` | Обязательный | Тип активов, которые могут быть получены. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns an array containing IDs of all existing assets of given type.

`asset_type` — The type of assets to retrieve an array of.

</details>

**Особенности применения**

- Примечание Возвращаемый массив содержит активы, которые вы добавили через Asset Browser, а также активы, которые вы добавили динамическо во время работы.
- ВО ВРЕМЯ "Автоматически удалять неиспользованные активы при сборе" (которые по умолчанию) возвращенный массив не будет содержать никаких активов, которые непосредственно не указаны в вашем проекте или помечены использованным тегом gml_pragma ("MarkTagAsused", &lt;tags&gt;).
- Примечание для типа актива asset_script функция возвращает как активы сценария (которые вы добавляете в Asset Browser), так и функции сценария, которые они содержат.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-722ce2caf028) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_get_ids.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_get_ids.htm)

## asset_get_index

`asset_get_index(name)` → `Asset`

**Статус** — Pure=`true`.

Эта функция получает идентификатор игрового актива по его имени. Если актив не найден, функция возвращает значение -1, в противном случае она возвращает идентификатор проверяемого актива.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name` | `String,Asset` | Обязательный | Название игрового актива для получения индекса (строки). |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the handle for a game asset from its name. If the asset is not found, the function will return a value of -1, otherwise it will return the handle for the asset being checked.

`name` — The name of the game asset to get the index of (a string).

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ При передаче идентификатора актива его номер индекса возвращается (по аналогии с передачей идентификатора в реальность).
- Если актив не найден, функция возвращает стоимость -1.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-fb6024af1aee) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_get_index.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_get_index.htm)

## asset_get_tags

`asset_get_tags(name_or_index, [asset_type])` → `Array[String]`

**Статус** — Pure=`true`.

Эта функция получает все метки, присвоенные активу, из Asset Browser. Вы подаете либо имя актива (как строки), либо его индекс активов, и функция возвращает набор меток для этого актива. Если метки не найдены или есть ошибка (т.е. имени не существует), то возвращенный массив будет пустым.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name_or_index` | `String,Asset` | Обязательный | Название актива (строки) или его индексная стоимость (количество). |
| `asset_type` | `Constant.AssetType` | Необязательный | Тип актива, который должен получить метки, используется только при представлении индекса для первого аргумента. |

Подсказка имён компилятора — `asset_get_tags(asset_name_or_id,[asset_type])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function retrieves all tags assigned to an asset from the Asset Browser. You supply either the asset name (as a string) or its asset index, and the function will return an array of tags for that asset. If no tags are found or there is an error (i.e.: the name string given doesn't exist) then the returned array will be empty.

`name_or_index` — The name of the asset (a string) or its index value (an integer).

`asset_type` — OPTIONAL! The type of asset to get the tags for, only used when supplying an index for the first argument.

</details>

**Особенности применения**

- Вы поставляете либо имя актива (в виде строки), либо его идентификатор, и функция возвращает набор меток для этого актива.
- Если вы предлагаете номер индекса активов (накладное положение), то вам потребуется представить аргумент о факультативном типе актива (константа), поскольку активы различных типов могут иметь один и тот же индекс, даже если они не могут иметь одно и то же имя или идентификатор.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-5c9e2a597bb5) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_get_tags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_get_tags.htm)

## asset_get_type

`asset_get_type(name_or_ref)` → `Constant.AssetType`

**Статус** — Pure=`true`.

Эта функция получает тип актива, на который ссылаются по его названию.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name_or_ref` | `String,Asset` | Обязательный | Название или ссылка на игровой актив для получения типа. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets the type of asset being referenced from its name.

`name_or_ref` — The name of or a reference to the game asset to get the type of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ к документу HTML.5, в котором будет включена ссылка на актив в эту функцию, всегда будет возвращен -1, поскольку ссылки на активы, указанные в документе HTML5, не содержат информации о типе активов.
- Одна из перечисленных ниже констант будет возвращена.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-45ce4103354a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_get_type.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_get_type.htm)

## asset_has_any_tag

`asset_has_any_tag(asset_name_or_id, tags, [asset_type])` → `Bool`

**Статус** — Pure=`true`.

Данная функция проверяет, если одна или несколько строк метки присвоены какому-либо активу из Asset Browser. Вы предлагаете либо имя актива (в виде строки), либо его индекс активов, а также одну строки метки или массив, где каждый элемент является одной строки метки. Если вы предлагаете значение индекса актива, вам нужно будет представить аргумент о факультативном типе актива (константа), поскольку активы различных типов могут иметь один и тот же индекс, даже если они не могут иметь одно и то же имя.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `asset_name_or_id` | `String,Asset` | Обязательный | Название актива (строки) или его индексная стоимость (количество). |
| `tags` | `String,Array[String]` | Обязательный | Единая строка метки актива или массив с различными метками актива. |
| `asset_type` | `Constant.AssetType` | Необязательный | Тип актива для проверки меток, используется только при представлении индекса для первого аргумента. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if one or more tag strings is assigned to any asset from the Asset Browser. You supply either the asset name (as a string) or its asset index, as well as either a single tag string or an array where each item is a single tag string. If you supply an asset index value, then you will need to supply the optional asset type argument (a constant), as assets of different types can have the same index, even though they cannot have the same name.

`asset_name_or_id` — The name of the asset (a string) or its index value (an integer).

`tags` — A single asset tag string or an array with various asset tags.

`asset_type` — OPTIONAL! The type of asset to check the tags for, only used when supplying an index for the first argument.

</details>

**Особенности применения**

- Вы поставляете либо имя актива (в виде строки), либо его идентификатор, а также либо одну строчку метки или массив, где каждый элемент является одной строки метки.
- Если вы предлагаете номер индекса активов (налог), то вам необходимо будет представить аргумент о факультативном типе актива (константа), поскольку активы различных типов могут иметь один и тот же индекс, даже если они не могут иметь одно и то же имя.
- Если функция успешно функционирует и один или несколько тегов присутствуют для актива, то в противном случае они вернут ложную информацию.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-dbb2b10cb9a3) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_has_any_tag.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_has_any_tag.htm)

## asset_has_tags

`asset_has_tags(name_or_index, tags, [asset_type])` → `Bool`

**Статус** — Pure=`true`.

Данная функция проверяет, если одна или несколько строк метки присвоены данному активу из Asset Browser. Вы поставляете либо имя актива (в виде строки), либо его индекс актива, а также либо одну строки метки, либо массив, где каждый элемент является единственной меткой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name_or_index` | `String,Asset` | Обязательный | Название актива (строки) или его индексная стоимость (количество). |
| `tags` | `String,Array[String]` | Обязательный | Единая строка метки актива или массив с различными метками актива. |
| `asset_type` | `Constant.AssetType` | Необязательный | Тип актива для проверки меток, используется только при представлении индекса для первого аргумента. |

Подсказка имён компилятора — `asset_has_tags(asset_name_or_id,tags,[asset_type])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function checks if one or more tag strings is assigned to the given asset from the Asset Browser. You supply either the asset name (as a string) or its asset index, as well as either a single tag string or an array where each item is a single tag string.

`name_or_index` — The name of the asset (a string) or its index value (an integer).

`tags` — A single asset tag string or an array with various asset tags.

`asset_type` — OPTIONAL! The type of asset to check the tags for, only used when supplying an index for the first argument.

</details>

**Особенности применения**

- Вы поставляете либо имя актива (в виде строки), либо его идентификатор, а также либо одну строчку метки или массив, где каждый элемент является одной строки метки.
- Если вы предлагаете номер индекса активов (налог), то вам необходимо будет представить аргумент о факультативном типе актива (константа), поскольку активы различных типов могут иметь один и тот же индекс, даже если они не могут иметь одно и то же имя.
- Если функция преуспеет и все указанные метки присутствуют для актива, то она возвратит true в противном случае она возвратит false.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-cf8eb2845a6a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_has_tags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_has_tags.htm)

## asset_remove_tags

`asset_remove_tags(name_or_index, tags, [asset_type])` → `Bool`

**Статус** — Pure=`false`.

Эта функция удаляет одну или несколько строк для любого актива из Asset Browser. Вы поставляете либо имя актива (в виде строки), либо его индекс активов, а также либо одну строки для метки, либо массив, где каждый элемент является одной строки для метки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `name_or_index` | `String,Asset` | Обязательный | Название актива (строки) или его индексная стоимость (количество). |
| `tags` | `String,Array[String]` | Обязательный | Единая строка метки актива или массив с различными метками актива. |
| `asset_type` | `Constant.AssetType` | Необязательный | Тип актива, который позволит удалить метки, используется только при представлении индекса для первого аргумента. |

Подсказка имён компилятора — `asset_remove_tags(asset_name_or_id,tags,[asset_type])`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function removes one or more tag strings to any asset from the Asset Browser. You supply either the asset name (as a string) or its asset index, as well as either a single tag string or an array where each item is a single tag string.

`name_or_index` — The name of the asset (a string) or its index value (an integer).

`tags` — A single asset tag string or an array with various asset tags.

`asset_type` — OPTIONAL! The type of asset to remove the tags from, only used when supplying an index for the first argument.

</details>

**Особенности применения**

- Вы поставляете либо имя актива (в виде строки), либо его идентификатор, а также либо одну строчку метки или массив, где каждый элемент является одной строки метки.
- Если вы предлагаете номер индекса активов (налог), то вам необходимо будет представить аргумент о факультативном типе актива (константа), поскольку активы различных типов могут иметь один и тот же индекс, даже если они не могут иметь одно и то же имя.
- Если функция успешно удалит тег(ы), она вернет true, а в противном случае возвратит false.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-2a1015e7faea) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_remove_tags.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/asset_remove_tags.htm)

## tag_get_asset_ids

`tag_get_asset_ids(tags, asset_type)` → `Array[Asset]`

**Статус** — Pure=`true`.

Эта функция получает все активы данного типа, которые имеют данные метки, которые им поручены. Вы поставляете либо один метку (как строки), либо массив, где каждый элемент в массиве является метками (как строки), а также тип актива для проверки.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tags` | `String,Array[String]` | Обязательный | Единая строка метки актива или массив с различными метками актива. |
| `asset_type` | `Constant.AssetType` | Обязательный | Постоянная категория активов (перечисленная выше) |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function gets all the assets of a given type that have the given tags assigned to them. You supply either a single tag (as a string) or an array, where each item in the array is a tag (as a string), as well as the type of asset to check.

`tags` — A single asset tag string or an array with various asset tags.

`asset_type` — An asset type constant (listed above)

</details>

**Особенности применения**

- ВО ВРЕМЯ "Автоматически удалять неиспользованные активы при сборе" (которые по умолчанию) возвращенный массив не будет содержать никаких активов, которые не были бы непосредственно упомянуты в вашем проекте или помечены использованным тегом gml_pragma ("MarkTagAssessed", &lt;tags&gt;).
- Функция возвращает массив, где каждый элемент в массиве будет являться единым идентификатором актива.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-ff9ab754e18a) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/tag_get_asset_ids.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/tag_get_asset_ids.htm)

## tag_get_assets

`tag_get_assets(tags)` → `Array[String]`

**Статус** — Pure=`true`.

Эта функция позволяет получить имена всех активов, которым присвоена тага или тег. Вы поставляете либо одну строчку тега, либо массив, где каждый элемент в массиве является теговой строкой.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tags` | `String,Array[String]` | Обязательный | Единая строка метки актива или массив с различными метками актива. |

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function retrieves the names of all assets that have been assigned the given tag or tags. You supply either a single tag string or an array, where each item in the array is a tag string.

`tags` — A single asset tag string or an array with various asset tags.

</details>

**Особенности применения**

- ВО ВРЕМЯ "Автоматически удалять неиспользованные активы при сборе" (которые по умолчанию) возвращенный массив не будет содержать никаких активов, которые непосредственно не указаны в вашем проекте или помечены использованным тегом gml_pragma ("MarkTagAsused", &lt;tags&gt;).
- Вы поставляете либо одну строки метки, либо array, где каждый элемент в массиве является меткой.

[Карточка темы](../Темы/Asset_Management-Assets_And_Tags.md#p-8c4c4cd6b3ed) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/tag_get_assets.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Assets_And_Tags/tag_get_assets.htm)
