# VPRoles

[Все модули](README.md)

## `` VirtualProductionRolesSubsystem:AddRole ``

Добавить новую роль виртуального производства.
@param RoleName название добавляемой роли.
@return Возвращает статус успешного выполнения операции.
@note При этом будет предпринята попытка изменить базовый файл VProles.ini, поэтому его необходимо получить или сделать доступным для записи, иначе операция завершится сбоем.

`` /Script/VPRoles.VirtualProductionRolesSubsystem:AddRole ``

## `` VirtualProductionRolesSubsystem:GetActiveRoles ``

Получить активные в настоящее время роли для виртуального производства.
@return Возвращает названия текущих ролей виртуального производства.

`` /Script/VPRoles.VirtualProductionRolesSubsystem:GetActiveRoles ``

## `` VirtualProductionRolesSubsystem:GetActiveRolesString ``

@return Возвращает активные в настоящее время роли виртуального производства в виде строчного представления через запятую.

`` /Script/VPRoles.VirtualProductionRolesSubsystem:GetActiveRolesString ``

## `` VirtualProductionRolesSubsystem:GetAllRoles ``

Получить все доступные роли, которые можно установить как текущие.
@return Возвращает доступные роли.

`` /Script/VPRoles.VirtualProductionRolesSubsystem:GetAllRoles ``

## `` VirtualProductionRolesSubsystem:HasActiveRole ``

@return Активна ли в данный момент роль.

`` /Script/VPRoles.VirtualProductionRolesSubsystem:HasActiveRole ``

## `` VirtualProductionRolesSubsystem:RemoveRole ``

Удалить роль виртуального производства.
@param RoleName название удаляемой роли.
@return Возвращает статус успешного выполнения операции.
@note При этом будет предпринята попытка изменить базовый файл VProles.ini, поэтому его необходимо получить или сделать доступным для записи, иначе операция завершится сбоем.

`` /Script/VPRoles.VirtualProductionRolesSubsystem:RemoveRole ``

## `` VirtualProductionRolesSubsystem:SetActiveRoles ``

Задать текущие роли для виртуального производства.
@param Roles список ролей, которые следует задать как активные.
@note Роли необходимо добавить заранее либо через интерфейс, либо через AddRole.
@note Это действие уберёт предыдущие активные роли.

`` /Script/VPRoles.VirtualProductionRolesSubsystem:SetActiveRoles ``

