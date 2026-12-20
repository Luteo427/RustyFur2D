# ConfigSettingsToolset

[Все модули](README.md)

## `` ConfigSettingsToolset:GetSectionPropertyValues ``

Возвращает текущие значения указанных свойств в виде объекта JSON.
Вызывает ошибку, если раздел не существует,
не имеет объекта настроек или не удаётся прочитать какое-либо запрошенное свойство.
@param ContainerName Название контейнера (например, «Проект»).
@param CategoryName Название категории (например, «Движок»).
@param SectionName Название раздела (например, «Общие»).
@param PropertyNames Названия считываемых свойств.
@return Возвращает объект JSON, сопоставляющий имена свойств с их текущими значениями, или пустая строка в случае сбоя.

`` /Script/ConfigSettingsToolset.ConfigSettingsToolset:GetSectionPropertyValues ``

## `` ConfigSettingsToolset:GetSectionSchema ``

Возвращает схему JSON, описывающую видимые пользователю свойства раздела настроек.
Схема сопоставляет каждое название свойства с его типом, описанием и ограничениями.
Вызывает ошибку, если раздел не существует или не имеет связанного объекта настроек
(например, если вместо него используется пользовательский виджет).
@param ContainerName Название контейнера (например, «Проект»).
@param CategoryName Название категории (например, «Движок»).
@param SectionName Название раздела (например, «Общие»).
@return Возвращает строку схемы JSON, описывающая свойства раздела, или пустая строка в случае сбоя.

`` /Script/ConfigSettingsToolset.ConfigSettingsToolset:GetSectionSchema ``

## `` ConfigSettingsToolset:ListCategories ``

Перечисляет названия всех категорий внутри контейнера настроек, отсортированные по алфавиту.
Вызывает ошибку, если контейнер не существует.
@param ContainerName Название контейнера (например, «Проект»).
@return Возвращает отсортированный массив названий категорий.

`` /Script/ConfigSettingsToolset.ConfigSettingsToolset:ListCategories ``

## `` ConfigSettingsToolset:ListContainers ``

Перечисляет имена всех известных контейнеров настроек, отсортированных по алфавиту.
Обычные контейнеры — «Редактор» и «Проект».
@return Возвращает отсортированный массив названий контейнеров.

`` /Script/ConfigSettingsToolset.ConfigSettingsToolset:ListContainers ``

## `` ConfigSettingsToolset:ListSections ``

Перечисляет названия всех разделов в категории настроек, отсортированных по алфавиту.
Вызывает ошибку, если контейнер или категория не существуют.
@param ContainerName Название контейнера (например, «Проект»).
@param CategoryName Название категории (например, «Движок»).
@return Возвращает отсортированный массив названий разделов.

`` /Script/ConfigSettingsToolset.ConfigSettingsToolset:ListSections ``

## `` ConfigSettingsToolset:ResetSectionToDefaults ``

Сбрасывает настройки в разделе до значений по умолчанию.
Вызывает ошибку, если секция не существует или сброс невозможен.
@param ContainerName Название контейнера (например, «Проект»).
@param CategoryName Название категории (например, «Движок»).
@param SectionName Название раздела (например, «Общие»).
@return Возвращает true при успешном выполнении.

`` /Script/ConfigSettingsToolset.ConfigSettingsToolset:ResetSectionToDefaults ``

## `` ConfigSettingsToolset:SaveSection ``

Сохраняет настройки в разделе.
Вызывает ошибку, если раздел не существует или сохранение невозможно.
@param ContainerName Название контейнера (например, «Проект»).
@param CategoryName Название категории (например, «Движок»).
@param SectionName Название раздела (например, «Общие»).
@return Возвращает true при успешном выполнении.

`` /Script/ConfigSettingsToolset.ConfigSettingsToolset:SaveSection ``

## `` ConfigSettingsToolset:SetSectionProperties ``

Задаёт одно или несколько свойств раздела настроек из объекта JSON и сохраняет изменения.
PropertiesJson должен быть объектом JSON, сопоставляющим имена свойств с новыми значениями,
в том же формате, который возвращает GetSectionPropertyValues.
Вызывает ошибку, если раздел не существует,
не может быть отредактирован, не имеет объекта настроек, файл конфигурации по умолчанию недоступен для записи или не удаётся задать какое-либо свойство.
@param ContainerName Название контейнера (например, «Проект»).
@param CategoryName Название категории (например, «Движок»).
@param SectionName Название раздела (например, «Общие»).
@param PropertiesJson Объект JSON с парами «имя свойства — новое значение».
@return Возвращает true, если все свойства успешно заданы.

`` /Script/ConfigSettingsToolset.ConfigSettingsToolset:SetSectionProperties ``

