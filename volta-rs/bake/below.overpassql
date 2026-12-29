[out:json][timeout:80][bbox:41.31,2.05,41.475,2.235];
(way[highway~"^(motorway|trunk|primary|secondary|tertiary|residential|unclassified|living_street|busway)(_link)?$"][tunnel];
 way[highway~"^(motorway|trunk|primary|secondary|tertiary|residential|unclassified|living_street|busway)(_link)?$"][covered=yes];
 way[highway~"^(motorway|trunk|primary|secondary|tertiary|residential|unclassified|living_street|busway)(_link)?$"][layer~"^-"];
);
out tags geom;
