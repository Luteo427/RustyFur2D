# AudioMotorSim

[Все модули](README.md)

## `` AudioMotorSim:Reset ``

Использовать для сброса любого состояния, которое может потребоваться. Будет вызываться автоматически при сбросе всей симуляции MotorSim, либо вручную

`` /Script/AudioMotorSim.AudioMotorSim:Reset ``

## `` AudioMotorSimComponent:BP_Reset ``

Вызывается, когда происходит сброс этого компонента

`` /Script/AudioMotorSim.AudioMotorSimComponent:BP_Reset ``

## `` AudioMotorSimComponent:BP_Update ``

Вызывается каждый такт по мере обновления этого компонента. Использовать параметр "Установить элементы в структуре" для обновления значений для будущих компонентов в цепочке. Возвращаемое значение ничего не выполняет.
@param Input                  Содержит значения, которые не сохраняются между кадрами обновления, которые представляют входные данные для симуляции
@param RuntimeInfo    Содержит значения, которые сохраняются между кадрами обновления, которые представляют выходные данные или состояние симуляции
@return                               Остаточное, ничего не делает.

`` /Script/AudioMotorSim.AudioMotorSimComponent:BP_Update ``

## `` AudioMotorSimComponent:SetEnabled ``

определяет запуск собственной функции обновления

`` /Script/AudioMotorSim.AudioMotorSimComponent:SetEnabled ``

