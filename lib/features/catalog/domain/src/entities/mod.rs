/// Read-only metadata bundled with the illustrations. The stored exercise
/// name stays stable for existing routines, notes and finished sessions.
pub struct Movement {
    pub name: &'static str,
    pub aliases: &'static str,
    pub group: &'static str,
    pub equipment: &'static str,
    pub description: &'static str,
}

pub const EXERCISES: &[Movement] = &[
    Movement {
        name: "Press de banca",
        aliases: "bench press pectoral",
        group: "Pecho",
        equipment: "Barra y banco",
        description: "En un banco horizontal, la barra baja hacia el pecho y vuelve a subir hasta extender los brazos.",
    },
    Movement {
        name: "Sentadilla",
        aliases: "squat sin equipo peso corporal",
        group: "Piernas",
        equipment: "Barra o peso corporal",
        description: "La cadera y las rodillas se flexionan al bajar y se extienden al volver de pie. La ilustración muestra la variante con barra.",
    },
    Movement {
        name: "Peso muerto",
        aliases: "deadlift espalda piernas",
        group: "Cadena posterior",
        equipment: "Barra",
        description: "La barra parte del suelo y sube cerca del cuerpo con la extensión de caderas y rodillas. El recorrido termina de pie.",
    },
    Movement {
        name: "Remo con mancuerna",
        aliases: "row dorsal",
        group: "Espalda",
        equipment: "Mancuerna y banco",
        description: "Con apoyo en el banco, un brazo lleva la mancuerna hacia el costado y vuelve a la posición inicial.",
    },
    Movement {
        name: "Press militar",
        aliases: "overhead press de hombro",
        group: "Hombros",
        equipment: "Barra",
        description: "El movimiento comienza con la barra a la altura de los hombros. El empuje es vertical, por encima de la cabeza.",
    },
    Movement {
        name: "Curl de bíceps",
        aliases: "brazo curl",
        group: "Bíceps",
        equipment: "Mancuernas",
        description: "El antebrazo acerca la carga al hombro al flexionar el codo. El brazo permanece junto al torso.",
    },
    Movement {
        name: "Dominadas",
        aliases: "pull ups pullups dorsal peso corporal",
        group: "Espalda",
        equipment: "Barra fija",
        description: "Desde la suspensión, el torso sube hacia la barra al flexionar los codos. El descenso devuelve los brazos a la extensión.",
    },
    Movement {
        name: "Flexiones",
        aliases: "lagartijas push ups sin equipo",
        group: "Pecho",
        equipment: "Peso corporal",
        description: "Con las manos en el suelo, el cuerpo baja y sube en bloque al flexionar y extender los codos.",
    },
    Movement {
        name: "Hip thrust",
        aliases: "cadera",
        group: "Glúteos",
        equipment: "Banco y barra",
        description: "Con la espalda alta apoyada en el banco y los pies en el suelo, la cadera sube y vuelve a bajar.",
    },
    Movement {
        name: "Prensa de piernas",
        aliases: "leg press",
        group: "Piernas",
        equipment: "Máquina",
        description: "Los pies empujan la plataforma al extender las piernas. La vuelta comienza al flexionar las rodillas.",
    },
    Movement {
        name: "Zancadas",
        aliases: "desplantes lunges sin equipo",
        group: "Piernas",
        equipment: "Peso corporal",
        description: "Desde la posición de pie, un paso al frente permite bajar la cadera. El pie adelantado empuja para volver al inicio.",
    },
    Movement {
        name: "Elevaciones laterales",
        aliases: "lateral raise",
        group: "Hombros",
        equipment: "Mancuernas",
        description: "Los brazos se separan del cuerpo hacia los lados y vuelven a bajar con las mancuernas.",
    },
];
