export function getWeatherIcon(icon: string) {
  return `http://openweathermap.org/img/w/${icon}.png`
}

// Takes a string "2026-03-26" and returns a formatted date, as well as the day of the week
export function formatDate(date: string) {
  const d = new Date(date + 'T00:00:00')

  return {
    formattedDate: d.toLocaleDateString('en-US', {
      month: 'short',
      day: 'numeric',
    }),
    dayString: d.toLocaleDateString('en-US', {
      weekday: 'short',
    }),
  }
}
