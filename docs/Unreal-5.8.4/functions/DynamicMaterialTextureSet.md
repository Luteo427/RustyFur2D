# DynamicMaterialTextureSet

[Все модули](README.md)

## `` DMTextureSet:ContainsTexture ``

Контролирует карту текстур для проверки наличия в ней нужной текстуры.
@param InTexture Искомая текстура.
@return Принимает значение true, если в карте текстур эта текстура существует.

`` /Script/DynamicMaterialTextureSet.DMTextureSet:ContainsTexture ``

## `` DMTextureSet:GetMaterialTexture ``

Получает текстуру материала, связанную со свойством материала. Не проверяет, назначена ему текстура
или нет.
@param InMaterialProperty Проверяемое свойство материала.
@param OutMaterialTexture Найденная текстура материала.
@return True, если свойство материала существует в карте текстуры.

`` /Script/DynamicMaterialTextureSet.DMTextureSet:GetMaterialTexture ``

## `` DMTextureSet:HasMaterialProperty ``

Проверяет, существует или нет данное свойство материала в карте текстур. Не проверяет,
назначена ему текстура или нет.
@param InMaterialProperty Проверяемое свойство материала.
@return True, если свойство существует в карте текстур.

`` /Script/DynamicMaterialTextureSet.DMTextureSet:HasMaterialProperty ``

## `` DMTextureSet:HasMaterialTexture ``

Проверяет, есть у заданного свойства материала назначенная ему текстура или нет.
@param InMaterialProperty Проверяемое свойство материала.
@return True, если свойство материала имеет назначенную текстуру.

`` /Script/DynamicMaterialTextureSet.DMTextureSet:HasMaterialTexture ``

## `` DMTextureSet:SetMaterialTexture ``

Задаёт текстуру материала для заданного свойства материала. Может использоваться для снятия заданных текстур.
@param InMaterialProperty Проверяемое свойство материала.
@param InMaterialTexture Текстура материала, задаваемая для указанного свойства материала.

`` /Script/DynamicMaterialTextureSet.DMTextureSet:SetMaterialTexture ``

