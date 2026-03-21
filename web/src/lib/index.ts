import { DailyTemps, ForecastItem } from '@/types'

export function getWeatherIcon(icon: string) {
  return `http://openweathermap.org/img/w/${icon}.png`
}

// Takes a string "2026-03-26" and returns a formatted date, as well as the day of the week
export function formatDate(date: string) {
  const d = new Date(date)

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

export function getForecast(forecastData: ForecastItem[]) {
  const forecast: DailyTemps = {}

  forecastData.forEach((entry) => {
    const [date, time] = entry.dt_txt.split(' ')
    const hour = Number(time.split(':')[0])
    const diffFromNoon = Math.abs(hour - 12)

    if (!forecast[date]) {
      forecast[date] = {
        date,
        min: entry.main.temp_min,
        max: entry.main.temp_max,
        icon: entry.weather[0].icon,
        bestHourDiff: diffFromNoon,
      }
    } else {
      forecast[date].min = Math.min(forecast[date].min, entry.main.temp_min)
      forecast[date].max = Math.max(forecast[date].max, entry.main.temp_max)

      if (diffFromNoon < forecast[date].bestHourDiff) {
        forecast[date].icon = entry.weather[0].icon
        forecast[date].bestHourDiff = diffFromNoon
      }
    }
  })

  return Object.entries(forecast)
    .slice(1, 6)
    .map(([date, temps]) => ({
      date,
      min: temps.min,
      max: temps.max,
      icon: temps.icon,
    }))
}
