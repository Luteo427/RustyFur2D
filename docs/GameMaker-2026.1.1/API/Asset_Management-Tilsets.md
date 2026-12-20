# Asset Management / Tilsets

[Алфавитный указатель](../Функции.md)

## tileset_get_info

`tileset_get_info(index)` → `Struct.TileSetInfo`

**Статус** — Pure=`true`.

Эта функция используется для извлечения информации о данном плитке.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMTileSet` | Обязательный | Индекс набора плиток, чтобы получить название. |

Подсказка имён компилятора — `tileset_get_info(tileset_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function is used to retrieve information about the given tileset.

`index` — The index of the tile set to get the name of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это возвращает информацию для страницы текстуры, которая генерируется для Tile Set при компилировании игры, так что некоторые значения (например, размеры, число колонок) могут отличаться во время работы по сравнению с текстурой исходного изображения, используемой для Tile Set.
- Возвращенный struct содержит следующие переменные:

[Карточка темы](../Темы/Asset_Management-Tilsets.md#p-971b6d125e56) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Tilsets/tileset_get_info.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Tilsets/tileset_get_info.htm)

## tileset_get_name

`tileset_get_name(index)` → `String`

**Статус** — Pure=`true`.

Эта функция возвращает имя как строку указанного набора плиток. Это имя указано для набора плиток в Asset Browser главном окне GameMaker.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `index` | `Asset.GMTileSet` | Обязательный | Индекс набора плиток, чтобы получить название. |

Подсказка имён компилятора — `tileset_get_name(tileset_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function will return the name as a string of the specified tile set. This name is the one that has been specified for the tile set in the Asset Browser of the main GameMaker window.

`index` — The index of the tile set to get the name of.

</details>

**Особенности применения**

- ПРИМЕЧАНИЕ Это всего лишь строки и не может использоваться для прямой ссылки на набор плиток - для этого вам нужен индекс плитки. Однако вы можете использовать эту строку, чтобы получить индекс набора плиток с помощью возвратной строки вместе с функцией asset_get_index.

[Карточка темы](../Темы/Asset_Management-Tilsets.md#p-0a28cf4ccf7e) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Tilsets/tileset_get_name.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Tilsets/tileset_get_name.htm)

## tileset_get_texture

`tileset_get_texture(tileset)` → `Pointer.Texture`

**Статус** — Pure=`true`.

Эта функция возвращает специальный указатель для страницы текстур плитки. Это значение может быть использовано в других производных функциях, в частности в 2D примитивных функциях, а также в GPU функций программы.

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tileset` | `Asset.GMTileSet` | Обязательный | Индекс набора плиток, который будет использоваться. |

Подсказка имён компилятора — `tileset_get_texture(tileset_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns a special pointer for the tile set texture page. This value can then be used in other draw functions, particularly in the 2D primitive functions, as well as the Shader functions.

`tileset` — The index of the tile set to use.

</details>

[Карточка темы](../Темы/Asset_Management-Tilsets.md#p-709e1f213219) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Tilsets/tileset_get_texture.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Tilsets/tileset_get_texture.htm)

## tileset_get_uvs

`tileset_get_uvs(tileset)` → `Array[Real]`

**Статус** — Pure=`true`.

Эта функция возвращает массив с координатами ультрафиолетового излучения и другими данными для текстуры данного набора плиток на странице текстуры. Функция возвращает массив со следующими 8 элементами: [0] = налево [1] = направо [2] = на правом [3] = количество пикселей, которые компилятор активов вырезал из плитки с левой стороны [5] = количество пикселей, которые компилятор актива вырезал из верхней стороны плитки [6] = нормализованная доля данных пикселя от первоначальной ширины плитки, которая была сохранена до страницы текстуры [7] = нормализованная процентная доля данных пикселя от первоначальной высоты набора плитки, которая была сохранена на странице текстур

| Аргумент | Тип | Передача | Назначение |
| --- | --- | --- | --- |
| `tileset` | `Asset.GMTileSet` | Обязательный | Индекс набора плиток, который будет использоваться. |

Подсказка имён компилятора — `tileset_get_uvs(tileset_id)`.

<details><summary>Оригинальные пояснения runtime для сверки терминов</summary>

This function returns an array with the UV coordinates and other data for the texture of the given tile set on the texture page. The function returns an array with the following 8 elements: [0] = left [1] = top [2] = right [3] = bottom [4] = amount of pixels the asset compiler has trimmed from the tile set left side [5] = amount of pixels the asset compiler has trimmed from the tile set top side [6] = normalised percentage of pixel data from the original tile set width that has been saved to the texture page [7] = normalised percentage of pixel data from the original tile set height that has been saved to the texture page

`tileset` — The index of the tile set to use.

</details>

**Особенности применения**

- Затем этот массив может использоваться для других функций рисования, особенно при работе в 3D или с использованием 2D примитивных функций, а также при работе с функциями программы GPU.

[Карточка темы](../Темы/Asset_Management-Tilsets.md#p-727a05555f0f) · [Руководство](https://manual.gamemaker.io/lts/en/GameMaker_Language/GML_Reference/Asset_Management/Tilsets/tileset_get_uvs.htm) · [Исходная страница](https://github.com/YoYoGames/GameMaker-Manual/blob/688131c0a0d7169793f366da6d83b1a1aca78461/Manual/contents/GameMaker_Language/GML_Reference/Asset_Management/Tilsets/tileset_get_uvs.htm)
